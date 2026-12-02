- **Validated**: aarch64-musl binary built, inspected (`ELF 64-bit LSB executable, ARM aarch64,
  statically linked, stripped, 6.8M, no dynamic section`), and run under QEMU (`--help` and
  `version` subcommands execute correctly — no segfault). x86_64-musl also built and validated.
  1,648 workspace tests pass on native host.
- **Build deps**: aarch64-musl needs only `lld` (apt) + Rust target; x86_64-musl needs nothing
  beyond Rust. Eliminates `musl-tools` and `gcc-aarch64-linux-gnu`.

### Session 75: Doc synchronization + final debris sweep (May 25, 2026)

- **Root docs bumped to Session 74**: All 10 root markdown files + sporeprint date-stamped
  to May 25, 2026 (Session 74). Wave 49 plasmidBin mandate reflected in README debt section.
- **wateringHole handoff**: Created `NESTGATE_V470_SESSION74_WAVE49_TIGHTENING_MAY25_2026.md`
  covering Sessions 73–74 (doc refresh + Wave 49 tightening).
- **Additional fossil banners**: `API_COLLABORATIVE_INTELLIGENCE.md` and `API_REFERENCE.md`
  received fossil record banners pointing to `capability_registry.toml`.
- **`.gitignore` cleanup**: Updated stale `genomeBin` comment → `plasmidBin`.
- **Zero stale metrics**: Verified no remaining `23 workspace`, `8,915 tests`, `669 RPC`,
  `genomeBin`, or `Session 61` references in active docs.

### Session 74: Wave 49 ecosystem tightening (May 25, 2026)

- **plasmidBin deployment pattern**: Root docs (README, QUICK_START, QUICK_REFERENCE,
  START_HERE) now show `plasmidBin` as the production deployment channel alongside
  local development `cargo build` instructions. Post-primordial mandate documented.
- **Fossil banners added**: 6 additional docs under `docs/guides/` and `docs/integration/`
  that were pre-Wave-49 CLI/deployment snapshots received fossil record banners:
  `CLI_COMMANDS_WORKING.md`, `QUICK_TEST_COMMANDS.md`, `LOCAL_INSTANCE_SETUP.md`,
  `LOCAL_TESTING_GUIDE.md`, `QUICK_START_BIOMEOS.md`, plus
  `specs/SELF_CONTAINED_STORAGE_IMPLEMENTATION_PLAN.md`.
- **DEPLOYMENT_GUIDE plasmidBin**: Added post-primordial deployment notice.
- **genomeBin → plasmidBin**: Updated stale terminology in `.cargo/config.toml`
  (comments + aliases) and `graphs/*.toml` deployment configs.
- **Dead fuzz targets removed**: Deleted 3 disabled fuzz harnesses with broken imports
  (`fuzz_config_parsing.rs`, `fuzz_unified_config_example.rs`, `fuzz_zfs_commands.rs`)
  and their commented-out `Cargo.toml` entries.
- **Wave 49 checklist**: No `showcase/`, no local `wateringHole/`, no `which nestgate`,
  `notify-plasmidbin.yml` active and correctly configured.

### Session 73: Root doc refresh, fossil banners, debris cleanup (May 24, 2026)

- **Root docs synchronized**: All 10 root markdown files updated to Session 72 /
  Wave 47 metrics (682 RPC tests, 12,399+ workspace, 22 packages, 68 UDS methods,
  16 capability domains). Removed stale `tools/unwrap-migrator` references.
- **Fossil banners added**: 5 docs under `docs/` that were superseded by `specs/`
  counterparts received fossil record banners with canonical links:
  `JSONRPC_API_DOCUMENTATION.md`, `INFANT_DISCOVERY_ARCHITECTURE.md`,
  `UNIVERSAL_ADAPTER_ARCHITECTURE.md`, `ZERO_COST_ARCHITECTURE_GUIDE.md`,
  `UNIVERSAL_STORAGE_DESIGN.md`.
- **sporeprint updated**: Fixed model/zfs method tables, added Wave 47 line,
  corrected crate count from 23 to 22.
- **`.gitignore` cleaned**: Removed stale `/unwrap-migrator/target/` entry.
- **wateringHole handoff**: Created `NESTGATE_V470_SESSION72_DEEP_EVOLUTION_MAY24_2026.md`
  covering Sessions 65–72 (Waves 24–47).

### Session 72: Deep debt sweep — file split, stub honesty, doc hygiene (May 24, 2026)

- **Smart file split**: Extracted `storage_handlers.rs` (369 lines) from
  `unix_adapter_handlers.rs` (was 790 → now 440 lines). Storage handlers are a
  natural cohesive unit; shared helpers remain in the parent module with
  `pub(super)` visibility. No file in the codebase exceeds 800 lines.
- **Fake-success stub removed**: `primal_sovereignty::execute_capability_request`
  no longer returns a misleading `{ status: "success", data: null }`. Now returns
  `NestGateError::not_implemented(...)` to honestly signal that runtime IPC dispatch
  is required. `is_capability_healthy` now checks actual health status instead of
  always returning `true`. `HealthStatus` gained `PartialEq + Eq` derives.
- **Stale doc comments**: Updated `hardware_tuning/mod.rs` module docs to reflect
  that production builds use `/proc`-backed handlers, not "not implemented" placeholders.
- **Audit results**: Zero files >800L, zero unsafe, zero TODO/FIXME/HACK, zero
  bare `#[allow]`, all `#[expect]` have reason strings. 682 RPC tests pass.

### Session 71: Wave 47 deployment behavioral convergence (May 24, 2026)

- **`--socket PATH` CLI flag**: Added to `server`/`daemon` subcommand. Overrides
  `NESTGATE_SOCKET` env var. Aligns with `DEPLOYMENT_BEHAVIOR_STANDARD.md` — every
  UDS primal now accepts `--socket` uniformly for `start_primal.sh` / NUCLEUS launcher.
- **`health.liveness` normalized**: All 5 transport surfaces now return the standard
  `{"status":"alive","primal":"nestgate"}` response. Previously, 4 secondary surfaces
  returned `{"alive":true}` or variants, which broke `jq -r .status` health sweeps.
  Fixed: isomorphic IPC adapter, semantic router, jsonrpsee server, HTTP JSON-RPC handler.
- **Tests updated**: 7 test assertions updated to match the new wire-standard shape.
  682 RPC tests + 2,611 API tests pass, zero clippy warnings.

### Session 70: Wave 43 `primal.announce` — Neural API self-registration (May 23, 2026)

- **`primal.announce` wired**: New `primal_announce` module sends a JSON-RPC
  `primal.announce` call to biomeOS on startup (post-bind, background-spawned).
  Payload follows the Wave 42 wire schema with `socket`, `pid`, `capabilities`,
  `methods`, `signal_tiers`, `cost_hints`, and `latency_estimates`.
- **biomeOS socket discovery**: Tiered lookup via `BIOMEOS_IPC_SOCKET` →
  `BIOMEOS_SOCKET_DIR` → `$XDG_RUNTIME_DIR/<ecosystem>/biomeos.sock` →
  `/tmp/biomeos.sock`. Also checks `neural-api.sock` under XDG.
- **Best-effort semantics**: If biomeOS is unreachable, NestGate logs a debug
  message and starts normally — announce never blocks the accept loop.
- **6 new tests**: Payload field validation, capability filtering, signal tier
  assertion, cost hints, discovery-returns-none. 682 RPC tests pass, zero
  clippy warnings.

### Session 69: Wave 38 production hardening — SP-4 content.put compat (May 22, 2026)

- **`content.put` SP-4 compatibility**: Accepts `content_base64` as an alias for
  `data`, matching the `publish_sporeprint.sh` script's parameter name. Provenance
  fields (`source`, `pipeline`, `stored_by`) now extracted from a nested `metadata`
  object when top-level fields are absent. Top-level takes precedence over nested.
- **VPS deployment audit**: ZFS storage detector confirmed safe on non-ZFS systems
  (DigitalOcean ext4 block volumes). No panics — graceful degradation to filesystem
  mode. ZFS HTTP APIs return 503 `zfs_unavailable`. Content-addressed storage
  (`content.*`) is fully ZFS-independent.
- **3 new tests**: `content_base64` alias, nested metadata extraction, top-level
  provenance override. 676 RPC tests pass, zero clippy warnings.

### Session 68: `#[expect]` reason hygiene + env var precedence alignment (May 20, 2026)

- **`#[expect(reason)]` sweep**: Added `reason = "..."` to all ~55 bare `#[expect]`
  attributes across 42 files (production + test). Converts trailing `//` comments
  to proper `reason =` syntax per ecosystem standard. Zero bare `#[expect]` remaining.
- **Family ID env var precedence**: Unified `NESTGATE_FAMILY_ID` → `FAMILY_ID` →
  default precedence across all transport paths. Previously `handlers.rs` read
  `BIOMEOS_FAMILY_ID` first and `isomorphic_ipc/server` used a 3-tier chain
  with non-standard order. Now consistent with `socket_config.rs` canonical resolver.
- **Zero clippy warnings**, 673 RPC tests pass.

### Session 67: sporePrint pappusCast contribution (May 20, 2026)

- **`sporeprint/validation-summary.md`**: Added sporePrint contribution for
  Wave 28 pappusCast. Summarizes NestGate's current status: 12,393 tests, 23
  crates, 16 capability domains, 4 transport surfaces, shadow run readiness,
  consuming springs, and key capabilities.

