# Changelog

All notable changes to NestGate will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

---

## [0.5.0] - 2026-06-05

### Session 131: Deep Debt — Fabricated Metrics Purge + Dep Hygiene (Aug 3, 2026)

- **Dashboard metrics evolved to live data**: `get_overview()` now reads real disk usage via `statvfs_space("/")`, network throughput from live collector, and honest zeroes for active connections / response time / error rate (previously fabricated `45.0`, `1_000_000`, `25`, `150.0`, `0.1`). Capacity forecast and trend analysis use single-point live readings instead of hardcoded series.
- **Metrics cache write-path wired**: `start_collection()` in `performance_dashboard/metrics/mod.rs` now persists each sample to `metrics_cache`, enabling `get_current_metrics()` to serve cached values without re-sampling.
- **Hardware tuning deltas computed**: `estimated_power_increase` and `performance_improvement` now derive from actual before/after metric deltas instead of hardcoded `0.0` (handlers.rs, native_handlers.rs, procfs_helpers.rs).
- **ZFS AI field sunset**: `AiIntegrationStatus` in `health.rs` set to `None` (was fabricating `prediction_accuracy: 0.0` for sunset feature). Unused import and `SystemTime` cleaned.
- **`tokio-util` dependency pruned**: Removed direct `tokio-util` dep from `nestgate-rpc` (zero `tokio_util::` imports in production code). Dropped `codec` feature from workspace declaration.
- **Stale comments purged**: Removed "demo purposes", "placeholder", and "simplified for demo" comments from production code across 10+ files (engine.rs, initialization.rs, native_handlers.rs, providers.rs, rest/mod.rs, zero_cost_factory.rs, download.rs, monitoring/metrics.rs).
- **Tests updated**: Dashboard tests evolved to assert honest values (empty recommendations, single-point trends, zero connections).

### Session 130: CAS Federation Streaming + Size Guard + Remote Decoupling (Aug 3, 2026)

- **Federation streaming for large blobs**: `content.replicate` and `content.replicate.pull` now use chunked streaming (`content.store_stream` / `content.retrieve_stream`) for blobs > 16 MiB. Below threshold: inline base64 `content.put`/`content.get` (single call). Above: 4 MiB chunks via session-based streaming. Enables cross-gate replication of 293 GB+ datasets without loading entire payload into memory.
- **`content.get` inline size guard**: Blobs > 64 MiB return `use_streaming: true` with size metadata instead of the full base64 payload. Callers switch to `content.retrieve_stream` for chunked download. Prevents unbounded memory growth on multi-GB objects.
- **`pull_blob_from_remote` streaming-aware**: Now probes `content.exists` first for size. If remote returns `use_streaming: true` from `content.get`, transparently falls back to chunked retrieve. Both inline and streamed paths verify BLAKE3 integrity.
- **Federation remote decoupling**: Removed hardcoded `"forgejo"` remote preference from `resolve_best_remote` and `content.push`. Now configurable via `NESTGATE_PREFERRED_REMOTE` env var. Falls back to first available git remote, then `"origin"`.
- **Test extraction**: `content_federation_handlers.rs` tests extracted to `content_federation_handlers_tests.rs` — production file from 980 → 797 lines (under 800 limit).
- **Atomic writes in pull**: `verify_and_write` uses temp-file-then-rename pattern for integrity during write.

### Wave 155i: Deep Debt Sweep + CAS on ZFS + CLI Evolution (Jul 29, 2026)

- **CAS on ZFS configured**: Live composition verified — 3,119 CAS objects on ZFS cold tier (25.4TB, 1.56x compression). `.env.westgate` + `ops/nestgate.service` created for production deployment.
- **CLI evolved**: `storage scan` defaults to `NESTGATE_STORAGE_PATH`; probe commands (`health`/`status`/`version`) bypass JWT validation — only `server` requires auth.
- **Flaky test fixed**: `get_service_status_matches_zfs_availability` race eliminated — ZFS availability checked before mock creation.
- **File renames for accuracy**: `production_placeholders.rs` → `native_handlers.rs`, `stub_helpers.rs` → `procfs_helpers.rs` (ZFS + hardware_tuning modules).
- **P1 ghost methods resolved**: `content.repo.*`/`content.mirror.*` removed from `capability_registry.toml` (belonged to cellMembrane).
- **Codebase audit**: Zero unsafe, zero production unwrap/expect/todo, zero files >800L, all deps pure Rust, clippy clean, 13K+ tests passing.

### Session 129: Dep Evolution + Stub Evolution + Fabricated Fallback Cleanup (Jul 27, 2026)

- **Dep trim: `serde/rc` feature removed** — no `serde(rc)` usage found; unnecessary compile cost eliminated.
- **Dep trim: `tower-http/fs` feature removed** — only `cors` + `trace` are used; `fs` was dead weight.
- **Dep trim: lock prune** — `cargo update` ran to prune stale lock entries (old `ring`, `mio`, `bitflags` ghosts).
- **Stub → real: `should_transition_to_stage`** — evolved from `const fn → false` (functional bug when automation runs) to live logic: computes natural lifecycle stage from age + access patterns (same progression as `update_lifecycle_stage`) and returns `true` when the natural stage meets or exceeds the current. New `stage_ordinal()` + `compute_natural_stage()` helpers. 4 new tests including ordinal ordering and aged-dataset scenarios.
- **Stub → real: `get_all_pool_metrics`** — evolved from `NotImplemented` to live `zpool list -H -p` collection via existing `linux_proc::collect_zfs_pool_metrics()`, returned as `HashMap<String, PoolMetrics>`.
- **Stub → real: `get_cache_metrics`** — evolved from `NotImplemented` to live point-in-time ARC/L2ARC snapshot via existing `collect_zfs_cache_stats()` + new `arc_and_l2arc_sizes()` helper reading `size` and `l2_size` from `/proc/spl/kstat/zfs/arcstats`.
- **Fabricated fallback cleanup**: Disk I/O fallback (`get_real_disk_io` error branch) replaced magic numbers (1 GB read, 512 MB write, 10k ops) with honest zeroes. ARC fallback percentages (90%, 70%, 85%, 65%) replaced with 0.0. Compression fallback 1.4/1.2 → 1.0 (identity).
- **Stale `#![expect(clippy::unnecessary_wraps)]` removed** from `lifecycle.rs` — no longer needed after stub evolution; all `Result` returns are now real.

### Session 128: G3 BTSP Peer Wiring + G4 NTFS CAS Safety + Deep Debt (Jul 27, 2026)

- **G3: BTSP wired into peer connections**: Upgraded 3 production call sites from `connect_transport` to `connect_btsp_aware` — crypto delegate, coordinator announce, atomic health check. Added `OutboundEndpoint::connect_jsonrpc()` for BTSP-aware outbound RPC.
- **G3: atomic/mod.rs refactored**: Replaced raw stream I/O with `JsonRpcClient::connect_btsp_aware` + `client.call` for peer primal health checks — cleaner, reusable, BTSP-secure.
- **G4: NTFS-safe CAS validation**: New `validate_path_segment()` enforces NTFS reserved chars (`: < > " | ? *`), trailing dot/space, 200-byte max. Wired into `resolve_family_id`, `extract_namespace`, `validate_collection_name`, and `validate_segment`.
- **G4: Strict lowercase BLAKE3 validation**: `validate_blake3_hex` now rejects uppercase hex (`A-F`) to prevent case-sensitivity mismatches on NTFS/APFS.
- **G4: Atomic `content.put`**: CAS writes now use temp file + rename pattern (`.part` → final), eliminating partial-write visibility to concurrent readers.
- **G4: Windows storage discovery**: Added `StorageCapabilityMarkerGuard` (`#[cfg(not(unix))]`) — writes a JSON marker file on Windows instead of symlink (which requires elevation). Server wired for cross-platform guard.
- **Deep debt: biomeOS identifier rename**: `BiomeOSDirectory` → `EcosystemDirectory`, `socket_parent_is_biomeos_standard_dir` → `socket_parent_is_ecosystem_standard_dir`, local `biomeos_dir` → `eco_dir`. Env var names (`BIOMEOS_*`) retained as protocol-level compat.
- **Deep debt: bootstrap doc**: Added doc comment to `discover_orchestration_ipc_from_env` explaining why it stays plain (circular dependency with security provider during BTSP handshake).

### Session 127: G3 BTSP→CAS Wiring + G4 Cross-Platform Paths (Jul 27, 2026)

