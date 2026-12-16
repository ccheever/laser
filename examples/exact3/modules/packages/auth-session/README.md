# @exact/auth-session in Laser K

Run `./check.sh` for integration, `./check.sh k-only` without the Rust source tree and `./check.sh bench` for paired timings. See Reproduction below for inputs and outputs.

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

The request checks activation, state, URL and grants in order. The redirect checks callback identity before duplicate fields and compares state last. Combined-invalid inputs pin this order. The adapter checks cumulative grant ends and byte-buffer sizes before allocating. Decoded redirect values fit within the original URL byte count. A malformed subpart consumes at least one three-byte escape. K frames JSON and debug output across scalar-aligned chunks of up to 65,536 bytes per field. The audit uses synthetic sizes at and beyond u32 capacity.

The generated bindings check borrowed slice lengths against u32. An unrepresentable extent at an infallible host interface fails explicitly before conversion. The checks cover the ABI limits with synthetic lengths. They make no claim about Rust parity on objects whose storage exceeds the K addressable range.

## Reproduction

Use the shared environment with `LASER`, `LASER_LEAN_CHECK`, `K_PIN` (or `LASER_PIN`), `EXACT3_PIN` and the pinned Rust toolchain. Set `RUST_TREE` to the reference checkout or use `EXACT3_BASE`. The runner uses Python 3.9 or newer, Node, Clang, the system or bundled Wasm linker, Cargo offline and locked and kmutate. The benchmark uses the host time executable. Set `CARGO_TARGET_DIR` and `LASER_CACHE_DIR` to reuse scratch directories. The runner creates temporary storage if needed.

The checkout can be read-only. The full check writes `evidence.json` and the benchmark writes `baseline.json` under `$CARGO_TARGET_DIR/oracle-auth-session`. The driver prints the result path. The committed records are snapshots of successful runs. To rebuild the K library and run all fixed and private checks independently, use `./check.sh k-only`. This clears both Rust source variables and reads the committed K files, including vendored dependencies. All modes except isolated mutation replay compare every vendored base file with the latest published snapshot.

The optimized generator links the original crate and the adapter side by side. It reports the seed-dependent input on a difference. Lean checks the release library and Wasm build. The version 2 test report must name the complete replay file and every expected test. It must report success on native release, ASan/UBSan and Pilot. Node runs the same cases on Wasm. The integration pass replaces the two package implementation files only in the mirror and checks the original test bytes, package tests and exact-module-registry. A second test binary first runs unchanged. For each exported package binding it then injects an early error and separately corrupts a successful return after K writes the buffers. Both trials must fail a test that reached that binding. A timeout or missing diagnostic fails the check. The original integration counts exclude this extra binary.

The mutation runner copies the K implementation, linked vendor inputs, vectors and private checks to a standalone test directory. Each fault runs `./check.sh replay` against that copy on Wasm. The driver retains each recorded sample with its original compiler pin while its source and replay fingerprints match. A changed replay triggers a fresh sweep. Set `RESWEEP=1` to force it. The benchmark runs one warmup pair followed by seven alternating measured pairs.

## Scaffolding

File | Lines
---|---:
check.sh | 9
oracle/main.rs | 401
oracle/adapter/lib.rs | 392
oracle/adapter/native.rs | 310
oracle/generate.rs | 272
oracle/audit.rs | 145
oracle/debug.rs | 19
oracle/run.py | 416
oracle/wasm.cjs | 17
oracle/bench.rs | 17
oracle/private.lsrk | 374
oracle/vectors.txt | 166
oracle/mutations.txt | 44
repro/serde.lsrk | 4

These counts are excluded from the port. Generated bindings, binaries and the scratch workspace stay outside source control.