### Session 66: S3 shadow run readiness — content.resolve path normalization (May 19, 2026)

- **Path normalization in `content.resolve`**: When an exact manifest path is not
  found, the handler now tries `{path}index.html` (trailing-slash) or
  `{path}/index.html` (bare path). This enables static-site manifests without
  explicitly listing every URL variant (e.g. `/` resolves to `/index.html`).
  Response includes `resolved_path` when a fallback was used.
- **Timing metadata**: `content.resolve` returns `resolved_in_ms` and
  `content.get` returns `retrieved_in_ms` — latency fields needed for
  Wave 24 S3 shadow run TTFB measurement against GitHub Pages baseline.
- **4 new tests**: path normalization (trailing slash, bare path, exact match)
  and timing metadata assertions. 673 RPC tests pass.

### Session 65: stale socket cleanup + graceful shutdown (May 18, 2026)

- **Graceful shutdown**: `IsomorphicIpcServer` accept loop now uses `tokio::select!`
  with `tokio::signal::ctrl_c()`. SIGINT/SIGTERM triggers orderly socket file removal
  instead of relying on OS process teardown.
- **`SocketCleanupGuard`**: RAII guard removes the Unix socket file on drop, preventing
  stale sockets from accumulating after crashes or normal shutdown. Addresses wetSpring
  production issue (50+ stale sockets on southGate causing 21 failed connections per
  Barrick clone run).
- **PID file**: Writes `{socket}.pid` alongside the Unix socket on startup; removed by
  the cleanup guard. Enables instant `kill(pid, 0)` liveness checks without connect
  overhead.
- **Verification**: Zero clippy warnings, 669 RPC tests pass.

### Session 64: Wave 22 stadial gate readiness (May 17, 2026)

- **`capabilities.list` Wire Standard alignment**: All four transport paths (SemanticRouter,
  UDS dispatch, JSON-RPC, isomorphic IPC) now return the standard `{capabilities, count, primal}`
  envelope per `CAPABILITY_WIRE_STANDARD.md` (was `methods`, no `count`).
- **`identity.get` + `auth.*` → SemanticRouter**: Added `identity.get`, `auth.check`,
  `auth.mode`, `auth.peer_info` to the SemanticRouter dispatch — closes transport parity gap
  (these were only on UDS/HTTP/JSON-RPC paths before).
- **`btsp.capabilities` method**: New introspection endpoint returns protocol version
  (`btsp-v1`), cipher (`chacha20-poly1305`), KDF, handshake, and whether BTSP is required.
  Wired across all four transport paths and registered in `capability_registry.toml`.
- **Version scheme documented**: README now explicitly documents the dual versioning scheme
  (unified to `0.5.0` in Session 77; was `4.7.0-dev` internal / `0.1.0` workspace / `2.1.0` binary).
- **Vendored crate rationale**: README documents why `rustls-rustcrypto` and `rustls-webpki`
  are vendored (pure-Rust crypto, `ring` elimination, RUSTSEC mitigation).
- **Method count**: 57 methods on SemanticRouter, 66 on UDS, 63 registered in
  `capability_registry.toml` across 16 capability domains.
- **Verification**: Zero clippy warnings, cargo fmt clean, 669 RPC tests + 11 registry
  cross-checks pass.

### Session 62: content provenance metadata (May 13, 2026)

- **content.put provenance fields**: Accepts optional `source`, `pipeline`, `stored_by`
  parameters, persisted in the `.meta.json` sidecar alongside `stored_at` and `content_type`.
- **content.get provenance return**: Returns all sidecar metadata (`stored_at`, `source`,
  `pipeline`, `stored_by`, `content_type`) when present — makes `content.get` the canonical
  artifact provenance query. No separate `nestgate.artifact_query` method needed.
- **content.exists provenance return**: Also returns sidecar metadata summary when the
  `.meta.json` sidecar exists, enabling cheap provenance checks without content retrieval.
- **DRY refactor**: Extracted `merge_sidecar_fields` helper and `SIDECAR_PROVENANCE_KEYS`
  constant to avoid repeating field-merge logic across handlers.
- **Verification**: Zero clippy warnings, cargo fmt clean, all tests pass.

### Session 61: deep debt sweep — dependency hygiene + clippy + hardcode cleanup (May 11, 2026)

- **nestgate-api dep cleanup**: Removed 3 unused dependencies (`toml`, `async-stream`,
  `sha2`); moved `fastrand` from `[dependencies]` to `[dev-dependencies]` (test-only usage).
- **clippy: missing docs fixed**: Added documentation for all 16 undocumented trait methods
  in `nestgate-api/handlers/zfs/native_async/traits.rs` (`NativeAsyncUniversalZfsService`).
- **Hardcode elimination**: Replaced duplicated `"biomeos"` socket-dir fallback in
  `btsp_client.rs` with delegation to the canonical
  `nestgate_config::constants::system::ecosystem_path_segment()` — single source of truth.
- **Verification**: Zero clippy warnings (workspace), cargo fmt clean, all tests pass.

### Session 60: content.* transport parity + lifecycle.status (May 11, 2026)

- **CRITICAL transport parity**: `content.*` methods (put, get, exists, list,
  publish, resolve, promote, collections) now routed through **all** transport
  paths — SemanticRouter, isomorphic IPC (UnixSocketRpcHandler), nestgate-api
  HTTP (NestGateRpcHandler + NestGateJsonRpcHandler). Previously only reachable
  via the primary `dispatch.rs` UDS path. Unblocks petalTongue
  `backend=nestgate`, projectNUCLEUS Pillars 1-3, sovereign content pipeline.
- **Public content_ops facade**: New `nestgate-rpc::rpc::content_ops` module
  exposes stateless `put/get/exists/list/publish/resolve/promote/collections`
  functions usable by any downstream crate (re-exported via `nestgate-core::rpc`).
- **lifecycle.status handler**: Implemented on all transport paths (dispatch.rs,
  SemanticRouter, isomorphic IPC, HTTP API). Classified public in MethodGate,
  added to `is_btsp_exempt_method`, advertised in `UNIX_SOCKET_SUPPORTED_METHODS`.
- **Capabilities updated**: All 4 `capabilities.list` surfaces (UDS dispatch,
  SemanticRouter, isomorphic IPC, HTTP) now advertise `content.*` and
  `lifecycle.status` methods. UDS dispatch: 67 methods (up from 66).
- **Verification**: Zero clippy warnings (nestgate-rpc), cargo fmt clean, all
  workspace tests pass, zero regressions.

### Session 59: JH-0 MethodGate pre-dispatch authorization (May 8, 2026)

- **MethodGate adoption**: New `method_gate.rs` module implementing the ecosystem
  pre-dispatch capability gate (JH-0, `wateringHole/METHOD_GATE_STANDARD.md`).
  Classifies methods into Public (health, identity, capabilities, discovery, auth
  introspection) and Protected (storage, content, session, bonding, templates,
  audit, NAT, beacon, ZFS, model). Starts in permissive mode (backward-compatible).
- **Auth introspection**: `auth.check`, `auth.mode`, `auth.peer_info` methods
  registered and routed. `auth.mode` reports enforcement mode; `auth.check`
  reports authentication status; `auth.peer_info` reports connection origin.
- **Enforcement modes**: `NESTGATE_AUTH_MODE=enforced` rejects unauthenticated
  calls to protected methods with `-32001 PERMISSION_DENIED`. Default: permissive
  (log violations, allow all).
- **Wiring**: Gate check runs at the top of `dispatch::handle_request()` after
  JSON-RPC 2.0 validation and before the method dispatch table. Composes with
  the existing BTSP transport-level gate — BTSP-rejected calls never reach
  MethodGate.
- **Capabilities**: `auth` capability group added to `capability_registry.toml`,
  `UNIX_SOCKET_SUPPORTED_METHODS` (66 methods, up from 63), and L3
  `provided_capabilities` envelope.
- **Verification**: 8,915 lib tests passing (36 new), zero failures, zero clippy
  warnings.

### Session 58: Deep debt sweep — module refactoring and constants consolidation (May 7, 2026)

- **Test extraction**: Inline `#[cfg(test)]` modules moved from `storage_handlers.rs`
  (836→345L) and `content_handlers.rs` (806→510L) into dedicated files under
  `tests/`. Shared `mock_state`, `encrypted_state`, and `cleanup_family` helpers
  consolidated into `tests/common.rs`.
- **Connection extraction**: `unix_socket_server/mod.rs` (720→395L) split; connection
  lifecycle (`handle_connection`, `post_handshake_phase3_or_plaintext`,
  `json_rpc_loop`, idle-timer, BTSP dispatch) extracted to `connection.rs` (335L).
- **Constants consolidation**: `network_hardcoded::ports` re-exports from
  `runtime_fallback_ports` as single source of truth, eliminating duplicate
  port constant definitions.
- **Verification**: Zero files over 800 lines. Zero clippy warnings. Zero
  `#[allow]` in production. Zero TODO/FIXME/HACK. Zero unsafe code. Zero mocks
  in production. All workspace tests pass.

### Session 57: Content-addressed storage — NG-1 through NG-4 (May 7, 2026)

- **NG-1 (High): Content-addressed storage**: New `content.put`, `content.get`,
  `content.exists`, `content.list` methods. Stores content using BLAKE3 hash as
  key, with automatic deduplication. 2-char prefix directories prevent flat-dir
  blowup. Filesystem layout: `_content/{hex[..2]}/{hex}` with `.meta.json` sidecar.
  Encrypt-at-rest support via existing `StorageEncryption`.