- **G3: BTSP wired into CAS federation**: Replaced `socat`/raw-TCP in `federation_ops.rs` with `connect_with_btsp` + `JsonRpcClient::call`. Cross-gate CAS replication (`content.replicate`, `content.replicate.pull`) now uses BTSP when `is_btsp_required()`. Eliminates the external `socat` dependency entirely.
- **G3: Central BTSP delegation**: Added `JsonRpcClient::connect_btsp_aware()` — BTSP-aware entry point for all outbound JSON-RPC connections.
- **G3: Connection reuse**: `replicate_blob_to_remote` now uses a single `JsonRpcClient` for both `content.exists` and `content.put` calls (was 2 separate connections).
- **G4: Cross-platform path resolution**: Storage path fallbacks (`resolve.rs`) now use `USERPROFILE` on Windows and platform-appropriate system dirs (`%ProgramData%`, `%LOCALAPPDATA%`) instead of hardcoded FHS paths. `Path::join` used consistently (no string concatenation with `/`).
- **G4: ZFS binary detection**: `zfs_binary_path()` / `zpool_binary_path()` fall back to bare `zfs`/`zpool` commands on Windows (PATH lookup) instead of hardcoded `/usr/sbin/`.
- **G4: IPC endpoint heuristics**: Security provider discovery now recognizes Windows named pipe paths (`\\.\pipe\`) alongside Unix socket paths.
- **G4: btsp_client runtime base**: `resolve_runtime_base()` uses `$TEMP` fallback on Windows instead of Unix-specific `/run/user/{uid}`.
- **Pre-existing test fix**: `get_socket_path_prefers_xdg_runtime_dir_when_set` corrected to account for ecosystem path segment.
- **Primal decoupling**: 9 additional doc/code references to specific primal names replaced with capability-based language.
- See `docs/handoffs/session-127-g3-g4-wiring.md` for details.

### Session 126: BTSP ClientHello + Deep Debt + Dep Bumps (Jul 26, 2026)

- **BTSP ClientHello shipped**: New `nestgate-rpc/src/rpc/btsp_client_handshake.rs` — full 7-step outbound wire handshake (P1 Nest Atomic blocker resolved).
- **Integration hooks**: `JsonRpcClient::from_btsp_stream` (const fn), `connect_with_btsp()` entrypoint.
- **Dead code cleanup**: Removed dead `BtspClient` stub from `btsp_client.rs`; retained security socket resolution helpers.
- **Primal decoupling**: Replaced hardcoded primal names (`bearDog`, `biomeOS`, `rhizoCrypt`, etc.) with capability-based language across 12 production files.
- **Idiomatic Rust**: `String::from("literal")` → `"literal".into()` across 10 production files (~32 sites).
- **Commented-out code removed**: `canonical_modernization/builders.rs` stubs; `provenance_available` stub evolved in `ingest.rs`.
- **8 dependency patch bumps**: cc, clap, either, libc, rustls-pki-types, syn, tokio-stream.
- **Wave stamps → 151c**: All root docs updated.
- See `docs/handoffs/session-126-btsp-clienthello.md` for details.

### Session 125: Procfs Consolidation Phase 3 + Dep Bumps (Jul 21, 2026)

- **Procfs consolidation phase 3**: Eliminated 17 scattered `/proc` read callsites across
  `nestgate-api` by delegating to `nestgate_platform::linux_proc`:
  - `handlers/hardware_tuning/linux_proc.rs` (428→235L): CPU, memory, network, disk metrics
    now delegate to centralized `linux_proc`; GPU/sysfs detection retained as domain-specific.
  - `handlers/metrics_collector/linux_proc.rs` (352→170L): CPU, memory, network reads replaced
    with `linux_proc` calls; ZFS ARC + pool metrics retained as ZFS-specific.
  - `handlers/hardware_tuning/types/monitors.rs`: `CpuMonitor`, `MemoryMonitor`,
    `NetworkMonitor` implementations replaced with `linux_proc` delegates.
  - `handlers/hardware_tuning/handlers.rs`: `detect_cpu_info` and `detect_memory_info`
    replaced with `linux_proc` delegates.
  - `handlers/performance_dashboard/metrics/metrics_system.rs` (186→97L): All system metrics
    now via `linux_proc`; disk I/O retained (requires async sector parsing).
  - Total production `/proc` reads: 58→41 (remaining: 8 canonical `linux_proc`, 8 ZFS arcstats,
    3 `/proc/mounts`, 2 `/proc/modules`, and domain-specific niche reads).
- **Dependency bumps**: 6 patch-level updates — tokio 1.53.0→1.53.1, libc 0.2.186→0.2.188,
  tokio-util 0.7.18→0.7.19, zerocopy 0.8.54→0.8.55.
- **Clippy cleanup**: Removed `mem_total_gib` unnecessary Result wrapping (now returns `u32`
  directly); removed unfulfilled `clippy::similar_names` expect from `lib.rs`.
- **Wave stamps → 150t**: All root docs updated.

### Session 124: Vendor Elimination + BLAKE3 Crypto Consolidation (Jul 20, 2026)

- **Vendor eliminated**: Replaced vendored `rustls-webpki 0.103.12` + `rustls-rustcrypto 0.0.2-alpha`
  with published `oxitls-rustcrypto-provider 0.2.1` — a fork that drops the `rustls-webpki`
  dependency entirely and routes algorithm identifiers through `rustls-pki-types`. RUSTSEC-2026-0104
  fix included. Zero C/asm (Silicon Atheism preserved). MIT/Apache-2.0 license.
- **Migration**: Package rename (`rustls-rustcrypto = { package = "oxitls-rustcrypto-provider" }`)
  preserves the `rustls_rustcrypto::provider()` import path — zero code changes for TLS.
- **Removed**: `vendor/` directory (692KB), `[patch.crates-io]` block from root `Cargo.toml`.
- **BLAKE3 crypto consolidation**: All internal crypto ops consolidated to BLAKE3:
  - Auth token MACs: HMAC-SHA256 → `blake3::keyed_hash` (nestgate-security)
  - Auth token manager: HMAC-SHA256 → `blake3::keyed_hash` (nestgate-security)
  - Certificate fingerprinting: SHA-256 → `blake3::hash` (nestgate-security)
  - BTSP Phase 3 key derivation: HKDF-SHA256 → `blake3::derive_key` (nestgate-rpc)
  - Storage checksums: SHA-256 → `blake3::hash` (nestgate-core)
  - `SessionKeys::derive` and `derive_handshake_key` made infallible (BLAKE3 KDF never fails)
- **Direct dependency elimination**:
  - `sha2`, `hmac` removed from nestgate-security, nestgate-rpc, nestgate-core
  - `hkdf` removed entirely from workspace
  - `sha2`, `hmac` made optional in nestgate-zfs (`s3-backend` feature gate for AWS SigV4)
  - `blake3` added to nestgate-security and nestgate-core
- **Impact**: 27 vendored TODOs gone, 4 >800L files gone. Internal crypto surface reduced to
  BLAKE3 + chacha20poly1305 (BTSP encryption). TLS crypto pure-Rust via oxitls-rustcrypto-provider.
- **Wave stamps → 150q**: All root docs updated.

### Session 123: 150o Audit Triage + Procfs Phase 2 (Jul 20, 2026)

- **Wave 150o audit triage**: Fresh 43-repo dimensional review flagged nestGate with 27 TODOs,
  5 >800L files, and 52 unsafe mentions. All confirmed as false positives from broad grep
  methodology: TODOs are in `vendor/` (rustls-webpki/rustls-rustcrypto), >800L files are in
  `vendor/` (4) + 1 test file (794L), and unsafe mentions are `#![forbid(unsafe_code)]`
  annotations + word occurrences in identifiers/strings. Zero actual issues in nestGate code.
- **Procfs consolidation phase 2**: 3 more raw `/proc` reads replaced with `linux_proc`:
  - `nestgate-zfs/production_readiness/readiness_env.rs`: cpu/meminfo probes → `physical_cpu_count()` + `total_memory_bytes()`
  - `nestgate-zfs/production_readiness/mod.rs`: meminfo parsing → `total_memory_bytes()`
  - `nestgate-api/handlers/performance_analyzer/metrics.rs`: loadavg + meminfo → `load_averages()` + `used_memory_bytes()` + `logical_cpu_count()`; removed `num_cpus_from_proc()` and `parse_meminfo_kb()` helpers
- **18 dependency patch bumps**: anyhow 1.0.104, hyper 1.11.0, serde 1.0.229, serde_json 1.0.151,
  thiserror 2.0.19, and 13 others.
- **`nestgate-platform` added to `nestgate-zfs`** as production dependency.
- **Wave stamps → 150o**: All root docs updated.

### Session 122: Procfs Consolidation — Health Provider Evolution (Jul 18, 2026)

- **`SystemHealthProvider` platform evolution**: Replaced raw `/proc/uptime` + `/proc/meminfo`
  reads with `nestgate_platform::linux_proc` functions. Now returns `Healthy` on non-Linux
  platforms (was previously always trying procfs). Added `total_memory_mb`, `uptime_secs`,
  and `cpus` to health metadata.
- **4 scattered `/proc` reads consolidated**:
  - `nestgate-discovery/introspection.rs`: `estimate_memory_gb()` — raw `/proc/meminfo`
    parsing → `linux_proc::total_memory_bytes()`
  - `nestgate-storage/storage_detector/analysis.rs`: `read_meminfo()` — raw `/proc/meminfo`
    → `linux_proc::total_memory_bytes()` + `available_memory_bytes()`
  - `nestgate-api/rest/handlers/websocket.rs`: load average + uptime — raw `/proc/loadavg`
    + `/proc/uptime` → `linux_proc::load_averages()` + `uptime_secs()`
  - `nestgate-api/handlers/zfs/native_async/implementations.rs`: uptime — raw `/proc/uptime`
    → `linux_proc::uptime_secs()`
- **Dependency wiring**: `nestgate-platform` promoted from dev-dependency to dependency in
  `nestgate-discovery`; added to `nestgate-api` and `nestgate-storage`.
- **Wave stamps → 150g**: All root docs updated.

### Session 121: Prod Unwrap Deep Audit (Jul 18, 2026)

- **Full 14-crate production unwrap/expect audit**: Scanned all `.rs` files across all 14 crates,
  excluding `#[cfg(test)]` blocks, test-only modules, and test files. Result: **0 `.unwrap()`**
  and **10 `.expect()`** in production code. All 10 are justified invariant guards or lazy-init
  patterns, annotated with `#[expect(clippy::expect_used, reason = "...")]` and documented with
  `# Panics` sections:
  - `nestgate-rpc` (5): `OnceLock<StorageState>` / `OnceLock<ContentState>` initialization
  - `nestgate-core` (4): `PoolHandle` / `PoolBlockGuard` structural invariant enforcement
  - `nestgate-api` (1): `chrono::DateTime::from_timestamp(0, 0)` in deprecated REST `const fn`
  - All other 11 crates: **0** production unwrap/expect
- **Wave stamps → 150d**: All root docs updated from 150b. Three-domain model (`nestgate.io`
  as data service point) noted from ecosystem blurb.

### Session 120: Dependency Bumps, Socket Ecosystem Segment, Scorecard Audit (Jul 18, 2026)

- **99 dependency patch bumps**: All semver-compatible updates applied — blake3 1.8.5, bytes 1.12.1,
  chrono 0.4.45, clap 4.6.2, dashmap 6.2.1, futures 0.3.33, tokio-util 0.7.16, zeroize 1.9.0,
  and 91 others. Full test suite passes (1,630 tests, 0 failures).
- **Socket path ecosystem segment (GAP-036 alignment)**: Legacy flat socket paths
  (`$XDG_RUNTIME_DIR/{service}.sock`) evolved to include the ecosystem path segment
  (`$XDG_RUNTIME_DIR/<ecosystem>/{service}.sock`). Fixed in discovery (`discover_unix_socket_from_env`),
  launcher (`get_nestgate_socket_path_from_env_source`), and server fallback (`get_socket_path`).
  Tests updated to verify new layout. Converges legacy paths toward `SocketConfig` canonical layout.
- **Dimensional scorecard audit**: 1,710 tests (1,630 pass + 80 ignored), 0 clippy warnings,
  0 fmt drift, 0 debt markers, 0 unsafe code, 0 files >800L. Confirmed for ecosystem report.
- **Wave stamps → 150b**: All root docs updated from 149b.

### Session 119: Dimensional Audit, cargo fmt, GAP-038 Socket Liveness (Jul 18, 2026)

- **`cargo fmt --all`**: Reformatted 133 files to resolve format drift detected during
  ecosystem-wide dimensional review (Wave 149b).
- **GAP-038: PID sidecar liveness check**: `is_socket_owned_by_live_process()` reads the
  `{socket}.pid` sidecar and probes with `kill(pid, 0)` via `rustix::process::test_kill_process`.
  Both `SocketConfig::prepare_socket_path()` and `IsomorphicIpcServer::prepare_socket_path()`
  now refuse to unlink a socket owned by a live process (returns error instead of stealing).
  EPERM treated as "process exists" (handles cross-user probing). 5 new tests: stale PID,
  missing sidecar, own PID, live PID (init), non-numeric PID.
- **`is_btsp_required` re-export → `#[cfg(test)]`**: Production-dead re-export in
  `btsp_client.rs` gated to test-only (was masked by unfulfilled `#[expect(dead_code)]`).
- **Wave stamps → 149b**: All root docs, sporeprint, guides updated from 144b to 149b.
- **Dimensional audit aligned**: nestGate scorecard vs ecosystem review — 0 clippy warnings,
  0 fmt drift, 0 debt markers, 0 unsafe, 0 files >800L, 10 documented production `.expect()`,
  0 `panic!`/`todo!`/`unimplemented!`, 1,630+ tests pass.
- **PROJECTS_PATH CAS wiring verified**: Blurb lists as "Open" but confirmed complete since
  Session 114 (Wave 143b). Implementation in `footprint_base_path()` with 3 tests.

### Session 118: Deep Debt Sweep — Dead Code Cleanup, Let-Chains, Clippy Zero (Jul 16, 2026)

- **292 dead code warnings → 0**: Removed 32 stale import/re-export lines via `cargo fix`;
  gated 7 stub handler modules (`auth_production`, `hardware_tuning`, `workspace_management`,
  `zero_cost_api_handlers`, `rest`, `rest::rpc`) with justified `#[expect(dead_code, reason = "...")]`;
  removed dead `AnalysisConfigCanonical` type alias; fixed 4 unfulfilled lint expectations.
- **8 let-chain modernizations**: Collapsed nested `if let ... { if ... }` to Rust 2024
  `if let ... && ...` syntax across `nestgate-config` (1), `nestgate-discovery` (3),
  `nestgate-platform` (1), `nestgate-rpc` (3).
- **30 clippy errors → 0**: Fixed empty-line-after-doc, redundant `pub(crate)` in private modules,
  struct field naming (3 deprecated REST types), unnecessary wraps (7 functions), unused async (4 stubs),
  needless pass-by-ref-mut (3), unfulfilled lint expects (2).
- **Removed unfulfilled `async_fn_in_trait` expects**: `ZeroCostApiHandler` and `ZeroCostDatasetManager`
  traits no longer need this lint gate (stabilized in Rust 2024).
- **Unused `BTreeMap` import removed** from `nestgate-rpc` footprint query tests.
- **1710 tests pass, 0 failures** across full workspace.

### Session 117: Phase 2 Transport — TransportStream + TransportListener (Jul 16, 2026)

- **`TransportStream` enum**: Canonical ecosystem-standard stream type (UDS | TCP) with
  `AsyncRead + AsyncWrite` enum dispatch, replacing the internal `IpcStream` which is
  now a backward-compatible type alias. Lives in `nestgate-rpc::isomorphic_ipc::transport_stream`.
- **`TransportListener` enum**: Unified bind/accept for server-side transport (UDS | TCP).
  `bind_unix()`, `bind_tcp()`, `from_tcp()`, `accept() -> (TransportStream, peer_label)`,
  `display_address()`, `unix_path()`, and `Display` impl.
- **Server accept loop unified**: `IsomorphicIpcServer::try_unix_server` now binds via
  `TransportListener::bind_unix` and dispatches through a shared `serve_listener()` method.
  `TcpFallbackServer` accept paths also refactored to `TransportListener::bind_tcp`.
  Both use `handle_connection(TransportStream)` instead of transport-specific handlers.
- **Client connect consolidated**: `JsonRpcClient::connect_unix` and `connect_tcp` now
  delegate to `connect_transport(TransportEndpoint)` — no more raw `UnixStream::connect`
  or `TcpStream::connect` in client code.
- **`IpcStream` retired as primary type**: Re-exported as `type IpcStream = TransportStream`
  for backward compatibility. `AsyncStream` marker trait removed (dead code).
- **`connect_transport()` canonical function**: Moved from `streams.rs` to
  `transport_stream.rs` (streams delegates). Returns `TransportStream` directly.
- **7 new tests**: UDS roundtrip, TCP roundtrip, TCP listener accept, mesh relay error,
  UDS nonexistent error, listener display format, transport_type assertions.
- **Registry updated**: `transport_evolution` comment now describes full Phase 2 scope
  (server + client abstraction, not just outbound Wave 101).

### Session 116: Typed JSON-RPC errors, visibility tightening, hardcoded path elimination (Jul 16, 2026)

- **Canonical `JsonRpcErrorCode` enum**: New `nestgate_types::transport::jsonrpc` module — single
  source of truth for JSON-RPC 2.0 error codes (`ParseError`, `InvalidRequest`, `MethodNotFound`,
  `InvalidParams`, `InternalError`, `AuthRequired`) with `code()`, `default_message()`, and
  `Display` impl.
- **Canonical `JsonRpcError` struct**: Replaces 6 independent `JsonRpcError` definitions scattered
  across `nestgate-api` (2), `nestgate-rpc` (3), and `nestgate-rpc::jsonrpc_client` (1). Unified
  on `Cow<'static, str>` message, with factory methods (`parse_error()`, `invalid_params(detail)`,
  `internal(detail)`, `auth_required()`, `with_data(code, msg, json)`).
- **~97 stringly-typed JSON-RPC error sites → typed**: All production `json!({ "code": -326xx })`
  and `JsonRpcError { code: -326xx, message: Cow::Borrowed("...") }` patterns now use
  `JsonRpcErrorCode::*.code()` and `JsonRpcErrorCode::*.default_message()`. Zero raw `-326xx`
  literals remain in production code.
- **`pub(crate)` visibility tightening**: 10 handler modules in `nestgate-api` narrowed from
  `pub mod` to `pub(crate) mod` (`linux_proc`, `stub_helpers`, `auth_production`, `content_serve`,
  `coordination`, `health`, `performance_analytics`, `workspace_management`,
  `zero_cost_api_handlers`, `rest`). `models.rs` and deprecated `rest` module also tightened.
  Revealed 283 dead code items for future cleanup.
- **Hardcoded path elimination**: Removed `/opt/ecoPrimals/depot` fallback (2 sites in
  `coordination.rs` and `coord_handlers/query.rs`) — now requires `ECOPRIMALS_DEPOT_PATH` env var.
  Evolved security socket tier-6 fallback from hardcoded `/run/capability/security.sock` to
  XDG-based construction (`$XDG_RUNTIME_DIR/{ecosystem}/security.sock`).
- **Dependency audit**: CLEAN — zero C/native crypto. Pure Rust sovereign stack confirmed:
  `rustls-rustcrypto`, vendored `rustls-webpki`, `blake3[pure]`, `chacha20poly1305`.
- **File size audit**: CLEAN — zero files >800 lines in production code (max 760L).
- **11 new tests**: 10 for `JsonRpcErrorCode`/`JsonRpcError` (serde roundtrip, code values,
  factory methods, Display), 1 for `internal_error()` no-arg convenience.

### Session 115: ErrorContextExt trait — map_err(format!()) P0 evolution (Jul 16, 2026)

- **`ErrorContextExt` trait**: New domain-specific `Result` extension trait in `nestgate-types`
  that replaces the verbose `map_err(|e| NestGateError::variant(format!("ctx: {e}")))` pattern
  with ergonomic one-liners: `.io_ctx("ctx")`, `.net_ctx("ctx")`, `.internal_ctx("ctx")`,
  `.api_ctx("ctx")`, `.validation_ctx("ctx")`, `.security_ctx("ctx")`.
- **152 call sites converted** across 34 files. 42 remaining sites use runtime-interpolated
  context strings (e.g., `{family_id}`, `{hash}`) that legitimately need `format!`.
- **7 new tests** for `ErrorContextExt` covering all 6 domain methods plus Ok passthrough.
- **Zero unused imports**: Cleaned up `NestGateError` imports that became redundant after
  conversion (e.g., `jsonrpc.rs`, `jwt_claims.rs`).

### Session 114: PROJECTS_PATH CAS wiring + String::from R8 sweep (Jul 16, 2026)

- **footPrint PROJECTS_PATH wiring** (Wave 143b P2): `footprint_base_path()` now checks
  `PROJECTS_PATH` env var first, falling back to standard CAS layout
  (`{storage_base}/datasets/{family}/_footprint`). Three new tests validate override,
  empty-string fallback, and unset fallback. Capability registry and env vars guide updated.
- **`String::from` → `.into()` round 8**: 2,500+ conversions across 382 production files
  workspace-wide. Files with ambiguous `impl Into<Cow<'static, str>>` targets reverted to
  preserve compilation — those call sites need typed error helper infrastructure (P0 item).
- **Cow-parameter cleanup**: 6 call sites to `configuration_error_detailed` and
  `internal_error` fixed — bare `&str` literals passed directly instead of `.into()` since
  `&str: Into<Cow<'static, str>>` trivially holds.

### Session 113: Deep debt sweep — production mock evolution, String::from round 7 (Jul 16, 2026)

- **Production mock evolution**: ZFS performance `Default` impls (`PoolPerformanceMetrics`,
  `SystemResourceMetrics`, `IoStatistics`, `ZfsPerformanceMetrics`) no longer fabricate data
  (was 80K IOPS, 16GB/8GB memory, 100GB IO, 0.85 ARC hit ratio). All now zero-default, meaning
  health endpoints report `0` rather than fake-healthy when ZFS is absent.
- **Tier utilization now real**: `get_real_tier_utilization()` in `health.rs` replaced hardcoded
  ratios (0.65/0.45/0.25) with actual `used/(used+available)` computation from ZFS dataset
  properties, using existing `pool_helpers::parse_size_with_units`.
- **AI confidence now computed**: `ai_response_with_actions()` no longer returns hardcoded 0.85.
  Computes mean confidence from provided `SuggestedAction` list; returns 0.0 when empty.
- **Missing doc**: Added doc comment for `ZfsError` enum in dev-stubs (clippy `missing-docs` fix).
- **`String::from` → `.into()` round 7**: 21 conversions across 11 production files in
  `nestgate-rpc` (`tarpc_server` 6, `socket_config` 3, `zfs_handlers` 2, `bonding_handlers` 2,
  `semantic_router/session` 2, `capability_methods` 1, `content_federation_handlers` 1,
  `unix_adapter` 1, `btsp_client` 1, `tarpc_types/storage` 1, `isomorphic_ipc/server` 1).
- **Audit clean**: No files >800L (max 760). No hardcoded primal names in runtime code.
  FHS paths all have env-var fallback chains. No `todo!()` / `unimplemented!()` in production.

### Session 112: Deep debt sweep — visibility tightening, unwrap_or, infallible nonce (Jul 16, 2026)

- **Visibility tightening**: `btsp_client`, `btsp_phase3`, `primal_announce` modules narrowed
  from `pub` to `pub(crate)` in `nestgate-rpc`. These are internal-only modules not used by
  external crates. Exposed hidden dead-code lint on `BtspClient` surface (justified
  `#[expect]` added — forward-looking security primal integration surface).
- **Infallible nonce**: `generate_server_nonce()` return type simplified from
  `Result<[u8; 32]>` to `[u8; 32]` — `rand::rng().fill_bytes()` cannot fail. Removes
  unnecessary `?` at call site and `.expect()` in tests.
- **`unwrap_or_else(|| String::from(...))` → `.into()`**: 31 conversions across 18 files,
  making default-value construction idiomatic.

### Session 111: Deep debt sweep — streaming clone elimination, cast safety (Jul 15, 2026)

- **Streaming hot-path clone elimination**: Refactored 4 streaming function signatures
  (`content_store_stream_begin`, `content_store_stream_chunk`, `content_retrieve_stream_begin`,
  `storage_retrieve_stream_chunk`) from `params: Value` to `params: &Value`. Removes 4
  unnecessary `.clone()` calls in `content_ops.rs` that were copying entire base64 chunks
  (potentially MBs) on every HTTP streaming operation. 16 files updated, 9 production callers.
- **Cast safety**: Fixed `u64 as u8` truncation in `transport/security.rs` that could silently
  overflow byte values >255. Now uses `u8::try_from(n).ok()` to safely discard out-of-range.
- **`String::from` → `.into()` round 6**: 55 conversions across 6 production files
  (`transport/jsonrpc.rs` 9, `discovery/registry.rs` 13, `discovery/performance.rs` 14,
  `config/authorization.rs` 4, `config/environment.rs` 9, `config/services.rs` 6).
  Remaining instances confirmed >95% test-only.
- **Cross-arch 14/14**: Reported nestGate Session 109 completion to overwatch. All 14 ecosystem
  primals now cross-arch adopted.

### Session 110: Deep debt sweep — production mock evolution, metrics honesty (Jul 15, 2026)

- **Production mock elimination**: 11 ZFS handlers in `handlers_production.rs` that returned
  fake success with hardcoded data now return honest `"not_implemented"` status with descriptive
  messages indicating what integration is needed (`zfs get`, `zfs snapshot`, `iostat`, etc.).
- **Metrics honesty**: `metrics_collection.rs` no longer fabricates system memory (was hardcoded
  `16GB/8GB/8GB`) — reads `/proc/meminfo` at runtime with zero-fallback. ARC fallback ratio
  changed from misleading `0.85` to `0.0` when no ZFS data available. ARC fallback sizes
  changed from `4GB/8GB` to `0`.
- **`String::from` → `.into()` round 5**: 7 conversions in production code
  (`handlers_production.rs` 5, `error/data.rs` 1, `metrics_collection.rs` 1). Top-5 remaining
  files (backends/mod.rs 48, cert/types.rs 35, registry.rs 34) confirmed 95% test-only.
- **Audit**: Confirmed no files >800L (max 689), no primal name coupling in runtime code,
  pure-Rust dependency posture (no `-sys` crates), centralized config with env overrides.
  `map_err(format!)` patterns (225 sites) analyzed — all use protocol error types, not
  `anyhow`, so `.context()` conversion requires typed error variants (deferred).

### Session 109: Cross-architecture adoption — Windows check PASS (Jul 15, 2026)

- **Wave 141a**: Per-primal cross-architecture handoff. `cargo check --target x86_64-pc-windows-gnu` now **passes** (0 errors).
- **Category 3 (Platform FS)**: `rustix::fs::statvfs` in storage detector gated behind `#[cfg(unix)]`.
- **Category 1 (UDS transport)**: All `UnixStream`/`UnixListener` imports and usage gated
  behind `#[cfg(unix)]` across 9 files in `nestgate-rpc` and `nestgate-api`. TCP fallback
  path remains always available. Non-Unix platforms get clear error messages directing to TCP.
- **Platform readiness**: nestGate can now compile for Windows targets. Transport abstraction
  (Phase 2 `primal-transport` crate) will provide full runtime UDS↔NamedPipe dispatch.

### Session 108: Deep debt sweep — test fixture gating, platform audit, String::from (Jul 15, 2026)

- **Test fixture gating**: `create_test_certificate()` and `create_expired_certificate()` in
  `cert/utils.rs` gated with `#[cfg(test)]` — no longer leak test fixtures into production binary.
  `CertificateType` import moved into cfg-gated scope.
- **Platform FS audit**: All `PermissionsExt` / `std::os::unix` usage confirmed behind
  `#[cfg(unix)]` guards (3 sites in nestgate-installer). No Phase 3 cross-platform blockers.
- **`String::from("literal")` → `.into()` round 4**: 63 conversions
  (`pools.rs` 31, `knowledge.rs` 13, `system_config.rs` 9, `cert/utils.rs` 10).

### Session 107: Deep debt sweep — String::from, Result typing, thiserror, enum #[default] (Jul 14, 2026)

- **`String::from("literal")` → `.into()` sweep** (3 rounds): ~425 conversions across 36
  production files in 9 crates. Fixed `.into()` ambiguity in `impl Into<String>` contexts
  (UniversalZfsError::internal). Type annotations added for `Vec::new()` inference.
- **`Result<_, String>` → `Result<_, &'static str>`**: 8 functions converted across
  `adapter_types`, `storage/config`, `response/mod`, `websocket`, `tarpc_server`.
  3 promoted to `const fn` (`validate_api_response`, `validate_success_response`,
  `ZfsConfig::validate`).
- **thiserror**: `ZfsError` (dev_stubs) converted from manual Display/Error to
  `thiserror::Error` derive.
- **Enum `#[default]` migration**: `RequestPriority`, `LogLevel`, `Environment` —
  removed manual `impl Default` blocks in favor of `#[default]` variant attribute.
- **Dead code cleanup**: Removed unused `ZeroCostDatasetInfoExtended` type and
  8 redundant auto-generated doc comments from dev_stubs/zfs/types.rs.
- **Hardcoded path elimination**: `/opt/nestgate` install path → `NESTGATE_INSTALL_PATH`
  env override (4 sites in installer config).
- **Clone elimination**: 1 redundant `.clone()` removed in pool_operations.rs (6 other
  clones verified necessary).
- **Production mock audit**: All stub/mock surfaces (`http_client_stub.rs`,
  `orchestrator_registration.rs`, `dev_stubs/`) confirmed feature-gated — no production leak.

### Session 106: COORD-ACTIVATE + deep debt sweep (Jul 11, 2026)

- **COORD-ACTIVATE** (Wave 136b): Coordination backend fully wired to ALL RPC surfaces:
  - New `coord_ops.rs` stateless bridge module (mirrors `content_ops` pattern)
  - HTTP JSON-RPC (`/jsonrpc`): 14 `coord.*` methods via `handle_coord_method`
  - Transport handler: 14 `coord.*` methods via `coord_ops` delegation
  - `UNIX_SOCKET_SUPPORTED_METHODS`: 13 coord methods added (capability advertisement)
  - `provided_capabilities`: "coordination" group with all method names
  - `primal_announce`: "coordination" added to announced capabilities + method filter
  - `capability_registry.toml`: `[capabilities.coordination]` with full protocol docs
  - `NESTGATE_CAPABILITY_LABELS`: "coordination" added
- **Deep debt — thiserror sweep**: `SimdError` (nestgate-core), `ZeroCostError` (nestgate-security),
  `ApiError` (nestgate-api) converted from manual Display/Error to `thiserror::Error` derive.
  `ApiError` gains `#[from]` for `NestGateError`, `io::Error`, `serde_json::Error`.
- **Deep debt — self-knowledge**: 6 runtime strings naming other primals (`songBird`,
  `loamSpine`, `sweetGrass`, `rootPulse`) replaced with capability-type references.
- **Deep debt — hardcoding**: `DEFAULT_SECURITY_SOCKET_PATH` const → `default_security_socket_path()`
  fn with `NESTGATE_SECURITY_SOCKET` env override. CLI placeholder URL fixed.
- **Deep debt — production mocks**: `health.rs` fake metrics (hardcoded 0.45 warm, 150 completed,
  50GB migrated) replaced with real tier utilization queries and honest zero-defaults.
- **Deep debt — idiomatic Rust**: 8 `validate()` fns: `Result<_, String>` → `Result<_, &'static str>`;
  3 promoted to `const fn`; 30+ `String::from("literal")` → `.into()`.

### Session 105: NESTGATE-ANDROID-01 — UDS fatal on Android (Jul 7, 2026)

- **NESTGATE-ANDROID-01 fix** (Wave 133a): nestGate was crashing on grapheneGate (Android)
  because UDS bind was attempted even when `PRIMAL_BIND_MODE=tcp_only`. Three defensive fixes:
  1. **`service.rs`**: `PRIMAL_BIND_MODE=tcp_only/tcp` now bypasses the `socket_requested`
     check entirely — goes straight to HTTP mode even when `NESTGATE_FAMILY_ID` is set.
  2. **`server/mod.rs`**: `IsomorphicIpcServer::start()` skips `try_unix_server()` and goes
     directly to TCP fallback when `PRIMAL_BIND_MODE=tcp_only/tcp` (defense in depth).
  3. **`socket_config.rs`**: Empty `NESTGATE_SOCKET=""` and `BIOMEOS_SOCKET_DIR=""` are now
     filtered as unset — prevents empty-string tier-1 override producing an empty bind path.
  - 6 new tests: 4 for `is_tcp_only_bind_mode`, 2 for empty-env-var filtering.
  - Fixed pre-existing clippy lints in `platform_detection.rs` (stale `#[expect]`, unescaped
    `SELinux` in doc comment).

### Session 104: CI-DIV-03 linker convergence (Jul 6, 2026)

- **CI-DIV-03 fix** (Wave 133a): `.cargo/config.toml` `aarch64-unknown-linux-musl` linker
  changed from `ld.lld` to `aarch64-linux-gnu-gcc` (ecosystem standard used by all 12 other
  primals). Removes the `apt install lld` build host dependency. The musl safety rustflags
  (`link-self-contained=yes`, `relocation-model=static`, `target-feature=+crt-static`) are
  preserved — those prevent the static-PIE segfault on musl ≤1.2.2, not the linker choice.
  Dropped `linker-flavor=ld` (only needed for raw ld-style linkers).

### Session 103: riboCipher signal acceptance on UDS (Jun 14, 2026)

- **riboCipher `[0xEC, 0x01]` prefix acceptance** (Wave 113 guideStone amendment): all three
  connection entry points — production UDS (`IsomorphicIpcServer::handle_unix_connection`),
  legacy UDS (`connection::handle_connection`), and TCP fallback
  (`TcpFallbackServer::handle_tcp_connection`) — now peek at the first 2 bytes via `fill_buf()`
  and consume the riboCipher prefix if present, before any BTSP or JSON-RPC parsing. Plain
  JSON-RPC clients (no prefix) are unaffected.
  - `RIBOCIPHER_PREFIX` constant and `strip_ribocipher_prefix()` helper in `protocol.rs`.
  - 7 new tests: constant value, prefix stripping, no-op on plain JSON, empty stream, single
    byte, wrong second byte, full JSON-RPC roundtrip after prefix strip.

### Session 102: STARTUP-NG-01 — default HTTP in server mode (Jun 11, 2026)

- **STARTUP-NG-01 (Stream 1)**: `nestgate server` now defaults to HTTP enabled. Previously
  socket-only was the default and `--enable-http` was needed. The guideStone standard primal
  startup contract (`$PRIMAL server --bind-mode $PRIMAL_BIND_MODE --port $PORT`) requires HTTP
  as the universal transport. Changes:
  - Removed `--enable-http` flag; HTTP is now the default for `nestgate server` / `nestgate daemon`.
  - `--socket-only` flag added as the explicit opt-out for NUCLEUS inter-primal IPC.
  - `PRIMAL_BIND_MODE` env respected: `tcp_only`/`tcp` forces HTTP on, `uds_only`/`uds` forces
    socket-only, regardless of CLI flags.
  - Legacy `nestgate-server` symlink also defaults to HTTP.
  - 7 new tests for `resolve_enable_http` covering default, flag, and all `PRIMAL_BIND_MODE` values.
  - 3 CLI parse tests updated/added: `server_defaults_http_enabled`, `server_socket_only_flag_disables_http`.
- **Coverage**: 10 new tests for `commands/env.rs` — `env_port_if_set_source`, `tcp_jsonrpc_default_port_requested_source`, `jsonrpc_tcp_truthy` (truthy/falsy values).

### Session 101b: NG-DOWNCAST-01 fix + doc refresh + debris cleanup (Jun 10, 2026)

- **NG-DOWNCAST-01 fix**: `is_platform_constraint()` downcast was failing when `io::Error` was
  wrapped through `.context()` or `anyhow::anyhow!()` — the direct `downcast_ref::<io::Error>()`
  only matched the top-level error type. Introduced `find_io_error()` which walks the full
  `source()` chain to find nested `io::Error`. Fixed `UnixListener::bind` error path to use
  `.context()` (preserves type) instead of `anyhow::anyhow!()` (stringifies, destroys type).
  7 new tests cover chain-walking, context-wrapped IO errors, bind mode env vars, and deeply
  nested errors.
- **Root docs refresh**: 8 root markdown files (README, STATUS, START_HERE, QUICK_START,
  QUICK_REFERENCE, CONTRIBUTING, DOCUMENTATION_INDEX, CAPABILITY_MAPPINGS) updated from
  Session 92 → Session 101 with honest test counts: 3,863 total (2,325 lib, 874 RPC).
- **Registry sync**: Root `capability_registry.toml` synced from canonical `config/` source
  (was 11 lines behind, missing `transport_evolution = "phase2"`). Crosscheck test pointed at
  canonical `config/` path to prevent future drift.
- **Gitignore cleanup**: Removed stale showcase/bioinformatics entries and dead `genomeBin` comment.
- **cargo clean**: Freed 120.9 GB of build cache; clean rebuild from scratch validated.

### Session 101: Deep Debt Sweep Pass 3 — coverage sprint, capability TTL dedup, lint cleanup (Jun 10, 2026)

- **Coverage sprint — 43 new tests** across 4 previously untested production modules:
  - `tls::tests`: 11 tests covering `TlsSecurityConfig::validate()` (enabled/disabled, empty
    cert/key path rejection, valid paths), `production_hardened`/`development_optimized`/
    `compliance_focused`/`production_hardened` certificate presets, `CertificateManagementConfig::merge`
    field override semantics, and `SslConfig` defaults (TLSv1.2).
  - `safe_migration::tests`: 10 tests covering `SafeConfigMigration::new()`/`default()` rule
    count, `migrate_with_backup` backup creation, rollback with/without backup, `validate_migration`
    on valid/invalid configs, per-rule validation (`required_fields`, `value_ranges`), and
    backup flag tracking across migration lifecycle.
  - `migrator::tests`: 14 tests covering `ConfigMigrator::new()` initial state, dry-run migration,
    empty source type rejection, rollback without backup, report generation, `from_primary_config`/
    `from_unified_config`/`from_final_config` parsing and step tracking, `validate_source`/
    `analyze_source`/`map_configurations`/`perform_migration` stub guards.
  - `dispatch::tests`: 7 tests covering `discovery_capability_register` param validation
    (missing params, missing capability, missing endpoint, success) and `route_register`
    (no params defaults, custom TTL, custom gate_id).
  - `protocol::tests`: 1 test for `CAPABILITY_ANNOUNCE_TTL` constant.
- **CAPABILITY_ANNOUNCE_TTL dedup**: Extracted `Duration::from_secs(60)` from 3 capability
  announcement call sites (`dispatch.rs`, `capability_methods.rs`, `tarpc_server/mod.rs`) into
  a single `protocol::CAPABILITY_ANNOUNCE_TTL` constant.
- **Lint cleanup**: Removed stale `#[expect(clippy::option_if_let_else)]` from
  `platform_detection.rs` (rule no longer triggers). Fixed `doc_markdown` lint for unescaped
  `SELinux` in doc comment.
- **Workspace result**: 3,790+ tests passing (1 pre-existing ZFS bridge failure), 0 clippy warnings.

### Session 100: Deep Debt Sweep Pass 2 — BLAKE3 centralization, constant dedup, coverage sprint (Jun 9, 2026)

- **BLAKE3 hash centralization**: Extracted `content_hash_hex()` and `content_cas_path()` into
  `storage_paths` module as the single canonical hashing and CAS path entry points. Eliminated
  repeated `blake3::hash(&data).to_hex().to_string()` expressions from 4 production files
  (`content_handlers.rs`, `content_stream.rs`, `content_federation_handlers.rs`, `external_handlers.rs`).
  Removed duplicate `content_cas_path()` from `content_stream.rs` (was identical to `content_key_path()`).
- **CONNECTION_IDLE_LIMIT dedup**: Consolidated 3 identical `Duration::from_secs(300)` definitions
  (in `connection.rs`, `isomorphic_ipc/server/mod.rs`, `tcp_fallback.rs`) into a single shared constant
  in `protocol.rs`. Connection handlers reference the canonical source.
- **Coverage sprint — 45 new tests**:
  - `template_storage::operations`: 19 tests covering store/retrieve roundtrip, input validation
    (empty name/family/user), family isolation, list filtering (user, tags, niche), community
    ranking (scoring, min usage, limit, niche filter), increment usage, success rate validation.
  - `storage_paths`: 13 tests covering `content_hash_hex()` determinism and collision resistance,
    `content_cas_path()` layout, `content_key_path()` delegation, `extract_namespace()` validation
    (valid, absent, path traversal, slashes, dot/underscore prefixes, empty), `manifest_path()` layout.
  - `validation::runner`: 6 tests covering `ConfigValidator::validate()`, `validate_strict()`,
    and `generate_report()` across valid, invalid, and warning configurations.
  - `protocol`: 1 test asserting `CONNECTION_IDLE_LIMIT` is 5 minutes.
- **Module visibility evolution**: `storage_paths` module upgraded from `mod` to `pub(crate) mod`
  to enable cross-module access to shared CAS helpers (BLAKE3 hash, CAS path).
- **Workspace result**: 3,790+ tests passing, 0 new failures, 0 clippy warnings.

### Session 99: Deep Debt Sweep — production stubs → real implementations, dependency hygiene, legacy env deprecation (Jun 8, 2026)

- **Security auth HMAC evolution**: `validate_token_signature` now verifies HMAC-SHA256 signatures
  (was: `!token.is_empty()`). `create_token` appends HMAC-SHA256 hex signature to payload.
  `ZeroCostJwtProvider::verify_signature` and `authenticate` evolved from fake acceptance
  to real HMAC-SHA256 sign/verify. 4 new tests (tampered, wrong-key, refresh, cross-key rejection).
- **Legacy env deprecation warnings**: `BEARDOG_SOCKET` and `BEARDOG_FAMILY_SEED` now emit
  `warn!` with migration guidance when resolved. `SECURITY_PROVIDER_SOCKET` / `SECURITY_SOCKET`
  and `FAMILY_SEED` / `SECURITY_FAMILY_SEED` remain the preferred names.
- **Unused dependency removal**: `getrandom` removed from `nestgate-core`, `etcetera` removed
  from `nestgate-canonical` and `nestgate-platform` (zero usage in source).
- **Migration framework validators evolved**: `validate_required_fields` checks
  `storage.default_backend` non-empty. `validate_value_ranges` checks `storage.enabled`.
  `validate_source` / `analyze_source` guard against empty `source_type`. Fixed typo
  `validatevalue_ranges` → `validate_value_ranges`. Removed `#![expect(clippy::unnecessary_wraps)]`
  — validators now genuinely can fail.
- **TLS validate() evolved**: Checks cert_path and key_path are non-empty when TLS is enabled
  (was: always `Ok(())`).
- **Hardware helpers renamed**: `create_stub_*` → `snapshot_*` across `stub_helpers.rs`,
  `dev_stubs/hardware.rs`, and `dev_stubs/mod.rs`. Functions were already reading real procfs
  data — names now reflect actual behavior.
- **Workspace result**: 13,120 total tests (+4 new), 0 new failures, 0 clippy warnings.

### Session 98: Transport Evolution Phase 2 — outbound IPC migration to connect_transport() (Jun 8, 2026)

- **btsp_client.rs**: All 3 `connect_unix()` calls migrated to `connect_transport()` via shared
  `BtspClient::connect()` helper. Eliminated `socket_path_str()` UTF-8 conversion — `TransportEndpoint::uds()`
  accepts `PathBuf` directly.
- **storage_encryption.rs**: `from_provider()` secret key retrieval now routes through transport abstraction
  instead of raw `connect_unix()`.
- **primal_announce.rs**: Coordinator announce connection migrated to `connect_transport()`. Dead
  `coordinator_str` intermediate variable eliminated.
- **capability_discovery.rs**: Both env-driven UDS paths and standard orchestration path now connect
  via `TransportEndpoint::uds()` + `connect_transport()`.
- **nestgate-api transport/security.rs**: All 4 `UnixStream::connect` calls eliminated — `connect()`,
  `send_request()`, `try_socket()` (glob probe and direct probe) all routed through transport layer.
  `tokio::net::UnixStream` import removed from module.
- **nestgate-security crypto/delegate.rs**: Both discovery-based and explicit-endpoint connections migrated.
- **nestgate-security authentication/security_primal.rs**: Raw `UnixStream::connect` + `writable()`/`try_write()`/
  `readable()`/`try_read()` evolved to idiomatic `AsyncReadExt`/`AsyncWriteExt` trait methods on `IpcStream`.
- **btsp_server_handshake/mod.rs**: Security provider connection migrated. Eliminated `security_path_str`
  UTF-8 conversion intermediate.
- **isomorphic_ipc/atomic/mod.rs**: Health probe `UnixStream::connect` + `into_split()` migrated to
  `connect_transport()` + `tokio::io::split()`.
- **CLI tools** (monitor, discover, service): Socket liveness probes migrated from raw
  `UnixStream::connect` to `connect_transport()` for uniformity.
- **Remaining raw connect sites**: Only transport layer implementations (`streams.rs`, `jsonrpc_client.rs`
  method definitions) and test code retain direct `UnixStream::connect` — correct by design.
- **Workspace result**: 13,116 total tests, 0 new failures, 0 clippy warnings.

### Session 97: Transport Evolution Phase 1 — ecosystem-standard TRANSPORT_ENDPOINT adoption (Jun 8, 2026)

- **`TransportEndpoint` type** (13 tests): Protocol-compatible with sourDough wire format.
  Serde-tagged enum (`uds`/`tcp`/`mesh_relay`) in `nestgate-types::transport`. Includes
  `from_env()` parsing, `is_local()` classification, and `Display` formatting.
- **`connect_transport()`** (3 tests): Polymorphic connection function in `nestgate-rpc` that
  routes UDS/TCP `TransportEndpoint` variants to `IpcStream`. MeshRelay returns a clear error
  pending songBird relay negotiation support.
- **`transport_to_ipc_endpoint()`** (3 tests): Bridge from new `TransportEndpoint` to legacy
  `IpcEndpoint` for backward-compatible code paths during incremental migration.
- **`JsonRpcClient` transport evolution**: Internal stream type evolved from `BufReader<UnixStream>`
  to `BufReader<IpcStream>`. Added `connect_transport()` method (ecosystem standard) and
  `connect_tcp()` method. All 10 existing tests pass unchanged — backward-compatible.
- **`IpcStream` now `Debug`**: Added `#[derive(Debug)]` for improved error reporting.
- **`resolve_outbound_endpoint()`** (3 tests): Transport-aware outbound IPC resolution helper.
  Checks `TRANSPORT_ENDPOINT` first (launcher-injected), falls back to legacy XDG/TCP discovery.
  Returns `OutboundEndpoint` enum for incremental adoption by outbound call sites.
- **Binary entry point**: `run_daemon()` logs `TRANSPORT_ENDPOINT` status at startup (set/not-set/parse-error).
  `start_http_mode()` explicitly documented as Tier 5 fallback per ecosystem transport standard.
- **Capability registry**: Added `transport_evolution = "phase1"` to `config/capability_registry.toml`.
- **Workspace result**: 13,116 total tests, 0 failures, 0 clippy warnings.
- **Compliance**: `TRANSPORT_ENDPOINT` accepted. `connect_transport()` available. Production default
  is socket-only (no TCP self-bind). `--port`/`--enable-http` retained as Tier 5 debug fallback.

### Session 96: Coverage sprint Tier 2 — ZFS helpers, route handlers, StorageConfig, content_ops facade (Jun 6, 2026)

- **Route handler tests** (5 tests): `health_check`, `get_communication_stats` (zero + incremented),
  `get_events` (empty + populated). First direct coverage of `routes/handlers.rs` (~38 prod lines).
- **ZFS helpers parser tests** (18 tests): `parse_compression_type`, `parse_checksum_type`,
  `parse_dataset_status`, `parse_dataset_type`, `parse_storage_backend`, `parse_datetime` (RFC-3339
  + Unix epoch + bad string), `convert_engine_entry_to_dataset` (rich JSON + invalid JSON),
  `create_storage_backend` (filesystem + unsupported), `engine_entry_json_for_create`,
  `dataset_properties_from_engine` (None + rich). Covers ~140 previously untested prod lines.
- **StorageConfig tests** (5 tests): `from_environment()` with defaults, full env override, invalid
  values, serde roundtrip. Covers ~28 prod lines in `nestgate-config`.
- **content_ops facade tests** (3 tests): `publish`/`resolve` roundtrip, `promote` with alias,
  `collections` listing. Closes the last manifest operation without facade-level test coverage.
- **Workspace result**: 13,095+ total tests, 0 failures, 0 clippy warnings.

### Session 95b: Coverage sprint — content pipeline + HTTP handler dispatch (Jun 5, 2026)

- **Encrypted content roundtrip tests** (7 tests): `content_put`/`content_get`/`content_get_raw` with
  encryption, on-disk envelope verification, plaintext backward-compat, not-found/invalid-hash, no-sidecar.
- **JSON-RPC handler content dispatch** (7 tests): `content.put`/`get`, `exists`/`list`, `publish`/`resolve`,
  `collections`, `lifecycle.status`, unknown content method. All exercise `NestGateJsonRpcHandler::handle`
  through the HTTP entry point.
- **Content stream edge branches** (8 tests): `total_size: 0` empty upload fast path + dedup, oversized decoded
  chunk rejection, retrieve stream with valid hash, missing `stream_id`/`offset`/`data` params.
- Added `#[derive(Debug)]` to `RawContent` for test ergonomics.
- **Workspace result**: 13,064+ total tests, 0 failures, 0 clippy warnings.

### Session 95: Binary UDS compliance — native `--socket` on all entry paths (Jun 5, 2026)

- **`service start --socket PATH`**: Added `--socket` flag to `ServiceAction::Start` (was only
  on `server`/`daemon`). When provided, sets `NESTGATE_SOCKET` before service startup, ensuring
  UDS mode activates and the socket binds at the exact path. This unblocks VPS binary refresh
  for port-free deployment: `nestgate service start --socket /run/membrane/nestgate.sock`.
- **`IsomorphicIpcServer` legacy fallback fixed**: The `get_socket_path()` fallback (used when
  `SocketConfig::from_environment()` fails) now checks `NESTGATE_SOCKET` first, before falling
  back to `XDG_RUNTIME_DIR` or temp dir. Previously this fallback ignored the explicit socket
  path entirely.
- **CLI tests**: 4 new tests — `parse_server_socket_path`, `parse_service_start_socket_path`,
  `parse_service_start_without_socket`, `service_action_start_holds_socket_path`.
- **Workspace result**: 13,039+ total tests, 9,216+ lib tests, 0 failures, 0 clippy warnings.

### Session 94: Wave 78 parity + deep debt sweep (Jun 5, 2026)

- **`config/capability_registry.toml` — ecosystem convention**: Moved the root capability
  registry (294 lines, 18 capability sections, 81+ methods) to `config/capability_registry.toml`
  per Wave 78 ecosystem standard. Root file kept as backward-compat pointer.
- **Content pipeline coverage sprint**: 46 new tests across dispatch routing (10), storage path
  builders (19), content stream edge cases (9), and transport handler content dispatch (8).
- **`transport/handlers.rs` refactored**: 833 lines → 384 lines production + 449-line extracted
  test module (`handler_tests.rs`). Handler methods promoted to `pub(crate)` for clean test access.
- **Primal coupling decoupled**: `discover_biomeos_socket()` → `discover_coordinator_socket()`,
  `announce_to_biomeos()` → `announce_to_coordinator()`. Doc comments and log messages now refer
  to "ecosystem coordinator" not a specific primal. Protocol-level env var names kept for compat.
  `BEARDOG_SOCKET` documented as deprecated legacy alias in `storage_encryption.rs`.
- **ZFS placeholder evolution**: `convert_engine_to_placeholder_dataset()` → `convert_engine_entry_to_dataset()`
  with real JSON parsing from engine entries. Hardcoded compression/checksum/status replaced with
  parsed values or honest unknowns (`DatasetStatus::Maintenance`, epoch timestamps).
- **Production stubs → honest errors**: Hardware tuning `register_with_system()` /
  `release_system_resources()` now return `NestGateError::not_implemented` instead of silent
  success. Migration `restore_from_backup()` returns explicit not-implemented error.
- **`std::sync::Mutex` → `tokio::sync::Mutex`**: Latency tracker in `native_real/core.rs`
  now uses async-aware mutex to avoid blocking the tokio runtime under contention.
- **`.to_string()` → `String::from()` migration**: 32 conversions in `nestgate-zfs/command.rs`
  and `production_readiness/mod.rs` for workspace style consistency.
- **Workspace result**: 13,035+ total tests, 9,212+ lib tests, 0 failures, 0 clippy warnings.
  Net -213 lines (402 added, 615 removed).

### Session 93: HTTP content federation parity + content serving endpoint (Jun 4, 2026)

- **`GET /content/:hash` — direct HTTP content serving**: New endpoint serves raw
  content-addressed blobs by BLAKE3 hash with correct `Content-Type` from `.meta.json`
  sidecar (falls back to `application/octet-stream`). Immutable cache headers
  (`max-age=31536000, immutable`) and `ETag` set since BLAKE3 hashes never change.
  Designed for Caddy reverse proxy: `nestgate.io/<hash>` → NestGate `/content/<hash>`.
  New `content_ops::get_raw` bypasses base64 to return raw bytes directly.
- **HTTP transport parity for content streaming**: Surfaced 5 methods on `POST /jsonrpc`
  that were previously UDS-only — `content.replicate.pull`, `content.store_stream`,
  `content.store_stream_chunk`, `content.retrieve_stream`, `content.retrieve_stream_chunk`.
  Added `content_ops` wrappers in `nestgate-rpc` and wired both `NestGateJsonRpcHandler`
  (HTTP `/jsonrpc`) and `NestGateRpcHandler` (transport layer).
- **HTTP-surface federation tests**: 4 new integration tests in `crossgate_federation_tests.rs`
  exercise put → get, replicate.pull skip-local, chunked streaming → BLAKE3, and multi-blob
  federation — all through the `content_ops` layer (same path HTTP uses).
- **Content serve tests**: 5 tests in `content_serve.rs` (200 with correct MIME, 404
  for missing, 400 for invalid hash, BLAKE3 integrity verification, default MIME fallback).
- **JSON-RPC handler tests**: 5 new tests in `json_rpc_handler.rs` validate HTTP dispatch.
- **content_ops adapter tests**: 9 new unit tests (6 for streaming/federation + 3 for `get_raw`).
- **westGate ZFS readiness**: Verified `NESTGATE_STORAGE_BASE_PATH` is respected across all
  CAS paths. `primal.announce` reports `storage_backend: "zfs"` when configured. Ready for
  76TB cold storage.
- **Workspace result**: 12,574+ total tests, 9,100+ lib tests, 0 failures, 0 clippy warnings.

### Session 92: Deep debt evolution — fake success + hardcoding + env-race (Jun 3, 2026)

- **Load testing fake data eliminated**: `get_load_test_results`, `get_load_test_history`, and
  `get_performance_baselines` evolved from returning fabricated demo data to honest
  `501 NOT IMPLEMENTED`. 9 tests updated to assert the new contract across
  `load_testing_handler_read_tests.rs` and `load_testing_handler_edge_tests.rs`.
- **Hardcoded `/etc` paths evolved to XDG resolution**: TLS certificate defaults
  (`TlsConfig::default()`, `production()`, `compliance_focused()`, `production_hardened()`)
  now derive paths from `get_config_dir()/ssl/` instead of `/etc/ssl/`. ZFS key management
  defaults now resolve via `NESTGATE_CONFIG_DIR`/`XDG_CONFIG_HOME`/`HOME/.config/nestgate`.
  Workflow definitions dir uses `get_config_dir()/workflows`. Cache dir uses `std::env::temp_dir()`.
- **Hardcoded `/tmp` paths evolved**: Dev TLS cert presets use `std::env::temp_dir()`.
  Cache config uses `std::env::temp_dir()` for dev defaults.
- **SSL cert discovery made env-aware**: `CertificateDiscoverySettings` default now reads
  `SSL_CERT_DIR` env var before falling back to `/etc/ssl/certs`.
- **`String::from()` migration**: Remaining ~60 production `.to_string()` calls in
  `ai_first_example.rs` and `load_testing/` batch-converted to `String::from()`.
- **Env-var race conditions in `nestgate-config` fixed**: Added `#[serial]` to 20 tests across
  `storage_paths/paths.rs`, `sovereignty_config.rs`, `canonical_defaults.rs`,
  `network_environment.rs`, and `system.rs` that mutate env vars via `temp_env`.
- **Workspace result**: 12,551 total tests, 9,083 lib tests, 0 failures, 0 clippy warnings.

### Session 91: Zero test failures + stale assertion sweep (Jun 3, 2026)

- **Zero test failures**: Achieved 0 failures in both serial and parallel execution
  (previously 12-17 depending on thread count).
- **Stale assertion sweep**: 16 tests across 5 files were still asserting old "fake success"
  behavior from pre-Session 88. Updated to assert honest error responses:
  - `nestgate-api`: 12 auth tests (4 in `tests.rs`, 8 in `auth_production_tests.rs`)
  - `nestgate-config`: 1 migration chain test
  - `nestgate-discovery`: 3 network discovery tests
  - `nestgate-security`: 9 token/hybrid auth tests (4 in `tests.rs`, 5 in `hybrid_manager.rs`)
- **Env-var race condition fix**: Added `#[serial]` from `serial_test` to 55 filesystem-backed
  storage tests in `nestgate-rpc` that share `NESTGATE_STORAGE_BASE_PATH`. Tests now pass
  reliably in parallel execution.
- **Workspace result**: 2,279 lib tests, 749 RPC tests, 0 failures, 0 clippy warnings.

### Session 90: Content trust + /tmp evolution (Jun 3, 2026)

- **BLAKE3 integrity verification in `content.replicate.pull`** (P0): `pull_blob_from_remote`
  now hashes received bytes and rejects content where `blake3::hash(received) != cid`.
  Content is self-certifying — the hash IS the authority, regardless of source gate.
- **2 new content integrity tests**: `content_get_blake3_roundtrip_integrity` (multi-payload
  BLAKE3 verification through put→get cycle) and `corrupted_blob_detected_by_blake3_mismatch`
  (on-disk tampering detection).
- **`/tmp` hardcoding eliminated**: 3 production sites evolved to `std::env::temp_dir()`
  (socket discovery in `isomorphic_ipc/atomic/discovery.rs`, candidate dirs in
  `transport/security.rs`). Fourth site (`probes.rs`) retained — legitimate mount point probe.
- **Codebase metrics**: 11,546 test functions, 372,042 lines of Rust, 0 files >800L,
  0 unsafe, 0 clippy warnings.

### Session 89: Documentation & debris cleanup (Jun 3, 2026)

- **Canonical test counts**: Established from fresh `cargo test` runs — 3,732 workspace,
  2,267 lib-only, 747 RPC. Previous "12,522+" count corrected across all docs.
- **Root doc sweep**: Updated 14 markdown files with current session, dates, and metrics.
- **Broken `specs/` references**: Eliminated from 23 files — repointed to
  `capability_registry.toml` and `CAPABILITY_MAPPINGS.md`.
- **`capability_registry.toml`**: Version corrected from `"4.7.0-dev"` to `"0.5.0"`.
- **Method count**: `CAPABILITY_MAPPINGS.md` updated from 68 to 77 UDS methods.

### Session 88: Evolution sweep — fake success elimination, dependency hygiene (Jun 3, 2026)

- **Production honesty sweep**: Eliminated 9 fake-success paths that pretended to
  work without real implementations:
  - `CertificateManager::get_certificate_info` → `NotImplemented` (was returning `"valid"`)
  - `AuthMethod::Token` hybrid auth → error (was minting tokens without validation)
  - `authenticate()` HTTP handler → `401 UNAUTHORIZED` (was returning 200 with `success: false`)
  - `create_user()` → `501 NOT IMPLEMENTED` (was storing users without auth gate)
  - `storage_supports_capability` → `false` default (was always returning `true`)
  - `ConfigMigrator::perform_migration/map_configurations/finalize_migration` → `NotImplemented`
    (were reporting success without migrating)
  - `scan_network_for_service` → `NotImplemented` (was fabricating `http://` endpoints)
  - `get_available_interfaces` → loopback only (was fabricating `192.168.1.100` IPs)
- **Dependency hygiene**: Removed unused workspace deps `walkdir` and `async-stream`.
- **Auth manager**: Added 3 new tests exercising all `Role` variants and `add_user`/
  `validate_api_key` API. Forward-looking RBAC variants marked with
  `#[expect(dead_code)]` for IdP integration.
- **1,607 tests passing**, zero clippy warnings, zero fake production successes.

### Session 87: Deep debt sweep — modularization, honesty, idioms (Jun 3, 2026)

- **`storage_stream.rs` split (1,101L → 676 + 455)**: Extracted content-addressed
  CAS streaming into `content_stream.rs`. Shared session infrastructure (maps,
  TTL, upload/retrieve types) is `pub` in `storage_stream`; CAS-specific handlers
  (BLAKE3 finalize, CAS path layout) live in `content_stream`. Both under 800L.
- **CapabilityRouter honesty**: Replaced fake `"zfs-dataset-123"` success responses
  and silent `send_universal_request` success with explicit `NotImplemented` errors
  directing callers to JSON-RPC transport (UDS/TCP) or mesh relay. Removed stale
  `#[expect(clippy::unnecessary_wraps)]` from capability system module.
- **`String::from()` migration**: Batch-converted `"literal".to_string()` →
  `String::from("literal")` across 454 production files for ecosystem idiom
  consistency.
- **dispatch.rs param extraction**: Replaced 8 repeated `request.params.clone()
  .unwrap_or_else(|| json!({}))` patterns with shared `take_params()` helper.
  Merged identical `storage.retrieve_stream_chunk` / `content.retrieve_stream_chunk`
  match arms.
- **fsmonitor security defaults**: Evolved hardcoded `/etc/nestgate/keys` and
  `/var/log/nestgate/audit.log` to XDG-compliant resolution chains
  (`NESTGATE_CONFIG_DIR` → `XDG_CONFIG_HOME` → `$HOME/.config` → FHS fallback).
  Added 2 new tests for env-override behavior.
- **1,607 tests passing**, zero clippy warnings.

### Session 86: Wave 74 — ZFS integration tests, content streaming, snapshot RPC (Jun 3, 2026)

- **Cross-gate integration tests (P1)**: 7 new tests validating the full CAS
  lifecycle — content.put/get on custom storage base (simulated ZFS mount),
  BLAKE3 dedup on ZFS path, cross-gate push→pull integrity, content.exists
  accuracy, content.list enumeration, provenance metadata roundtrip.
- **Content streaming (P2)**: 4 new RPC methods for chunked CAS transfer:
  `content.store_stream`, `content.store_stream_chunk`,
  `content.retrieve_stream`, `content.retrieve_stream_chunk`. Reuses the
  existing 4 MiB chunk / session infrastructure from `storage.store_stream`.
  `content.store_stream_chunk` computes BLAKE3 on finalize and auto-deduplicates.
  Supports sporePrint's 226 pages without base64-in-JSON size limits.
- **ZFS snapshot RPC (P3)**: `zfs.snapshot.create` (auto-named
  `nestgate-{timestamp}`) and `zfs.snapshot.destroy` for point-in-time CAS
  dataset snapshots. Enables periodic federation checkpoints.
- **16 new tests**: 7 cross-gate integration, 3 content streaming, 3 ZFS
  snapshot validation, 3 content stream infrastructure.

### Session 85: Wave 73 — ZFS backend, cross-gate federation, mesh registration (Jun 3, 2026)

- **Storage base path unification (M1)**: `NESTGATE_STORAGE_BASE_PATH` env override
  now honored by `storage_base_path()`, enabling ZFS dataset mounts as the CAS root
  on westGate. Falls back to `{data_dir}/storage` when unset.
- **`content.replicate.pull` (M2)**: New pull-direction federation handler. Inverse of
  `content.replicate` — cold-storage gates pull blobs from hot gates. Diff-based:
  skips CIDs already present locally.
- **Extended `primal.announce` payload (M3)**: Now includes `gate_id` (from
  `NESTGATE_GATE_ID` / `NESTGATE_FAMILY_ID`), `endpoints` (UDS + TCP when
  `NESTGATE_API_PORT` set), `federation_methods`, and `storage_backend` (type
  `"zfs"` when `NESTGATE_ZFS_CAS_DATASET` set, else `"filesystem"`).
- **`route.register` method (M3)**: New semantic method for mesh capability
  registration. Writes storage + content capabilities to local route manifest
  with configurable TTL. Returns gate identity, federation endpoints, and
  storage backend info for cross-gate routing.
- **15 new tests**: `content.replicate.pull` validation (5), announce payload
  (8 including env-driven gate_id and ZFS backend), `route.register` dispatch (2).
- Capability registry updated with `content.replicate.pull`, `route.register`,
  and extended announce schema documentation.

### Session 84: Deep debt — /tmp centralization, idiomatic Rust, coverage (Jun 2, 2026)

- **`/tmp` hardcoding elimination** (12 production sites across 10 files):
  All socket, discovery, storage, and cache path fallbacks now use
  `std::env::temp_dir()` instead of hardcoded `/tmp/`. Affected crates:
  `nestgate-rpc` (socket_config, primal_announce, isomorphic_ipc/{discovery,
  launcher, server, tcp_fallback}), `nestgate-api` (transport/config),
  `nestgate-config` (storage_paths/resolve, capability_discovery),
  `nestgate-cache` (multi_tier), `nestgate-bin` (storage, discover).
- **Idiomatic `String::from()` migration**: Converted literal `.to_string()`
  calls to `String::from()` in production code paths — `adapter_connection.rs`
  (25 instances), `performance_analytics.rs` (18), `transport/config.rs` (3),
  `socket_config.rs` (1), `isomorphic_ipc/server/mod.rs` (1).
- **Coverage push** (10 new tests):
  - `storage_paths/resolve.rs`: 5 tests — temp_dir fallback, env var priority,
    TMPDIR passthrough, runtime_dir fallback, no-hardcoded-/tmp assertion.
  - `multi_tier_tests.rs`: 3 tests — cache base env var, XDG_CACHE_HOME, fallback.
  - `socket_config_resolve_prepare_tests.rs`: 1 test — tier 4 temp_dir.
  - Updated existing tests to assert `std::env::temp_dir()` instead of `/tmp/`.
- **Doc comment hygiene**: All updated modules have doc comments reflecting
  `std::env::temp_dir()` instead of literal `/tmp/` paths.
- **Zero clippy warnings**, all tests pass (12,500+).

### Session 82: Wave 67 audit response — version fix, coverage push, /tmp hardcoding (Jun 1, 2026)

- **Version regression fix**: Restored `version = "0.5.0"` to `[workspace.package]`
  and `version.workspace = true` on root `[package]` — upstream commits had regressed
  this to `0.1.0`, breaking all 21 crate builds.
- **DH-1 /tmp hardcoding fix**: Removed 3 hardcoded `/tmp/` paths in
  `nestgate-fsmonitor` config defaults (`queue.dat`, `dlq.dat`, backup location) —
  now uses XDG-compliant `fsmonitor_data_dir()` helper.
- **Coverage push** (27 new tests):
  - `federation_ops.rs`: 12 tests — git helpers (rev-parse, divergence, remote
    resolution), sync error paths, JSON-RPC transport error paths.
  - `fsmonitor/event_processing.rs`: 10 tests — defaults, serialization roundtrip,
    /tmp path assertions.
  - `fsmonitor/security.rs`: 5 tests — defaults, path assertions, serialization.
- **Tests**: 12,512 passing (up from 12,500).

### Session 81: Deep debt sweep — module split, honest metrics, coverage push (May 29, 2026)

- **Module split**: `content_federation_handlers.rs` (937L) split into
  `content_federation_handlers.rs` (525L) + `federation_ops.rs` (430L) —
  git operations, repo sync, and JSON-RPC transport extracted to dedicated module.
- **Honest metrics**: `ZERO_COST_PLACEHOLDER_*` constants replaced with
  `ZERO_COST_*_NOT_TRACKED` (value 0) — const-fn stack cannot track runtime
  state; returning fake data was misleading.
- **501 endpoint evolution**: ZFS REST not-implemented responses now return
  structured JSON with `"code": "NOT_IMPLEMENTED"` and capability discovery hint.
- **Network scaffold cleanup**: `discovery/config/network.rs` placeholder
  comments removed; doc comments reflect actual module purpose.
- **Coverage push**: 21 new tests — `linux_proc` (14 tests covering memory,
  CPU, disk, network, uptime, load, kernel), `content_ops` (7 tests covering
  put/get roundtrip, exists, list, federation error paths).
- **Tests**: 12,500 passing (up from 12,479).

### Session 80: Content federation — Wave 60 upstream targets (May 29, 2026)

- **4 new content federation methods**: `content.fetch_heads`, `content.push`,
  `content.replicate`, `content.sync` — HIGH priority for waterFall / rootPulse
  signal graph graduation from bash to Neural API.
- **`content.fetch_heads`** (ecosystem.check): read-only drift detection via
  `git ls-remote`; returns local/remote HEAD, behind/ahead counts, drift status.
- **`content.push`** (ecosystem.push): push to Forgejo periplasm or other remotes
  via system `git push`; reports per-repo success/failure.
- **`content.replicate`** (rootpulse.federate): cross-gate content blob transfer
  by BLAKE3 CID; diff-based (skips blobs the remote already has); supports both
  UDS and TCP targets.
- **`content.sync`** (ecosystem.pull): cascade-pull from remote sources; Neural
  API equivalent of `cascade-pull.sh`; `--ff-only` pulls with configurable
  parallelism, auto-remote resolution (forgejo-first, origin fallback), and
  optional `clone_missing` for new repos.
- **Full transport parity**: all 4 methods wired on all 4 surfaces — primary UDS
  dispatch, SemanticRouter, isomorphic IPC adapter, and HTTP API.
- **12 new tests**: input validation, error paths, parallel limits, missing repos.
- **capability_registry.toml**: content domain expanded from 8 to 12 methods with
  full param/return documentation.
- **DH-1 /tmp audit**: NestGate confirmed clean — not among the 8 offending primals.
- **Tests**: 12,479 passing (up from 12,467).

### Session 79: Documentation hygiene sweep (May 26, 2026)

- 9 root docs synchronized to Session 78 metrics (12,467+ tests, 83.61% coverage).
- Fixed stale `0.1.0` version refs in crate READMEs (`nestgate-core`, `nestgate-api`).
- Removed broken doc links in `ENVIRONMENT_VARIABLES.md`, `API_COLLABORATIVE_INTELLIGENCE.md`.
- Cleaned `benches/README.md` (legacy DashMap migration tracker replaced with concise note).
- Corrected stale "188 deprecated markers" claim in constants `MIGRATION_GUIDE.md`.

### Session 78: Deep debt sweep — hardcoding, stubs, idioms, coverage (May 26, 2026)

- **Hardcoded ecosystem paths evolved**: `discover_biomeos_socket` now derives
  socket names from `ecosystem_name(env)` instead of hardcoding `"biomeos.sock"`.
  Ecosystem directory segment already used `ECOSYSTEM_NAME` env since Session 73;
  this closes the socket filename gap.
- **Production stub removed**: `adaptive_backend::execute_internal` no longer
  returns simulated ZFS output — returns honest "ZFS unavailable" error so callers
  degrade gracefully instead of consuming fake data.
- **`impl Into<String>` modernization**: API error constructors (`ApiResponse`,
  `Diagnostic`, `CircuitBreaker`, `create_zfs_error`, `NestGateBinError`) now accept
  `impl Into<String>` — eliminates `.to_string()` allocation at call sites.
- **`String::from()` migration**: ~50 `"literal".to_string()` patterns replaced
  across security metadata, response utils, storage discovery, config modules.
- **Allocation-free lookups**: `supports_auth_method/encryption/signing` use
  iterator comparison instead of `Vec::contains(&String)`.
- **33 new tests** (12,434 → 12,467): `RetryConfig` exponential backoff (8),
  `CapabilityRouter` local/remote routing (9), ZFS dataset parsing (10),
  `AutoConfigurator` pipeline (6). Coverage: 83.24% → 83.61%.
- **Dep audit**: All external dependencies confirmed pure Rust — no C toolchain,
  no `ring`, no OpenSSL. Ecosystem sovereignty standard satisfied.

### Session 77: Version unification + coverage push — Wave 53 (May 26, 2026)

- **Version unified to 0.5.0**: All 21 workspace crates now inherit version from
  `[workspace.package]`. Eliminates the three-way mismatch (`4.7.0-dev` internal /
  `0.1.0` workspace / `2.1.0` binary). `nestgate --version` now prints `nestgate 0.5.0`.
- **All `4.7.0-dev` references purged** from active documentation (README, STATUS,
  QUICK_START, QUICK_REFERENCE, DOCUMENTATION_INDEX, CONTEXT, DEPLOYMENT_GUIDE,
  OPERATIONS_RUNBOOK, ARCHITECTURE_OVERVIEW). Historical CHANGELOG entries preserved.
- **plasmidBin alignment**: manifest updated from `0.1.0` to `0.5.0`.
- **Coverage push**: 83.02% → 83.24% line coverage. 35 new tests across 9 files:
  auth token manager, auth config env priority, sovereignty config, capability resolver
  URL parsing, semantic router capabilities/crypto/lifecycle, workspace ID validation,
  retry executor. 12,434 total tests, 0 failures. 90% target is multi-session.

### Session 76: aarch64-musl segfault fix — validated (May 25, 2026)

- **Root cause**: `.cargo/config.toml` specified `linker = "aarch64-linux-gnu-gcc"` (GNU
  glibc cross-compiler) for the `aarch64-unknown-linux-musl` target. Without
  `link-self-contained=yes`, the GNU linker provided glibc CRT startup objects instead of
  musl's, causing a segfault on aarch64 musl systems (`nucleus-aarch64-mixed-tcp` cell blocker).
- **Fix**: Replaced with `linker = "ld.lld"` + `linker-flavor=ld` + `link-self-contained=yes`.
  LLVM LLD is cross-architecture capable; `link-self-contained=yes` provides musl CRT objects
  from the Rust sysroot. x86_64-musl also updated to `link-self-contained=yes` (drops
  `musl-gcc` dependency).
