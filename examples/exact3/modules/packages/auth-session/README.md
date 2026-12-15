# @exact/auth-session in Laser K

Run `./check.sh` with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR, EXACT3_PIN, K_PIN and RUST_TREE set. Use `./check.sh bench` for paired timings.

## Interface and ownership

The native module maps to native.lsrk. The error vocabulary is in schema.lsrk. Borrowed text uses UTF-8 and lengths use u32. Each instance owns its state. A host completion belongs only to the issuing instance.

Rust item | K counterpart | Ownership
---|---|---
PACKAGE_ID and schema() | au_id and au_schema | immutable K data, caller owns returned ModuleSchema
AuthSessionReducer (Default, Clone, L1Reducer.initial_state and step) | au_reduce and au_text | K selects state changes and ordered effects, doubles own external state
AuthSessionRequest (auth_url, callback_url, state, ephemeral)|au_request arguments|caller lends text
AuthSessionResult (callback_url, code, state, error)|au_redirect ranges|K decodes, caller receives result
AuthSessionError and From<LocalServerError>|au_error, au_message and au_core status|K classifies, host lends I/O detail
validate_auth_url, callback_matches_grant, validate_request, verify_callback_redirect|au_url, au_grant, au_request, au_redirect|K owns validation, query decoding and comparison
AuthSessionCore.default, begin, is_ephemeral_active, accept_loopback_callback, complete_redirect, cancel, destroy|au_core, au_loopback with ls_origin, au_http and au_retry|K owns active identity, flags and retry limit. Host binds, serves and closes requested listener
native.AuthSessionEdge.launch_sheet, cancel_active, destroy, is_destroyed|au_native requests|injected sheet owns OS state
UnboundAuthSessionEdge (Default and AuthSessionEdge)|au_edge|K manages refusal and destruction
AuthSessionNativeHost.new, edge, is_destroyed, last_result, open_auth_session, destroy|au_native, au_publish and au_message|K selects launch, publication and teardown. Adapter lends grant and result backing
AuthSessionNativeHost.run_canonical_scenario|au_scenario|K sequences fixture

## Execution boundary

The core uses six u64 cells for destruction, activity, request ID, ephemeral mode, listener presence and attempts. A wrong ID leaves the active request untouched. A matching completion consumes it before verification. K chooses bind, close, verification, HTTP status, retry or publication. The host invokes the actual local-server listener and supplies TCP completions. The K address writer comes from local-server. A seven-word range table distinguishes absent query values from present empty strings.

The native host uses three u64 cells for active launch, request ID and publication. Actions 40 through 46 control cancellation, validation, launch, verification, publication and teardown. au_publish supplies four field boundaries and two option flags to reconstruct the borrowed last-result view. au_message produces the full public error text including nested loopback errors. The host lends the typed grants, request and returned payload and invokes the sheet and door. The supplied effects retain their platform state.

The adapter retains generic Serialize and Deserialize for AuthSessionRequest and AuthSessionResult. This leaves lib.rs partial. The compiler probe is in repro/serde.lsrk. The descriptor and concrete replies originate in K. Rust converts wire bytes to the consumer's ModuleSchema and JSON values. Inputs use disjoint, initialized buffers. Borrowed data must stay live through the last access. Discard unpublished work on a trap.

## Reproduction

Run `./check.sh` with the shared environment and the pinned Rust checkout in RUST_TREE. The driver accepts EXACT3_BASE as a fallback. It uses Python 3, Node, Clang, the bundled or system Wasm linker, Cargo offline and locked, and kmutate. It compares every vendored base file with the newest published snapshot. It builds K independently of Rust and uses Cargo examples in a private mirror for the comparison.

The optimized generator links the original crate and the adapter side by side. It reports the seed-dependent input on a difference. Fixed vectors then run with Lean on native release, forced ASan/UBSan, Pilot and Wasm. The integration pass replaces the two package implementation files only in the mirror and checks the original test bytes, package tests and exact-module-registry. A second test binary forces an early return before each package binding independently and must fail for that binding. The original integration counts exclude this extra binary.

The mutation runner copies the K implementation, linked vendor inputs, vectors and private checks to a standalone test directory. Each fault runs `./check.sh replay` against that copy on Wasm. Only a full successful run writes evidence.json. `./check.sh bench` writes seven alternating sample pairs to baseline.json.

## Scaffolding

File | Lines
---|---:
check.sh | 8
oracle/main.rs | 324
oracle/adapter/lib.rs | 349
oracle/adapter/native.rs | 271
oracle/generate.rs | 272
oracle/audit.rs | 74
oracle/debug.rs | 19
oracle/run.py | 324
oracle/wasm.cjs | 11
oracle/bench.rs | 24
oracle/private.lsrk | 307
oracle/vectors.txt | 129
oracle/mutations.txt | 40
repro/serde.lsrk | 4

These counts are excluded from the port. Generated bindings, binaries and the scratch workspace stay outside source control.