- **NG-2 (Medium): Versioned content manifests**: New `content.publish`,
  `content.resolve`, `content.promote`, `content.collections` methods. Manifests
  map URL paths to content hashes for atomic deployments. `content.promote`
  creates thin alias manifests for zero-downtime rollout. Referential integrity
  validated on publish (all hashes must exist in `_content/`). `content.resolve`
  supports `inline: true` for direct content retrieval.
- **NG-3 (Medium): Blob namespace visibility**: New `storage.list_blobs` and
  `storage.blob_exists` methods. Blob store entries are now enumerable and
  checkable independently from KV store. Parameter naming differences documented
  in `capability_registry.toml` (`blob` vs `data`, `cache_key` vs `key`).
- **NG-4 (Low): Streaming wire protocol documentation**: Expanded streaming
  protocol docs in `capability_registry.toml` with full param shapes for all 4
  streaming methods, constraints (4 MiB chunks, 1-hour TTL, UUID v4 stream IDs),
  and usage sequence diagrams.
- **New files**: `content_handlers.rs` (content-addressed storage + manifests),
  path helpers `content_key_path()` and `manifest_path()` in `storage_paths.rs`.
- **Method count**: 63 UDS methods (was 51). New capability groups: `content` (8),
  `storage` (+2: `list_blobs`, `blob_exists`).
- **Tests**: 19 new tests — 12 content handler tests (7 NG-1 + 5 NG-2), 2 blob
  handler tests, 5 dispatch/capability registration tests.
- **Verification**: clippy PASS (pedantic+nursery, zero warnings), fmt PASS,
  1648 lib tests / 0 failures. Pre-existing flaky `test_config_missing_required_env_vars`
  confirmed not related (passes in isolation).

### Session 56: Namespace on legacy dispatch, streaming retrieval audit triage (May 7, 2026)

- **Namespace parameter on legacy dispatch** (primalSpring P2 Item 2): All legacy
  Unix socket handlers now accept an optional `namespace` parameter:
  `storage.store`, `storage.retrieve`, `storage.exists`, `storage.delete`,
  `storage.list`, `storage.stats`, `storage.store_blob`, `storage.retrieve_blob`,
  `storage.retrieve_range`, `storage.object.size`.  When provided, data is scoped
  to `{family}/{namespace}/{key}`; when omitted, the flat legacy layout
  `{family}/{key}` is preserved.  Retrieve/exists paths fall back to the flat
  layout for migration compatibility.  Path traversal on namespace is validated
  (no `..`, `/`, `_`-prefix).
- **Streaming retrieval audit triage** (primalSpring P2 Item 1): Confirmed fully
  implemented — `retrieve_stream`, `retrieve_stream_chunk`, `retrieve_range`,
  `object.size` all wired on all dispatch paths.  `storage.retrieve` caps at
  64 MiB with error directing to streaming alternatives.
- **New helper**: `extract_namespace()` in `storage_handlers.rs` — validates and
  extracts the optional namespace parameter.
- **Path helpers upgraded**: `dataset_key_path()` and `blob_key_path()` now accept
  `Option<&str>` namespace parameter for layout selection.
- **Tests**: 4 new tests — `namespace_store_and_retrieve_round_trip`,
  `namespace_retrieve_falls_back_to_flat`, `namespace_list_scopes_to_namespace`,
  `namespace_rejects_path_traversal`.
- **Verification**: clippy PASS, 633 nestgate-rpc tests / 0 failures, workspace 0 failures.

### Session 56 (cont'd): Deep debt sweep (May 7, 2026)

- **Split `storage_handlers.rs`** (942L → 838L): Extracted shared path/namespace
  helpers (`dataset_key_path`, `blob_key_path`, `extract_namespace`,
  `ensure_parent_dirs`, `resolve_family_id`) into new `storage_paths.rs` (124L).
  Updated 4 dependent modules (`blob_handlers`, `external_handlers`,
  `session_handlers`, `bonding_handlers`).
- **Lint reason attrs**: Added `reason = "..."` to all crate-root `#![expect]`
  suppressions across `nestgate-core` (17 lints), `nestgate-zfs` (16),
  `nestgate-api` (10), `nestgate-performance` (11).
- **Commented-out code removed**: `nestgate-config/src/config/mod.rs` disabled
  assertion and narrating comment on `defaults_additional_tests`.
- **Placeholder stubs documented**: `ConsolidatedCanonicalAdapter::process_request`,
  `start_discovery`, `start_health_monitoring`, `ObjectStorageBackend::list_datasets`,
  `list_snapshots` — inline "pending" comments replaced with "deferred capability"
  doc annotations.
- **Hardcoded cleanup**: `PATH_STYLE_ENDPOINT_HINTS` constant extracted in object
  storage backend; deprecated discovery migration log messages cleaned in
  `registry.rs`.
- **Verification**: clippy PASS (0 warnings), 8,879 lib / 12,353 full workspace, 0 failures.

### Session 55: BTSP method-level auth gating — PG-56 security fix (May 6, 2026)

- **SECURITY: BTSP method-level gating (PG-56 MEDIUM)**: When BTSP is required
  and a client sends plain JSON-RPC (first-byte `{` bypass), only BTSP-exempt
  methods (health, identity, capabilities, discovery) are now dispatched.
  Previously *all* methods were accessible, allowing unauthenticated enumeration
  of storage keys via `storage.list`.  Non-exempt methods now receive JSON-RPC
  error `-32604 BTSP authentication required`.
- **Both server paths hardened**: Isomorphic IPC server (`server/mod.rs`) and
  legacy Unix socket server (`unix_socket_server/mod.rs`) both enforce the
  same method allow-list via `is_btsp_exempt_method()`.
- **New helper**: `rpc::is_btsp_exempt_method()` — shared constant allow-list
  of 10 discovery/health methods, applied after `normalize_method()`.
- **Tests**: 4 new tests — `btsp_exempt_methods_cover_health_identity_capabilities`,
  `btsp_gated_methods_are_not_exempt`, `handle_unix_connection_btsp_bypass_allows_exempt_methods`,
  `handle_unix_connection_btsp_bypass_rejects_gated_methods`.
- **Verification**: clippy PASS (0 warnings in nestgate-rpc, nestgate-bin),
  629 nestgate-rpc tests / 0 failures, workspace tests 0 failures.

### Session 54: Wire Standard L3 all surfaces, protocol audit, deep debt (May 5, 2026)

- **Wire Standard L3 on all `capabilities.list` surfaces**: All four implementations
  (UDS legacy, HTTP jsonrpsee, semantic router, isomorphic IPC adapter) now return
  `protocol` and `transport` fields. Previously only UDS legacy had them.
- **Transport expanded**: `["uds", "http"]` → `["uds", "tcp", "http"]` across all
  surfaces, `capability_registry.toml`, and cross-check tests to reflect
  `TcpFallbackServer` support.
- **`consumed_capabilities` aligned**: `"type": "discovery"` → `"type": "discovery_mesh"`
  in `capabilities_list()` to match `capability_registry.toml` naming.
- **`discover_capabilities` upgraded**: Now includes `protocol` and `transport` fields
  (was missing Wire Standard L3 fields).
- **`CAPABILITY_MAPPINGS.md` corrected**: Removed stale `"network"` consumed capability,
  replaced with actual `security`/`discovery_mesh`/`crypto` entries; transport order
  aligned to code.
- **Discovery tiers documented**: STATUS.md now explicitly lists supported tiers (3-5
  natively; 1-2 via orchestration layer).
- **Verification**: clippy PASS (0 warnings), 8,872 lib tests / 0 failures.

### Session 53: primalSpring audit triage, doc drift fix, deep debt sweep (May 4, 2026)

- **primalSpring Phase 58 audit triage**: 5 items reviewed — Phase 3 transport
  (Sessions 51-52), JWT NUCLEUS bypass (Session 52), and
  `storage.fetch_external` (already wired) confirmed resolved. aarch64 musl
  segfault addressed by existing `.cargo/config.toml` `relocation-model=static`.
- **Doc drift fixed**: STATUS method counts corrected (HTTP 22→23, semantic
  42→43). JSON-RPC server `info!` log now derives method count dynamically via
  `module.method_names().count()` instead of hardcoded `"22"`.
- **Workspace dep consistency**: `crossbeam` centralized from
  nestgate-performance local `"0.8"` pin to `[workspace.dependencies]`.
- **Attribute ordering**: `nestgate-env-process-shim` normalized to
  SPDX → forbid → warn → docs convention.
- **Debris removed**: Session 52 cleaned 9,837 lines (dead `code/tests/`,
  orphaned `tests/chaos/` and `tests/common/` files, stale refs).
- **Verification**: clippy PASS (0 warnings), 8,872 lib tests / 0 failures.

### Session 52: Phase 3 transport hardening, JWT NUCLEUS bypass, deep debt sweep (May 3, 2026)

- **Phase 3 transport hardened**: `run_encrypted_frame_loop` now returns `Err`
  on non-EOF read errors and decrypt failures instead of silently returning
  `Ok(())`. EOF detection broadened to cover all tokio variants (`early eof`,
  `unexpected end of file`). New test: corrupt frame propagation.
- **JWT NUCLEUS bypass**: `Cli::run()` auto-detects BTSP composition via
  `is_btsp_required()` — when `FAMILY_ID` is set and `BIOMEOS_INSECURE` is
  not `"1"`, JWT validation is skipped. NUCLEUS stacks no longer need
  `NESTGATE_JWT_SECRET` or explicit `NESTGATE_AUTH_MODE=delegated` to start.
