// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (c) 2025-2026 ecoPrimals Collective

use super::*;
use crate::rpc::JsonRpcClient;
use serde_json::json;
use std::sync::Arc;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpListener;
use tokio::sync::Mutex;

/// Every variable that could lead to a relay provider, unset.
fn no_provider_env() -> Vec<(&'static str, Option<String>)> {
    let mut vars: Vec<(&'static str, Option<String>)> = RELAY_PROVIDER_ENV
        .iter()
        .map(|name| (*name, None))
        .collect();
    vars.extend([
        ("ECOSYSTEM_SOCKET_DIR", None),
        ("BIOMEOS_SOCKET_DIR", None),
        ("FAMILY_ID", None),
        ("NESTGATE_FAMILY_ID", None),
        ("ECOSYSTEM_FAMILY_ID", None),
        ("BIOMEOS_FAMILY_ID", None),
    ]);
    vars
}

/// The environment with `name` set to `value` and nothing else leading to a provider.
fn env_with(name: &'static str, value: String) -> Vec<(&'static str, Option<String>)> {
    let mut vars = no_provider_env();
    vars.retain(|(n, _)| *n != name);
    vars.push((name, Some(value)));
    vars
}

/// A stand-in relay provider: a line-delimited JSON-RPC listener on a loopback port that
/// records every request and answers each with what `answer` makes of it.
async fn stand_in_provider(answer: fn(&Value) -> Value) -> (u16, Arc<Mutex<Vec<Value>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let seen = Arc::new(Mutex::new(Vec::new()));
    let record = Arc::clone(&seen);
    tokio::spawn(async move {
        while let Ok((stream, _)) = listener.accept().await {
            let record = Arc::clone(&record);
            tokio::spawn(async move {
                let (read, mut write) = stream.into_split();
                let mut lines = BufReader::new(read).lines();
                while let Ok(Some(line)) = lines.next_line().await {
                    let request: Value = serde_json::from_str(&line).unwrap();
                    let mut reply = answer(&request);
                    reply["jsonrpc"] = json!("2.0");
                    reply["id"] = request["id"].clone();
                    record.lock().await.push(request);
                    write
                        .write_all(format!("{reply}\n").as_bytes())
                        .await
                        .unwrap();
                }
            });
        }
    });
    (port, seen)
}

/// What a relay provider answers when the far gate's provider served the call.
fn served(request: &Value) -> Value {
    json!({ "result": {
        "provider": "storage-provider",
        "gate": request["params"]["gate"],
        "result": { "echo": request["params"]["params"], "seq": request["id"] },
    }})
}

/// What a relay provider answers when the far gate has not proved itself to it.
fn unproven(request: &Value) -> Value {
    let gate = request["params"]["gate"].as_str().unwrap_or_default();
    json!({ "error": { "code": -32000, "message": format!("gate '{gate}' has not proved the family to this gate") } })
}

/// A relay provider that answers with something that is not a `capability.call` answer.
fn shapeless(_request: &Value) -> Value {
    json!({ "result": "ok" })
}

#[test]
fn a_call_is_wrapped_for_the_gate_and_the_answer_unwrapped() {
    let route = RelayRoute::new("east-gate").unwrap();
    assert_eq!(route.gate(), "east-gate");
    assert_eq!(
        route.wrap("content.get", json!({"hash": "abc"})),
        json!({
            "capability": "content.get",
            "operation": "content.get",
            "params": {"hash": "abc"},
            "gate": "east-gate",
            "routing": "any",
        })
    );

    let answer = json!({"provider": "p", "gate": "east-gate", "result": {"exists": true}});
    assert_eq!(unwrap_answer(answer).unwrap(), json!({"exists": true}));
    // A far provider may answer null: that is its result, not a missing one.
    let answer = json!({"provider": "p", "gate": "east-gate", "result": null});
    assert_eq!(unwrap_answer(answer).unwrap(), Value::Null);

    assert!(unwrap_answer(json!({"provider": "p"})).is_err());
    assert!(unwrap_answer(json!("ok")).is_err());
}

#[test]
fn a_gate_is_named_not_addressed() {
    for good in ["east-gate", "eastGate", "gate_2", "g"] {
        assert!(validate_gate_name(good).is_ok(), "{good} should be usable");
    }
    for bad in [
        "",
        "east gate",
        "192.0.2.10:7700",
        "east/gate",
        "user@gate",
        "c:\\gate",
        "two\nlines",
    ] {
        assert!(
            validate_gate_name(bad).is_err(),
            "{bad:?} should be refused"
        );
        assert!(
            RelayRoute::new(bad).is_err(),
            "{bad:?} should make no route"
        );
    }
    assert!(validate_gate_name(&"g".repeat(MAX_GATE_NAME_LEN)).is_ok());
    assert!(validate_gate_name(&"g".repeat(MAX_GATE_NAME_LEN + 1)).is_err());
}

#[test]
fn a_provider_location_is_a_tcp_address_or_a_socket_path_with_its_port_beside_it() {
    assert_eq!(
        locate_provider("tcp://127.0.0.1:9901"),
        Some(TransportEndpoint::tcp("127.0.0.1", 9901))
    );
    assert_eq!(
        locate_provider("  tcp://tower.internal:7  "),
        Some(TransportEndpoint::tcp("tower.internal", 7))
    );
    for nowhere in [
        "",
        "   ",
        "tcp://",
        "tcp://host",
        "tcp://host:0",
        "tcp://:9901",
        "tcp://host:port",
    ] {
        assert_eq!(locate_provider(nowhere), None, "{nowhere:?} leads nowhere");
    }

    // A socket path that is not there, with no port file: nothing.
    let dir = tempfile::tempdir().unwrap();
    let socket = dir.path().join("relay.sock");
    let socket_text = socket.to_str().unwrap();
    assert_eq!(locate_provider(socket_text), None);

    // The same path with its port written beside it: that loopback port.
    let port_file = dir.path().join("relay.sock.port");
    std::fs::write(&port_file, "9901\n").unwrap();
    assert_eq!(
        locate_provider(socket_text),
        Some(TransportEndpoint::tcp("127.0.0.1", 9901))
    );
    for junk in ["", "0", "not a port", "99999"] {
        std::fs::write(&port_file, junk).unwrap();
        assert_eq!(locate_provider(socket_text), None, "port file {junk:?}");
    }
}

#[cfg(unix)]
#[test]
fn a_socket_that_exists_is_preferred_to_a_port_file() {
    let dir = tempfile::tempdir().unwrap();
    let socket = dir.path().join("relay.sock");
    let _listener = std::os::unix::net::UnixListener::bind(&socket).unwrap();
    std::fs::write(dir.path().join("relay.sock.port"), "9901").unwrap();
    assert_eq!(
        locate_provider(socket.to_str().unwrap()),
        Some(TransportEndpoint::uds(&socket))
    );
}

#[test]
fn the_first_variable_that_leads_somewhere_names_the_provider() {
    temp_env::with_vars(no_provider_env(), || {
        assert_eq!(discover_relay_provider(), None);
    });
    let mut vars = no_provider_env();
    vars.retain(|(name, _)| !matches!(*name, "RELAY_PROVIDER_SOCKET" | "BIOMEOS_IPC_SOCKET"));
    // The preferred variable leads nowhere (a path with nothing there): the next one counts.
    vars.push((
        "RELAY_PROVIDER_SOCKET",
        Some("/nonexistent/relay.sock".to_owned()),
    ));
    vars.push((
        "BIOMEOS_IPC_SOCKET",
        Some("tcp://127.0.0.1:4242".to_owned()),
    ));
    temp_env::with_vars(vars, || {
        assert_eq!(
            discover_relay_provider(),
            Some(TransportEndpoint::tcp("127.0.0.1", 4242))
        );
    });
}

#[tokio::test]
async fn calls_to_a_relayed_endpoint_go_to_the_provider_wrapped_and_come_back_unwrapped() {
    let (port, seen) = stand_in_provider(served).await;
    let env = env_with("RELAY_PROVIDER_SOCKET", format!("tcp://127.0.0.1:{port}"));
    temp_env::async_with_vars(env, async {
        let endpoint = TransportEndpoint::mesh_relay("east-gate", "content");
        let mut client = JsonRpcClient::connect_transport(&endpoint).await.unwrap();

        // The caller uses the client as on a direct connection, several calls in a row.
        let first = client
            .call(
                "content.exists",
                json!({"hash": "abc", "family_id": "default"}),
            )
            .await
            .unwrap();
        assert_eq!(
            first["echo"],
            json!({"hash": "abc", "family_id": "default"})
        );
        let second = client
            .call("content.get", json!({"hash": "abc"}))
            .await
            .unwrap();
        assert_eq!(second["seq"], 2);
    })
    .await;

    let seen = seen.lock().await;
    assert_eq!(seen.len(), 2);
    assert_eq!(seen[0]["method"], "capability.call");
    assert_eq!(
        seen[0]["params"],
        json!({
            "capability": "content.exists",
            "operation": "content.exists",
            "params": {"hash": "abc", "family_id": "default"},
            "gate": "east-gate",
            "routing": "any",
        })
    );
    assert_eq!(seen[1]["params"]["operation"], "content.get");
    assert_eq!(seen[1]["params"]["gate"], "east-gate");
}

#[tokio::test]
async fn the_provider_is_found_through_the_port_beside_its_socket_path() {
    let (port, seen) = stand_in_provider(served).await;
    let dir = tempfile::tempdir().unwrap();
    let socket = dir.path().join("tower.sock");
    std::fs::write(dir.path().join("tower.sock.port"), port.to_string()).unwrap();
    let env = env_with(
        "BIOMEOS_DISCOVERY_SOCKET",
        socket.to_str().unwrap().to_owned(),
    );
    temp_env::async_with_vars(env, async {
        let endpoint = TransportEndpoint::mesh_relay("east-gate", "content");
        let mut client = JsonRpcClient::connect_transport(&endpoint).await.unwrap();
        let answer = client.call("content.list", json!({})).await.unwrap();
        assert_eq!(answer["seq"], 1);
    })
    .await;
    assert_eq!(seen.lock().await.len(), 1);
}

#[tokio::test]
async fn a_relayed_endpoint_needs_no_stream_handshake_even_where_one_is_required() {
    let (port, seen) = stand_in_provider(served).await;
    // A production family: a direct peer connection would start with a BTSP handshake.
    let mut env = env_with("RELAY_PROVIDER_SOCKET", format!("tcp://127.0.0.1:{port}"));
    env.retain(|(name, _)| *name != "FAMILY_ID");
    env.extend([
        ("FAMILY_ID", Some("prod-family".to_owned())),
        ("ECOSYSTEM_INSECURE", None),
        ("BIOMEOS_INSECURE", None),
    ]);
    temp_env::async_with_vars(env, async {
        assert!(crate::rpc::btsp_server_handshake::is_btsp_required());
        let endpoint = TransportEndpoint::mesh_relay("east-gate", "content");
        let mut client = JsonRpcClient::connect_btsp_aware(&endpoint).await.unwrap();
        let answer = client
            .call("content.exists", json!({"hash": "abc"}))
            .await
            .unwrap();
        assert_eq!(answer["echo"]["hash"], "abc");
    })
    .await;

    // The provider saw the call itself first: nothing was sent ahead of it.
    let seen = seen.lock().await;
    assert_eq!(seen.len(), 1);
    assert_eq!(seen[0]["method"], "capability.call");
}

#[tokio::test]
async fn what_the_provider_refuses_reaches_the_caller_as_an_error() {
    let (port, _seen) = stand_in_provider(unproven).await;
    let env = env_with("RELAY_PROVIDER_SOCKET", format!("tcp://127.0.0.1:{port}"));
    temp_env::async_with_vars(env, async {
        let endpoint = TransportEndpoint::mesh_relay("west-gate", "content");
        let mut client = JsonRpcClient::connect_transport(&endpoint).await.unwrap();
        let error = client
            .call("content.exists", json!({}))
            .await
            .unwrap_err()
            .to_string();
        assert!(error.contains("west-gate"), "unexpected: {error}");
        assert!(error.contains("has not proved"), "unexpected: {error}");
    })
    .await;

    let (port, _seen) = stand_in_provider(shapeless).await;
    let env = env_with("RELAY_PROVIDER_SOCKET", format!("tcp://127.0.0.1:{port}"));
    temp_env::async_with_vars(env, async {
        let endpoint = TransportEndpoint::mesh_relay("east-gate", "content");
        let mut client = JsonRpcClient::connect_transport(&endpoint).await.unwrap();
        let error = client
            .call("content.exists", json!({}))
            .await
            .unwrap_err()
            .to_string();
        assert!(error.contains("relay answer"), "unexpected: {error}");
    })
    .await;
}

#[tokio::test]
async fn without_a_provider_a_relayed_endpoint_cannot_be_reached_and_a_bad_gate_is_not_tried() {
    temp_env::async_with_vars(no_provider_env(), async {
        let endpoint = TransportEndpoint::mesh_relay("east-gate", "content");
        let error = JsonRpcClient::connect_transport(&endpoint)
            .await
            .unwrap_err()
            .to_string();
        assert!(error.contains("relay provider"), "unexpected: {error}");
    })
    .await;

    let (port, seen) = stand_in_provider(served).await;
    let env = env_with("RELAY_PROVIDER_SOCKET", format!("tcp://127.0.0.1:{port}"));
    temp_env::async_with_vars(env, async {
        let endpoint = TransportEndpoint::mesh_relay("192.0.2.10:7700", "content");
        assert!(JsonRpcClient::connect_transport(&endpoint).await.is_err());
    })
    .await;
    assert!(seen.lock().await.is_empty());
}
