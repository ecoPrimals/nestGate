// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (c) 2025-2026 ecoPrimals Collective

//! # Calls to a peer gate through this gate's relay provider
//!
//! A [`TransportEndpoint::MeshRelay`] names a peer gate, not an address. `NestGate` does
//! not dial that gate: it hands each call to the relay provider on its own gate (the
//! Tower), which knows where the peer is, proves this gate's membership to it and
//! brings the answer back. The network hop, and the proof it carries, belong to the
//! provider alone.
//!
//! Each call travels as one `capability.call` request:
//!
//! ```json
//! { "capability": "content.get", "operation": "content.get",
//!   "params": { "hash": "…" }, "gate": "eastgate", "routing": "any" }
//! ```
//!
//! and the answer comes back as `{ "provider": …, "gate": …, "result": … }`, of which
//! the caller is given `result`. The capability is the method name itself: a storage
//! provider registers every method it serves as a capability of its own, so the method
//! is the most exact name there is for what is being asked.
//!
//! ## Where the relay provider is
//!
//! The first of these environment variables that leads somewhere:
//!
//! 1. `RELAY_PROVIDER_SOCKET`
//! 2. `BIOMEOS_DISCOVERY_SOCKET`
//! 3. `ECOSYSTEM_IPC_SOCKET`
//! 4. `BIOMEOS_IPC_SOCKET`
//!
//! A value is `tcp://host:port`, a Unix socket path, or (where there are no Unix
//! sockets) a socket path with a `<path>.port` file beside it holding the loopback
//! port that stands in for it.

use std::path::Path;
use std::time::Duration;

use nestgate_types::TransportEndpoint;
use nestgate_types::error::{NestGateError, Result};
use serde_json::{Value, json};

/// The relay provider's method that carries a call to another gate.
pub const RELAY_METHOD: &str = "capability.call";

/// Routing asked of the relay provider: the call may leave this gate.
const RELAY_ROUTING: &str = "any";

/// How long one relayed call may take. It crosses two gates and two providers, so it is
/// given more time than a call on a direct connection.
pub const RELAY_CALL_TIMEOUT: Duration = Duration::from_secs(30);

/// Environment variables that may name the relay provider, in order of preference.
pub const RELAY_PROVIDER_ENV: [&str; 4] = [
    "RELAY_PROVIDER_SOCKET",
    "BIOMEOS_DISCOVERY_SOCKET",
    "ECOSYSTEM_IPC_SOCKET",
    "BIOMEOS_IPC_SOCKET",
];

/// Scheme of a relay provider (or federation target) reached over TCP.
const TCP_SCHEME: &str = "tcp://";

/// Suffix of the file that holds the loopback port standing in for a socket path.
const PORT_FILE_SUFFIX: &str = ".port";

/// Longest gate name accepted.
const MAX_GATE_NAME_LEN: usize = 128;

/// The peer gate a relayed client talks to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RelayRoute {
    gate: String,
}

impl RelayRoute {
    /// A route to the gate called `gate`.
    ///
    /// # Errors
    ///
    /// Returns an error if the name is not a usable gate name (see [`validate_gate_name`]).
    pub fn new(gate: &str) -> Result<Self> {
        validate_gate_name(gate)?;
        Ok(Self {
            gate: gate.to_owned(),
        })
    }

    /// The gate this route leads to.
    #[must_use]
    pub fn gate(&self) -> &str {
        &self.gate
    }

    /// The `capability.call` params that carry `method` and `params` to the gate.
    #[must_use]
    pub fn wrap(&self, method: &str, params: Value) -> Value {
        let mut call = json!({
            "capability": method,
            "operation": method,
            "gate": self.gate,
            "routing": RELAY_ROUTING,
        });
        call["params"] = params;
        call
    }
}

/// The far provider's own result, taken out of the relay provider's answer.
///
/// # Errors
///
/// Returns an error if the answer is not a relay answer (it has no `result`).
pub fn unwrap_answer(answer: Value) -> Result<Value> {
    match answer {
        Value::Object(mut fields) => fields.remove("result").ok_or_else(|| {
            NestGateError::api_error("relay answer has no result (not a capability.call answer)")
        }),
        _ => Err(NestGateError::api_error(
            "relay answer is not an object (not a capability.call answer)",
        )),
    }
}

/// Check a gate name: one to 128 visible characters, none of them a path or URL separator.
///
/// # Errors
///
/// Returns an error naming what is wrong with it.
pub fn validate_gate_name(gate: &str) -> Result<()> {
    if gate.is_empty() {
        return Err(NestGateError::validation_error(
            "gate name is empty (expected mesh://<gate>)",
        ));
    }
    if gate.len() > MAX_GATE_NAME_LEN {
        return Err(NestGateError::validation_error(format!(
            "gate name is longer than {MAX_GATE_NAME_LEN} characters"
        )));
    }
    if let Some(bad) = gate
        .chars()
        .find(|c| c.is_control() || c.is_whitespace() || matches!(c, '/' | '\\' | ':' | '@'))
    {
        return Err(NestGateError::validation_error(format!(
            "gate name contains {bad:?}: a gate is named, not addressed"
        )));
    }
    Ok(())
}

/// The relay provider on this gate, if the environment leads to one.
#[must_use]
pub fn discover_relay_provider() -> Option<TransportEndpoint> {
    RELAY_PROVIDER_ENV
        .iter()
        .filter_map(|name| std::env::var(name).ok())
        .find_map(|value| locate_provider(&value))
}

/// Turn one configured location into an endpoint, if it leads somewhere.
///
/// - `tcp://host:port` is taken as it stands;
/// - a path that exists is a Unix socket (on Unix);
/// - a path with a `<path>.port` file beside it is the loopback port in that file.
#[must_use]
pub fn locate_provider(value: &str) -> Option<TransportEndpoint> {
    let value = value.trim();
    if value.is_empty() {
        return None;
    }
    if let Some(addr) = value.strip_prefix(TCP_SCHEME) {
        let (host, port) = addr.rsplit_once(':')?;
        let port: u16 = port.parse().ok()?;
        return (!host.is_empty() && port != 0).then(|| TransportEndpoint::tcp(host, port));
    }
    let path = Path::new(value);
    if cfg!(unix) && path.exists() {
        return Some(TransportEndpoint::uds(path));
    }
    port_beside(path)
        .map(|port| TransportEndpoint::tcp(nestgate_config::constants::network::LOCALHOST, port))
}

/// The loopback port written in `<path>.port`, if there is one.
fn port_beside(path: &Path) -> Option<u16> {
    let mut port_file = path.as_os_str().to_owned();
    port_file.push(PORT_FILE_SUFFIX);
    let text = std::fs::read_to_string(port_file).ok()?;
    text.trim().parse().ok().filter(|port| *port != 0)
}

#[cfg(test)]
#[path = "mesh_relay_tests.rs"]
mod tests;