- **`is_btsp_required` unified**: `btsp_client.rs` now delegates to the
  canonical `btsp_server_handshake` version — eliminates env-var divergence
  (`BIOMEOS_FAMILY_ID`/`NESTGATE_FAMILY_ID` fallbacks) and `"standalone"`
  sentinel handling mismatch.
- **Dead features removed**: nestgate-zfs `zfs`/`advanced`/`ai`/`performance`
  (declared but never cfg-gated in code).
- **BEARDOG refs evolved**: `SECURITY_SOCKET` added to `storage_encryption.rs`
  discovery chain; `bearDog` comment in nestgate-security Cargo.toml evolved
  to capability-agnostic language; transport README socket path updated.
- **Migration commentary cleaned**: nestgate-api `config.rs` — 120 lines of
  duplicated canonical type alias banners collapsed to concise per-alias docs.
- **Verification**: clippy PASS (0 warnings), 8,872 lib tests / 0 failures.

### Session 51: BTSP Phase 3 wiring, deep debt sweep, stale features (May 2, 2026)

- **BTSP Phase 3 wiring completed**: Three gaps from primalSpring audit closed:
  `pub mod btsp_phase3` added to module tree, `hkdf`/`zeroize` added to workspace
  deps, `post_handshake_phase3_or_plaintext` intercept wired into both UDS and
  isomorphic IPC accept paths. `resolve_family_seed()` promoted to `pub(crate)`.
- **Deep debt sweep**: Commented-out code removed (pool.rs 46L HTTP block,
  operations.rs S3 stub, production_capability_bridge.rs K8s/Consul futures).
  Hardcoded `"beardog"` auth mode alias replaced with agnostic `"external"`.
  Stale features removed: `btsp = []` (nestgate-rpc, never gated), `cli = []`
  (nestgate-installer, never gated). `pub mod protocol` narrowed to `pub(crate)`.
  nestgate-bin lint mega-list 6 → 4 (`cast_precision_loss` scoped to display
  expressions, `items_after_statements` fixed by hoisting import).
- **Verification**: clippy PASS (0 warnings), 8,869 lib tests / 0 failures / 60 ignored.

### Deep debt sweep, BTSP Phase 3, lint evolution (May 2, 2026)

- **BTSP Phase 3 (`btsp.negotiate`)**: Server-side encrypted channel negotiation
  implemented. ChaCha20-Poly1305 AEAD with HKDF-SHA256 key derivation,
  length-prefixed framing, `SessionKeys` with `ZeroizeOnDrop`. Wired into both
  UDS and isomorphic IPC listeners with automatic fallback to plaintext.
  28 new tests (20 unit + 8 integration-style).
- **Lint mega-list narrowing**: Crate-level `#![expect(...)]` blocks reduced
  across 5 crates via real code fixes (not just relocated suppressions):
  nestgate-core 22→16, nestgate-zfs 24→17, nestgate-api 14→12,
  nestgate-installer lib 12→2/main 12→4, nestgate-storage 5→1.
  Fixes include: `mul_add`, `f64::midpoint`, `let...else`, `#[must_use]`,
  `try_from` casts, collapsible-if merges, Default trait calls.
- **nestgate-zfs `forbid(unsafe_code)`**: Now unconditional (was `cfg_attr(not(test), ...)`).
- **Hardcoding evolution**: `BEARDOG_*` env vars deprioritized behind capability-agnostic
  `SECURITY_*` names (`SECURITY_PROVIDER_SOCKET`, `CRYPTO_PROVIDER_SOCKET`,
  `SECURITY_SOCKET`); legacy names retained as lowest-priority fallbacks.
- **Dead code cleanup**: Crate-level `dead_code` suppressions in nestgate-storage
  and nestgate-installer narrowed to per-item `#[expect(dead_code, reason = "...")]`.
  Unused `is_installed` function removed.
- **Doc fixes**: nestgate-core overview updated to list all 9 re-export families.
  nestgate-middleware placeholder doc replaced. 9 doc-link warnings fixed
  (unresolved/private/redundant links across 4 crates). Hardcoded deprecation
  URLs removed from discovery registry.
- **Test isolation**: Installer tests migrated from manual HOME/env mutation to
  `temp_env` + `XDG_DATA_HOME` scoping (etcetera caching fix). Discovery timeout
  tests wrapped in `temp_env` to prevent env leakage. ETXTBSY retry added to
  `verify_installation`. `create_pool`/`create_dataset` validation reordered.
- **Orphaned tests removed**: `tests/integration/` (36 files), `tests/performance/`
  (1 file), `tests/common/templates.rs` (unused macros), `tests/test.env` (unused).
- **Verification**: fmt PASS, clippy PASS (0 own-code warnings), doc PASS,
  8,841 lib tests / 0 failures / 60 ignored. 3 consecutive clean runs.

### Session 50: deep debt audit, streaming registry, dependency purge (April 30, 2026)

- **Streaming storage discovery gap resolved**: 4 streaming methods (`store_stream`,
  `store_stream_chunk`, `retrieve_stream`, `retrieve_stream_chunk`) added to
  `capability_registry.toml`. Springs can now discover chunked storage via
  `capabilities.list`. Streaming wire protocol documented in `QUICK_START_BIOMEOS.md`.
- **`storage.fetch_external` dispatch gap**: wired into `SemanticRouter` and isomorphic
  unix adapter (was only dispatched on unix_socket_server path). Advertise-but-404 bug
  eliminated.
- **14 unused dependencies purged**: `portpicker`, `test-log`, `rstest`, `proptest`,
  `quickcheck`, `wiremock`, `testcontainers`, `assert_matches`, `approx`, `fake`, `nix`,
  `winreg`, `windows-service`, `winapi` — all declared in Cargo.toml but never imported.
- **Hardcoding evolved to capability-based**: `BEARDOG_SOCKET` env renamed to
  `SECURITY_PROVIDER_SOCKET` (backward-compat fallback retained). Auth mode `"delegated"`
  is canonical (`"beardog"` alias kept). XDG socket directory configurable via
  `ECOSYSTEM_SOCKET_DIR`.
- **Hardware tuning stubs replaced**: 4 benchmark methods that returned fabricated scores
  now sample live `/proc` metrics via `snapshot_benchmark`.
- **Transport README rewritten**: emoji purged, full 17-method inventory including
  streaming protocol.
- **Verification**: fmt PASS, clippy PASS (0 own-code warnings), check PASS,
  8,841 lib tests / 0 failures / 60 ignored.

### Session 49: GAP-21, dispatch extraction, deep debt zero-unwrap (April 29, 2026)

- **GAP-21 resolved**: `family_id` parameter documented as optional when server has family
  context. Debug logging added to `resolve_family_id`. Error messages improved.
- **File refactoring**: `compliance/manager.rs` (793 to 240 lines, tests to
  `manager_tests.rs`). `unix_socket_server/mod.rs` (786 to 558 lines, dispatch to
  `dispatch.rs`).
- **Production `.unwrap()` count: zero** — refined audit confirmed all 1,132 hits are in
  `#[cfg(test)]` blocks, `_tests.rs` files, or doc comments.
- **Clone hotspots reviewed**: 19 files with 8+ `.clone()` calls; most necessary for
  ownership (locks, async, DTOs). 3 minor reducible in `hybrid_manager.rs`.
- **Verification**: 8,841 lib tests, 0 failures, 60 ignored.

### Session 48: JWT bypass, native encrypt-at-rest, emoji purge (April 28, 2026)

- **JWT bypass via `NESTGATE_AUTH_MODE`**: `beardog` (now also `delegated`) skips JWT
  secret validation, delegates auth to security capability provider.
- **Native encrypt-at-rest**: `StorageEncryption` module using ChaCha20-Poly1305 with JSON
  envelope format. Key resolution: `NESTGATE_ENCRYPTION_KEY` env > security provider.
- **Emoji purge**: 178 emoji removed from 73 production source files.
- **Verification**: 8,841 lib tests, 0 failures.

### Session 44b: BTSP wire fix + deep debt (April 24, 2026)

- **BTSP wire fix (primalSpring Phase 45c)**: `btsp_server_handshake/mod.rs` was sending
  `"family_seed_ref": "env:FAMILY_SEED"` to BearDog — BearDog silently failed because it
  expects the actual base64 seed. Fixed: `resolve_family_seed()` reads `FAMILY_SEED` from
  env; `btsp.session.create` now sends only `{ "family_seed": "<base64>" }`. Removed extra
  `client_ephemeral_pub` and `challenge` params (BearDog generates those server-side).
- **`btsp.session.verify` aligned to BearDog wire contract**: params now use `session_token`,
  `response`, `client_ephemeral_pub`, `preferred_cipher` (was sending wrong field names
  `session_id`, `client_response` plus extra `server_ephemeral_pub`/`challenge`).
- **`btsp.negotiate` eliminated**: BearDog returns `session_id` and `cipher` directly from
  `btsp.session.verify` — separate negotiate call was unnecessary. Reduces BTSP round trips
  from 3 to 2 IPC connections.
- **File size compliance**: `isomorphic_ipc/server.rs` (847L → 469L) — extracted 370L of
  tests into `server/server_tests.rs` directory-based module. Zero files >800L remain.
- **Mock isolation**: `ZfsBackendType::Mock` removed from production enum (dead code, never
  referenced). Dev `DevelopmentLoadBalancer` mock terminology cleaned.
- **Capability-based discovery**: hardcoded `"beardog.sock"` removed from XDG discovery;
  now probes `SECURITY_SOCKET_CANDIDATES = ["security.sock", "crypto.sock"]` — capability
  names only, zero primal-specific names in runtime paths.
- **Stale alias noise pruned**: 47 lines of duplicate canonical type alias comments → 6 lines.
- **New test**: `handshake_fails_without_family_seed` (FAMILY_SEED env required gate).
- **Vendor debris**: `Cargo.toml.orig` files removed from vendor/{rustls-rustcrypto,rustls-webpki}.
- **Verification**: fmt PASS, clippy PASS (pedantic+nursery, 0 own-code warnings),
  check PASS, 8,816 lib tests / 0 failures.
- **Ref**: `infra/wateringHole/handoffs/BTSP_WIRE_CONVERGENCE_APR24_2026.md`

### Session 44a: BTSP JSON-line framing + security socket discovery (April 2026)

- **Security socket discovery evolved**: `resolve_security_socket_path()` expanded from
  2-var lookup + hardcoded default to 6-tier resolution: `SECURITY_PROVIDER_SOCKET` →
  `CRYPTO_PROVIDER_SOCKET` → `SECURITY_SOCKET` → `SECURITY_ENDPOINT` (local path) →
  `$XDG_RUNTIME_DIR/biomeos/{security,crypto}.sock` → default. Empty vars skipped.
  Enables security provider discovery in live NUCLEUS without manual config.
- **JSON-line framing**: `perform_handshake()` auto-detects framing from first byte:
  `{` = JSON-line (newline-delimited), else = length-prefixed (4-byte BE). New
  `read_json_line()`/`write_json_line()` helpers. Server responds in same framing mode.
- **BearDog field alignment**: `ChallengeResponse` accepts `session_token` field;
  `btsp.negotiate` forwards it. Challenge extracted from BearDog `btsp.session.create`
  response when provider returns one.
- **Server wiring**: `isomorphic_ipc/server.rs` now peeks for `"jsonrpc"`/`"method"` to
  disambiguate plain JSON-RPC from JSON-line BTSP ClientHello (was just checking `{`).
- **9 new tests (8,807 → 8,816)**: XDG discovery, env precedence, JSON-line framing
  happy path, session_token, EOF handling.
- **Verification**: fmt PASS, clippy PASS (pedantic+nursery, 0 own-code warnings),
  check PASS, 8,816 lib tests / 0 failures.

### Session 43z: Deep debt — dep cleanup, stub evolution, coverage push (April 19, 2026)

- **Dependency cleanup**: Removed `config` (crates.io) from nestgate-api, nestgate-core,
  nestgate-canonical — zero actual usage (all `config::` references were local modules).
  Removed orphaned `urlencoding` workspace dep. 2 fewer crate graph nodes.
- **Production stub evolution**: Removed `discovery_manager: ()` placeholder from
  `ProductionServiceDiscovery` (was dead_code unit field). Cleaned stale deprecation
  timeline and migration docs from `production_discovery.rs` — module now documents
  its actual role (env+config fallback resolution).
- **Coverage push (+112 tests, 8,695 → 8,807)**: 37 new tests in nestgate-discovery
  (production_discovery env/config/fallback paths, capability bridge, migration cache),
  27 new tests in nestgate-rpc (isomorphic IPC idle, capability/monitoring/storage
  JSON-RPC methods, semantic router whitespace/offline, protocol normalization),
  52 new tests in nestgate-config (canonical config defaults, network/storage config,
  socket paths, runtime fallback port uniqueness, system constants).
- **Verification**: fmt PASS, clippy PASS (pedantic+nursery, 0 warnings), check PASS,
  8,807 lib tests / 0 failures, zero files >800L.

### Session 43y: Cross-arch binary fix, doc/debris cleanup (April 19, 2026)

- **Cross-arch binary fix**: Added `default-members = [".", "code/crates/nestgate-bin"]`
  to workspace. `cargo build --manifest-path Cargo.toml --target <cross>` now produces
  the `nestgate` binary instead of only `libnestgate.rlib`. Resolves genomeBin cross-arch
  gap reported by primalSpring v0.9.17 handoff.
- **Doc/debris cleanup** (Session 43x): Reconciled metrics across README/STATUS/CHANGELOG/
  CONTEXT/CAPABILITY_MAPPINGS (8,695 tests, 84.12% coverage, 0 deprecated). Cleaned stale
  mDNS/reqwest references in primal_discovery docs, outdated "381+ async_trait" metric in
  native_async.rs, commented-out network-integration feature code from ZFS engine,
  stale stub-test comment in handlers/mod.rs.

### Session 43w: Deprecated cleanup — 114→0 markers, rand API migration (April 16, 2026)

- **Deprecated markers 114→0**: Comprehensive deprecated attribute cleanup. Most were
  premature deprecations on actively-used items where the noted replacement
  (`CanonicalNetworkConfig`) didn't semantically fit domain-specific config types.
  - **runtime_fallback_ports (21)**: Un-deprecated all 21 port constants — they ARE the
    canonical fallback values used across the codebase. Module docs updated to reflect
    their status as supported compile-time fallbacks.
  - **REST handlers (21)**: Un-deprecated dataset_handlers (8), snapshot_handlers (5),
    system (3), websocket (3), monitoring/health (1), monitoring/metrics (1) — still
    wired to the active REST router.
  - **Config types (~40)**: Un-deprecated domain-specific config structs across
    config_registry/storage (7), config_registry/security (7), rest/rpc/config (6),
    consolidated_canonical/config (4), universal_zfs/config (3), lifecycle/types (3),
    config_types (2), zfs/config/security (2), zero_cost traits (3), cert/mod (1).
  - **Scattered singles (~30)**: Un-deprecated config/transport/discovery types across
    nestgate-zfs (10), nestgate-api (8), nestgate-core (5), nestgate-storage (2),
    nestgate-cache (2), nestgate-discovery (4), nestgate-fsmonitor (1), nestgate-rpc (1).
  - **#[expect(deprecated)] cleanup**: Removed all suppression attributes that existed
    solely for the now-un-deprecated items — across ~30 files.
- **rand API migration**: `rng.gen_range()` → `rng.random_range()`, `rng.r#gen::<f64>()`
  → `rng.random::<f64>()` in load_balancing modules (Rust 2024 keyword conflict).
- **Verification**: fmt PASS, clippy PASS (pedantic+nursery, 0 warnings), check PASS
  (0 own-code warnings), 8,695 lib tests/0 failures.

### Session 43v: Deep debt — coverage push, deprecated pruning, flaky test fix, file split (April 16, 2026)

- **Coverage 83.86% → 84.12%**: New tests added for objects.rs/datasets.rs (nestgate-core
  storage operations), health_monitoring.rs, connection_pool.rs, transport/handlers.rs dispatch,
  semantic_router/storage.rs, rpc_router.rs, json_rpc_handler.rs, runtime_discovery.rs,
  agnostic_config.rs edge cases, pool/operations.rs, automation/engine.rs,
  snapshot/scheduler.rs retention, cert/mod.rs, compliance/manager.rs.
- **Deprecated 116 → 114**: Removed `CanonicalRpcConfig` and `CircuitBreakerConfig` (RPC config
  local) — zero external callers. Remaining 114 are active compat shims wired to REST routes
  and config systems; will migrate callers before removal.
- **Flaky test fix**: `verify_installation_succeeds_when_binary_reports_version` — ETXTBSY
  race condition fixed by using `OpenOptions::mode(0o755)` with `sync_all()` for atomic
  script creation instead of separate write + chmod.
- **File split**: `semantic_router/storage.rs` 808 → 450 lines (tests extracted to
  `storage_tests.rs`).
- **Verification**: fmt PASS, clippy PASS (pedantic+nursery, 0 warnings), deny PASS,
  1,648 lib tests/0 failures, 0 files >800L, 84.12% line coverage.

### Session 43u: Stadial parity gate — ring lockfile elimination, dyn/async_trait audit (April 16, 2026)

- **ring lockfile elimination**: Vendored `rustls-webpki 0.103.12` with `ring` optional
  dependency stripped. Patched workspace `[patch.crates-io]` to use local copy. `ring`
  stanza completely removed from `Cargo.lock` (521→519 packages). `cargo deny check`
  passes clean. `cargo tree -i ring` confirms zero references.
- **dyn keyword audit (317 matches)**: Classified all usages — 154 test-only, 39
  comments/docs, ~65 `dyn Error` (standard), ~22 std trait objects, ~37 intentional
  DI/strategy/plugin patterns (`dyn EnvSource`, `dyn RpcHandler`, `dyn HealthCheck*`,
  `dyn CapabilityResolver`, `dyn DiscoveryMechanism`, `dyn *Detector`). Zero stadial
  debt from trait-object dispatch.
- **async_trait audit (73 matches)**: Zero `#[async_trait]` attributes in any `.rs` file.
  Zero `async-trait` in any `Cargo.toml`. All 73 text matches are comments, doc strings,
  migration template string literals, or detection helper test fixtures.
- **Verification**: check PASS, clippy PASS, deny PASS, 1,639 tests/0 failures.

### Session 43t: Deep debt — deprecated pruning, coverage, hardcoded ports, unwrap triage (April 16, 2026)

- **Deprecated pruning wave 2**: 17 more items removed (133→116). Removed entire
  `config_registry/network.rs` module (9 structs), `ApiPathsConfig` vertical (6 items),
  `NetworkServiceConfig` struct, `SecurityPrimalProvider` trait, deprecated `ZeroCost*`
  security providers, `HealthCheck` alias, and `ServicesConfig::capability_url_or_local`.
- **Hardcoded ports evolved**: Literal port numbers in 5 nestgate-config files replaced
  with `runtime_fallback_ports::*` named constants. `#[expect(deprecated)]` used for
  intermediate migration path.
- **Coverage 82.94% → 83.86%**: Tests added for 15+ files across 8 crates. New tests:
  cli/run.rs (family_id resolution), commands/zfs.rs (handler construction),
  production_placeholders (10 handler tests), migration (copy/move/replicate),
  tier_metrics (14 parsing tests), engine (4 automation tests), command_executor (9),
  unix_socket_server dispatch, nat_handlers roundtrips, hybrid auth mechanisms,
  http_minimal integration, self-knowledge discovery.
- **#[allow] in production**: Evolved last `#[allow(deprecated)]` to `#[expect(deprecated)]`.
  Zero `#[allow]` in non-test production code.
- **NoopStorage documented**: Null-object pattern documented on `NestGateRpcHandler` and
  `NoopStorage` struct (confirmed: not a mock, aligns with README claim).
- **Unwrap triage**: 2700+ `.unwrap()`/`.expect()` instances are overwhelmingly test-only.
  Production paths already use `?`/`map_err`. Evolved `partial_cmp.unwrap_or` to
  `total_cmp` in discovery scoring.
- **Verification**: fmt PASS, clippy PASS (pedantic+nursery), doc PASS, deny PASS,
  8,627 tests/0 failures, 0 files >800L, 83.86% line coverage.

### Session 43s: primalSpring audit response — deprecated pruning, coverage, file splits (April 16, 2026)

- **25 deprecated items pruned**: federation.rs (3), primal_discovery.rs (5), config_registry
  duplicates (2), dead storage handlers (3), dead storage models (3), dead MetricsConfig (1),
  orchestrator fallback (2), PrimalsConfig dead fields (2), InfantDiscoveryConfig (1),
  NativeAsync dead traits (3). 158 → 133 deprecated markers.
- **Coverage 82.06% → 82.94%**: Tests added for 20+ lowest-coverage production files across
  nestgate-zfs, nestgate-api, nestgate-config, nestgate-rpc, nestgate-discovery,
  nestgate-security, nestgate-storage, nestgate-installer.
- **File splits**: service.rs, btsp_server_handshake.rs, capability_based_config.rs split
  to stay under 800 LOC. Zero files > 800 lines.
- **Env test race fix**: network_environment.rs tests converted from unsafe env
  save/restore to temp_env::with_vars.
- **Vendored rustls-rustcrypto**: Confirmed upstream still at 0.0.2-alpha; vendor stays.
- **Verification**: fmt PASS, clippy PASS (pedantic+nursery), doc PASS, deny PASS,
  8,565 tests/0 failures, 82.94% line coverage.

### Session 43r: Deep debt — deprecated ports migration, traits split, doc reconciliation (April 16, 2026)

- **Deprecated ports.rs vertical migrated**: 21 items removed — entire `hardcoding/ports.rs`
  module deleted, callers migrated to `runtime_fallback_ports`. 179 → 158 deprecated markers.
- **STATUS doc drift reconciled**: UDS 51, HTTP 23, semantic 42 method counts now match
  code constants (`UNIX_SOCKET_SUPPORTED_METHODS`, `JSON_RPC_CAPABILITIES_METHODS`,
  `call_method` match arms). Wire Standard updated to 51 methods.
- **`data.*` delegation removed**: Catch-all stub removed from semantic router and unix
  socket server. Callers now get standard `-32601 Method not found`; data capability
  providers discovered via `capabilities.list`.
- **traits.rs smart split**: `native_async/traits.rs` (917L) → 5 focused domain modules:
  `communication.rs`, `mcp.rs`, `automation.rs`, `service.rs`, `security.rs`.
  Largest resulting file: 333 lines.
- **ai_first_example_tests.rs split**: 811L → tests (507L) + handler_tests (213L).
- **4 more dead deprecated items removed**: `AutoConfigRequest`, `AutoConfigInput`,
  `AutoConfigResult`, `orchestrator_url()`.
- **Coverage tests**: Added for 25+ lowest-coverage production files across Sessions 43q-43r.
- **Verification**: fmt PASS, clippy PASS (pedantic+nursery), doc PASS, deny PASS,
  8,534 tests/0 failures, 0 files > 800L, 82.06% line coverage.

### Session 43p: Deep debt execution — streaming storage, TCP, file refactoring, supply chain (April 15, 2026)

- **Streaming storage protocol**: 4 new JSON-RPC methods for chunked large-tensor
  transfer (`storage.store_stream`, `storage.store_stream_chunk`,
  `storage.retrieve_stream`, `storage.retrieve_stream_chunk`). 4 MiB max chunk,
  staging file with rename-on-complete, 1-hour TTL session cleanup. Wired into
  semantic router, legacy unix handler, and isomorphic IPC adapter. Resolves
  neuralSpring/wetSpring large payload gap from wateringHole upstream status.
- **TCP alongside UDS (UniBin compliance)**: `--port` CLI, `NESTGATE_API_PORT` env
  chain, and `NESTGATE_JSONRPC_TCP=1` all activate `TcpFallbackServer` in socket-only
  mode. Shares same JSON-RPC semantic router as UDS. Resolves compliance matrix
  `--port` DEBT.
- **Supply chain clean**: Vendored `rustls-rustcrypto` with `rustls-webpki` 0.103.12
  (eliminates stale 0.102.x RUSTSEC advisories). `rand` bumped to 0.9.x.
  `CDLA-Permissive-2.0` added to license allowlist for `webpki-roots`. `cargo deny
  check` now passes: advisories ok, bans ok, licenses ok, sources ok.
- **File refactoring** (0 files > 800 lines):
  - `unix_socket_server/tests.rs` (1000L) → 5 focused modules
  - `chaos_engineering_suite.rs` (806L) → 7 modules by chaos category
  - `pool_setup_comprehensive_tests.rs` (805L) → 5 modules by test domain
  - `installer.rs` (862L) → 8 modules (metadata, requirements, ops, doctor, etc.)
- **Deprecated API cleanup**: 3 dead items removed (unused traits
  `SecurityHealthProvider`/`SecurityMetricsProvider`, unused re-export
  `LockFreeRingBuffer`). 187 → 183 markers.
- **Primal self-knowledge**: `"nestgate"` string literals replaced with
  `DEFAULT_SERVICE_NAME` constant across 6 production files.
- **Coverage**: Tests added for 15 lowest-coverage production files. BTSP nested
  runtime bug fixed. 81.68% line coverage (up from 81.13%).
- **Clippy pedantic+nursery**: All `significant_drop_tightening`, `unused_self`,
  and `redundant_closure` warnings resolved. Zero warnings.
- **Verification**: fmt PASS, clippy PASS (pedantic+nursery), doc PASS, deny PASS,
  8,472 tests passing, 0 failures, 0 files > 800L.

### Session 43n: Semantic router streaming parity + idle timeout (April 14, 2026)

- **Semantic router streaming methods**: 5 storage streaming methods (`store_blob`,
  `retrieve_blob`, `retrieve_range`, `object.size`, `namespaces.list`) were registered
  in the UDS and isomorphic adapters but **missing from the semantic router dispatch**.
  primalSpring benchScale validation (exp082/exp095) confirmed "Method not found" for
  these methods when called via the tarpc/semantic path. All 5 are now wired with
  filesystem-backed handlers matching the UDS implementation:
  - `storage.store_blob` → base64-decoded blob write to `_blobs/` directory
  - `storage.retrieve_blob` → full blob read, base64-encoded response
  - `storage.retrieve_range` → byte-range read (offset+length, 4 MiB max chunk)
  - `storage.object.size` → file metadata (total byte count)
  - `storage.namespaces.list` → enumerate non-internal subdirectories
  - Semantic router `capabilities.list` updated to advertise all 5 methods
- **Event-driven connection lifecycle (LD-04)**: All 3 keep-alive loops (isomorphic
  UDS, legacy `JsonRpcUnixServer`, TCP fallback) evolved from brute-force
  `tokio::time::timeout()` wrapping to proper `tokio::select!`-based event loops:
  - Resettable idle timer via `pin!(sleep)` + `.reset()` — models "time since last
    activity" as explicit connection state, resets on every request
  - Graceful close: clients receive a `connection.closing` JSON-RPC notification
    with `reason`, `idle_timeout_secs`, and `requests_served` before teardown
  - Extensible: adding shutdown channels or rate-limit events is a single `select!`
    arm addition
  - 300s idle limit; half-open connections reaped automatically
  - Resolves primalSpring exp082 finding (indefinite connection retention)
- **Tests**: +175 new tests including `idle_event_sends_close_notification` (validates
  notification delivery) and `activity_resets_idle_timer` (confirms timer reset on
  request activity). 11,995+ passing, 0 failures.
- **Verification**: Clippy clean. Format clean. Crosscheck 11/11 PASS.

### Session 43m: Comprehensive deep debt audit — all dimensions verified clean (April 14, 2026)

- **Full-spectrum deep debt audit**: Parallel audits across all dimensions confirm
  production-grade clean state. Every metric at ZERO or acceptable:
  - Files >800 LOC in production: ZERO (max 749; 2 test files at 805/860)
  - `unsafe` in production: ZERO (`#![forbid(unsafe_code)]` on all roots)
  - `#[async_trait]`: ZERO compiled usages, not in any Cargo.toml
  - `Box<dyn Error>` in production: ZERO (197 matches all tests/examples)
  - `println!` in production: ZERO (all inside `#[test]` functions)
  - TODO/FIXME/HACK: ZERO
  - Hardcoded primal names in production: ZERO (2 matches in test files only)
  - Mocks in production: ZERO (all `#[cfg(test)]` or `dev-stubs` gated)
  - `cargo deny check bans`: PASS; `ring` not compiled
  - `#[allow(` in production: 1 match with documented reason
- **README coverage corrected**: `~81.7%` → `80.08%` (stale from Session 43j)
- **Verification**: 11,819 tests, 0 failures. Clippy clean. Format clean. Deny PASS.

### Session 43l: Streaming storage parity — all 3 methods wired in both server paths (April 13, 2026)

- **`storage.namespaces.list` wired in legacy server**: The only parity gap between the
  isomorphic IPC adapter (production) and the legacy `JsonRpcUnixServer` was
  `storage.namespaces.list`. Now wired in both paths with handler + 3 tests.
- **primalSpring audit triage**: Audit claimed 3 streaming methods "not yet wired" — this is
  stale. `storage.retrieve_range` and `storage.object.size` were already wired in both servers
  (Session 43h). `storage.namespaces.list` was wired in isomorphic (production path) but
  missing from legacy server (parity gap, now closed).
- **Verification**: 11,819 tests passing (+3), 0 failures. Clippy clean. Crosscheck 11/11.

### Session 43k: Deep debt audit — zero production dyn Error, zero async-trait (April 13, 2026)

- **Last `Box<dyn Error>` in production eliminated**: `ConfigError::ParseError` evolved from
  `Box<dyn std::error::Error + Send + Sync>` to `String` detail. Zero type-erased errors
  remain in production library code.
- **Comprehensive deep debt audit**: All dimensions verified clean:
  - Files >800 LOC: none (max 749)
  - `#[async_trait]`: zero compiled usages, `async-trait` not in any Cargo.toml
  - Mocks in production: zero (all `#[cfg(test)]` or `dev-stubs` feature-gated)
  - `println!` in library code: zero (all in `#[cfg(test)]` blocks)
  - External deps: `cargo deny check bans` PASS; zero C-FFI in production
  - Primal name hardcoding: only `biomeos` (ecosystem infra naming, not peer coupling)
  - TODO/FIXME/HACK in production: zero
- **Verification**: 11,816 tests passing, 0 failures. Clippy clean. Format clean.

### Session 43j: Doc drift fix, data.* cleanup, dead deprecated deletion (April 13, 2026)

- **Doc drift resolved**: `UNIX_SOCKET_SUPPORTED_METHODS` synced with Session 43h additions
  (`storage.namespaces.list` added — const now 47 methods). `provided_capabilities` storage
  group updated with `retrieve_range`, `object.size`, `namespaces.list`. `bonding` capability
  group added to both `provided_capabilities` and `capability_registry.toml` (was missing).
- **`data.*` capability inconsistency fixed**: Removed fake `data.*` methods from
  `capability_registry.toml` and `provided_capabilities` — NestGate delegates data operations
  to data capability providers (wildcard catch-all), not implements them.
- **Dead deprecated code deleted**: 6 dead functions removed (`api_endpoint_with_fallback`,
  `websocket_endpoint_with_fallback`, `auto_configure`, `get_orchestrator_url`,
  `discover_bind_address_compat`, `discover_port_compat`). Deprecated count: 193→187.
- **Coverage audit**: 80.08% line (measured with `cargo llvm-cov --workspace`). Core crates
  95%+ individually. 90% target requires targeted test additions (multi-session effort).
- **Verification**: 11,816 tests passing, 0 failures. Clippy clean. Crosscheck 11/11 PASS.

### Session 43h: Streaming storage & cross-spring namespace isolation (April 13, 2026)

- **Streaming large-object support on isomorphic IPC**: `storage.store_blob`, `storage.retrieve_blob`,
  `storage.retrieve_range` (4 MiB chunked base64), and `storage.object.size` wired into the modern
  isomorphic IPC adapter — resolves primalSpring upstream gap for large tensor retrieval.
- **Cross-spring namespace isolation**: All `storage.*` methods now accept an optional `namespace`
  parameter. Default namespace is `"shared"` (cross-spring accessible). Springs can use private
  namespaces for isolation. Directory layout: `{base}/datasets/{family_id}/{namespace}/{key}.json`.
- **`storage.namespaces.list`**: New method to enumerate available namespaces within a family.
- **`StorageState` evolved**: Family-scoped (`NESTGATE_FAMILY_ID` / `FAMILY_ID` / `BIOMEOS_FAMILY_ID`
  env resolution), namespace directory model, blob subdirectory, segment validation.
- **11 new tests**: blob store/retrieve roundtrip, chunked range reassembly, object.size,
  namespace isolation, shared namespace default, namespace listing, path traversal rejection,
  capabilities listing.
- Validation: `cargo fmt`, `cargo clippy`, `cargo doc`, `cargo test` — all PASS (11,816 tests, 0 failures).

### Session 43g: Deep debt evolution — error types & dead code (April 13, 2026)

- **`Box<dyn Error>` evolved**: 5 production function signatures (`websocket.rs`, `probes.rs`×3,
  `helpers.rs`, `prometheus.rs`) replaced with typed `NestGateError` / `Result<T>` — eliminates
  unstructured error boxing at API boundaries.
- **6 zero-caller deprecated port constants deleted**: `PROMETHEUS`, `METRICS_PROMETHEUS`,
  `HEALTH_DEFAULT`, `METRICS_ALT`, `STORAGE_DISCOVERY_DEFAULT` from `hardcoding/ports.rs`;
  `ORCHESTRATOR` from `runtime_fallback_ports.rs` (46 lines removed).
- **Dependency audit**: `inotify-sys`, `linux-raw-sys` confirmed transitive (via `rustix`/`notify`);
  `libfuzzer-sys` is fuzz-only direct dep. No C-FFI in production dependency graph.
- **`#[async_trait]` audit**: Zero live usage confirmed — already fully on native `async fn` in traits.
- Validation: `cargo fmt`, `cargo clippy`, `cargo doc`, `cargo test` — all PASS (11,805 tests, 0 failures).

### Session 43f: Deep debt cleanup & professionalization (April 13, 2026)

- **Emoji stripped from production logs**: ~620 emoji occurrences removed from 87 library files across
  all crates. Professional structured logging only; CLI (`nestgate-bin`) retains user-facing output.
- **Primal sovereignty hardened**: BearDog/Songbird/primalSpring references in production code replaced
  with capability-generic wording (security provider, discovery service, etc.). Test fixtures unchanged.
- **Module naming debt resolved**: 9 production-wired `*round*`/`*coverage_boost*` modules renamed to
  neutral descriptive names (`impl_coverage_tests`, `extended_coverage_tests`, etc.) across 6 crates.
- **3 large files smart-refactored**: `performance_engine/engine.rs` (750→5 files, all <240 LOC),
  `pool_setup/mod.rs` (707→4 files, all <230 LOC), `backends/gcs.rs` (725→461) + `azure.rs` (692→498)
  with shared `cloud_helpers.rs`. Max production file: 749 LOC.
- **Cross-check invariant tests**: 11 new tests validating `capability_registry.toml` ↔ Wire Standard
  L3 response (semantic naming, health triad, identity.get, no duplicates, transport, consumed caps).
- **`capability_registry.toml` accuracy**: Added missing `storage.retrieve_range`; removed Songbird
  reference from consumed capabilities.
- **Clippy residual fixed**: `if_same_then_else` in `adaptive_backend.rs` after emoji strip.
- Validation: `cargo fmt`, `cargo clippy`, `cargo test` — all PASS (11,805 tests, 0 failures).

### Session 43e: wetSpring parity — workspace lints, capability registry, method normalization (April 13, 2026)

- **wetSpring pattern validation**: Pulled and analyzed wetSpring V143 systems; identified and resolved
  6 ecosystem parity gaps.
- **Workspace lint evolution**: `expect_used` escalated `warn` → `deny`; `clippy.toml` added with
  `too-many-lines-threshold = 150`; `rust-version = "1.85"` (MSRV) set in `[workspace.package]`.
- **`consumed_capabilities` manifest**: Wire Standard L3 `capabilities.list` response now declares
  3 consumed capabilities (security, discovery, crypto) instead of empty array.
- **`capability_registry.toml` created**: Machine-readable primal self-knowledge — 12 capability
  groups, 46+ methods, 3 consumed capabilities. Matches wetSpring's registry pattern.
- **Method normalization**: `normalize_method()` (zero-alloc `Cow`) strips legacy `nestgate.` prefix
  for backward-compatible clients; wired into UDS + isomorphic IPC dispatch.
- **`clippy::too_many_lines` cleanup**: 5 unfulfilled `#[expect]` attributes removed after threshold
  increase; 4 justified suppressions retained (160+ line dispatch tables).
- Validation: `cargo fmt`, `cargo clippy`, `cargo doc`, `cargo test` — all PASS (11,794 tests, 0 failures).

### Session 43d: Deep debt evolution — casts, clones, refactors, tracing (April 12, 2026)

- **10 dangerous `as` casts evolved**: `response_builder.rs` pagination → `div_ceil` + `u32::try_from`,
  `dataset_handlers.rs`/`storage.rs` offset → `saturating_mul` + `usize::try_from`,
  `crud_helpers.rs`/`health.rs`/`production.rs`/`metrics.rs`/`system.rs`/`helpers.rs` `len() as u32`
  → `u32::try_from(...).unwrap_or(u32::MAX)`, `tier_evaluation.rs` `f64 → u32` → `clamp`.
- **2 smart file refactors**: `metadata_backend.rs` 781→264 (→ `file_backend.rs` 154, `tests.rs` 378),
  `primal_self_knowledge.rs` 728→173 (→ `types.rs` 134, `knowledge.rs` 439). All modules under 500 LOC.
- **12 clone() hotspots eliminated** in `pool_setup`: `DeviceType`/`SpeedClass`/`ConfigDeviceType`
  evolved to `Copy`; index-based sort replaces `Vec` clone; tier-mapping uses `copied()`.
- **Last 2 `#[serial]` tests eliminated**: `network_environment.rs` → `temp_env::with_vars`,
  `serial_test` dependency removed from `nestgate-config`.
- **`nestgate-installer` println! evolved**: Uninstall/update/doctor/config-updated → `tracing::info!`/
  `tracing::warn!`; interactive wizard stdout retained (documented).
- **`#[allow(deprecated)]` audit**: All `#[allow(deprecated)]` in production confirmed test-only;
  `orchestrator_integration/service.rs` uses `#[allow(deprecated, reason = "...")]` with migration path.
- **Production unwrap audit**: Confirmed 0 panicking `unwrap()`/`expect()` in library code; all 2084
  hits are in test modules.
- **dev-stubs feature audit**: Verified never in `default` features, properly `#[cfg]`-gated across
  all 23 workspace members.
- **36 unwired dead files deleted** (12,971 lines): Test files with no `mod` declaration in any
  parent module across 8 crates (nestgate-api 22, nestgate-config 4, nestgate-core 1,
  nestgate-discovery 1, nestgate-observe 2, nestgate-rpc 1, nestgate-storage 1, nestgate-zfs 4).
  Zero compile-time impact — confirmed never built.
- **2 empty directories removed**: `nestgate-zfs/data/`, `nestgate-zfs/config/`.
- Validation: `cargo fmt`, `cargo clippy`, `cargo doc`, `cargo test` — all PASS, zero warnings.
  Tests: 11,794 passing, 0 failures, 451 ignored.

### Session 43 (cont.): primalSpring compliance audit + deep debt evolution (April 12, 2026)

- **primalSpring audit response**: Doc drift corrected — STATUS.md now shows per-surface method
  counts (UDS 46, HTTP 19, tarpc 33) instead of inflated total. `data.*` documented as wildcard
  delegation, not counted as methods.
- **TCP/`--port` socket-only wiring**: `run_daemon` now resolves port from `NESTGATE_API_PORT`
  env in socket-only mode; activates `TcpFallbackServer` alongside UDS when env port differs
  from compile-time default. Compliance matrix "TCP not wired" resolved.
- **Domain symlink confirmed**: `storage[-{fid}].sock` → `nestgate[-{fid}].sock` already
  implemented in `socket_config.rs` with `StorageCapabilitySymlinkGuard` lifecycle. Matrix update
  proposed to primalSpring.
- **11 zero-caller deprecated items removed** (210→199): 6 from `runtime_fallback_ports.rs`,
  1 from `ports.rs`, 4 from `automation/integration.rs`.
- **4 largest files smart-refactored**: `jsonrpc_server/mod.rs` 794→185 (→ `storage_methods.rs`,
  `capability_methods.rs`, `monitoring_methods.rs`), `storage_handlers.rs` 771→446
  (→ `blob_handlers.rs`, `external_handlers.rs`), `crud.rs` 762→433 (→ `crud_properties.rs`,
  `crud_helpers.rs`, `crud_list.rs`), `tarpc_types/mod.rs` 738→463 (→ `storage.rs`,
  `metadata.rs`). All production files now under 750 LOC.
- **Dangerous `as` casts evolved**: `btsp_server_handshake.rs` → `usize::try_from`,
  `websocket.rs` → `u32::try_from(...).unwrap_or(u32::MAX)`, `storage/service.rs` → `u128`
  integer math, `observability/metrics.rs` → division-by-zero guard.
- **Clone hotspots optimized**: `JsonRpcServer::start` unnecessary state clone removed;
  `InMemoryBackend::announce` builds from `&SelfKnowledge` instead of cloning.
- **42 new tests**: `pool_ops` 59→99%, `trait_impl` 62→99%, `tier` 64→86%,
  `metadata_backend` edge/concurrency, `unix_socket_server` unknown method/malformed request,
  `registry` register/deregister/concurrent access.
- **Flaky tests stabilized**: 5 fake-ZFS tests with `can_spawn_fake_zfs` pre-flight check;
  assertion diagnostics improved.
- **Coverage**: 81.4% → 81.7% line (llvm-cov).
- **Handoff**: `NESTGATE_V470_SESSION43_COMPLIANCE_AUDIT_HANDOFF_APR12_2026.md` created for
  primalSpring with proposed compliance matrix updates.
- Validation: `cargo fmt`, `cargo clippy`, `cargo doc`, `cargo test` — all PASS, zero warnings.

### Session 44: Deep debt cleanup — dead code elimination + dependency evolution (April 11, 2026)

- **21 unwired dead files deleted** (5,755 lines, ~183 KB): Files with no `mod` declaration in
  any parent module, confirmed never compiled. Across 10 crates: nestgate-api (3 files),
  nestgate-config (1), nestgate-discovery (3), nestgate-fsmonitor (3), nestgate-middleware (4),
  nestgate-nas (1), nestgate-performance (1), nestgate-security (1), nestgate-types (4).
- **`blake3` evolved to pure Rust**: `default-features = false, features = ["std", "pure"]` —
  eliminates `cc` C compiler dependency and all C/ASM code from the hash function. ecoBin
  compliance strengthened.
- **BearDog sovereignty violation fixed**: 13 hardcoded "BearDog" references in
  `btsp_server_handshake.rs` (runtime errors, doc comments, log messages) replaced with
  capability-neutral "security provider" wording. Test updated to match.
- **`bonding_handlers.rs` extracted**: Smart-refactored `storage_handlers.rs` from 1048→772
  lines by extracting bonding ledger handlers into `bonding_handlers.rs` (distinct domain).
- **`#[allow(...)]` → `#[expect(...)]`**: `tarpc_client.rs` `dead_code`, `nestgate-discovery`
  `deprecated` — now with documented `reason` strings per idiomatic Rust.
- **Dead discovery module deleted**: `performance_benchmarks.rs` (387 lines, 46 `println!`
  calls, no `mod` declaration) removed from nestgate-discovery.
- **Audit completed (no changes needed)**: `#[allow(deprecated)]` in ZFS tests (correct for
  testing deprecated APIs), `println!`/`eprintln!` (all in `#[test]` or doc comments),
  hardcoded paths (FHS defaults with `NESTGATE_*` env overrides), `BIOMEOS_*` env vars
  (ecosystem layout convention), production mocks (all properly gated).
- Validation: `cargo fmt --check` PASS, `cargo clippy --workspace --lib` zero warnings,
  `cargo doc -D warnings` PASS, `cargo deny check bans` PASS, 448 tests PASS

### Session 43: Cross-spring storage IPC + ionic bond ledger (April 11, 2026)

- **Cross-spring storage IPC RESOLVED**: Added `storage.retrieve_range` — chunked byte-range
  reads for large tensors/datasets (4 MiB max per chunk, base64 encoded, returns
  `{data, offset, length, total_size, encoding}`). Added `storage.object.size` — pre-flight
  object size check without reading content (`{exists, size, storage_type}`). Both search
  blob and object paths, resolving PG-04 (wetSpring), neuralSpring Gap 5, healthSpring.
- **Ionic bond ledger storage RESOLVED**: Added `bonding.ledger.store`,
  `bonding.ledger.retrieve`, `bonding.ledger.list` — durable persistence for ionic bond
  contract records on behalf of BearDog (security capability provider). Records stored under
  `__bonding/{contract_id}/{record_type}.json` in family-scoped datasets. Supports full bond
  lifecycle: proposal → active → seal (provenance). Resolves BD-IONIC coordination item.
- **New methods wired**: 5 new JSON-RPC methods registered in unix_socket_server dispatcher
  and advertised in capabilities list. IPC surface now 63 methods.
- **15 new tests**: `retrieve_range` (params validation, missing key, chunked blob read),
  `object_size` (params, missing, blob sizing), `bonding_ledger` (validation, round-trip,
  multi-record-type, empty family list). 448 total nestgate-rpc tests PASS.
- Validation: `cargo fmt` PASS, `cargo clippy --workspace --lib` zero warnings,
  `cargo doc -D warnings` PASS
- wateringHole: PORTABILITY_DEBT timeline updated, PRIMAL_GAPS.md NestGate section fully
  RESOLVED

### Session 42: NG-08 ring elimination + deep debt cleanup + doc refresh (April 11, 2026)

- **NG-08 RESOLVED**: `ring` v0.17.14 eliminated from production binary. `reqwest` replaced with
  `ureq` 3.3 + `rustls-rustcrypto` 0.0.2-alpha (pure Rust TLS). `fetch_external.rs` refactored
