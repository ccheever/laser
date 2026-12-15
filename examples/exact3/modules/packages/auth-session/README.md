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
AuthSessionError and From<LocalServerError>|au_error and au_core status|K classifies, host lends I/O detail
validate_auth_url, callback_matches_grant, validate_request, verify_callback_redirect|au_url, au_grant, au_request, au_redirect|K owns validation, query decoding and comparison
AuthSessionCore.default, begin, is_ephemeral_active, accept_loopback_callback, complete_redirect, cancel, destroy|au_core, au_loopback, au_http, au_retry|K owns active identity, flags and retry limit. Host binds, serves and closes requested listener
native.AuthSessionEdge.launch_sheet, cancel_active, destroy, is_destroyed|au_native requests|injected sheet owns OS state
UnboundAuthSessionEdge (Default and AuthSessionEdge)|au_edge|K manages refusal and destruction
AuthSessionNativeHost.new, edge, is_destroyed, last_result, open_auth_session, destroy|au_native|K selects launch, publication and teardown. Adapter lends grant and result backing
AuthSessionNativeHost.run_canonical_scenario|au_scenario|K sequences fixture

## Execution boundary

The core uses six u64 cells for destruction, activity, request ID, ephemeral mode, listener presence and attempts. A wrong ID leaves the active request untouched. A matching completion consumes it before verification. K decides whether to bind, close, verify, accept another request or publish. It writes decoded query values to borrowed scratch. A seven-word range table distinguishes absent strings from supplied empty strings. Return 21 refuses inadequate backing or malformed UTF-8. The native host uses three cells to track a launch, its ID and result publication.

Rust retains the typed grant set, callback and state backing, returned strings, last-result view and live server handle. The adapter lends cumulative grant endpoints, invokes the door and sheet, serves requested HTTP work, projects error details and converts typed values. The host performs socket I/O through exact-pkg-local-server. This package supplies no global session or cached approval.

The adapters preserve the public Rust signatures and serde derives. They decode the immutable K descriptor into ModuleSchema. The caller supplies disjoint, initialized backing for the specified widths, discards unpublished scratch after a trap and releases storage after the last borrow. Each package is checked independently with the other registry packages left intact. Coverage is partial wherever these typed projections and host-owned allocations remain.

## Reproduction

Use the pinned Rust toolchain, Python 3, Node, Clang, the Wasm linker and kmutate. The driver can use rustc's bundled Wasm linker. It joins the K files in filename order and builds an optimized static library with Lean. It compiles the oracle in a scratch mirror with Cargo offline and locked, checks committed vectors, runs three-arm parity and Wasm, then tests mutations. The final step swaps only the mirror's two library source files, links generated bindings and reruns the oracle, unchanged tests and exact-module-registry. The driver restores the mirror on exit.

`./check.sh replay` runs the committed K vectors and private checks on Wasm for mutation sampling. Only the full command writes evidence. `./check.sh bench` prints alternating pairs and writes baseline.json. Use the raw samples for comparisons.

## Scaffolding

File | Lines
---|---:
check.sh | 7
oracle/main.rs | 324
oracle/adapter/lib.rs | 349
oracle/adapter/native.rs | 216
oracle/run.py | 223
oracle/wasm.cjs | 11
oracle/bench.rs | 24
oracle/private.lsrk | 255
oracle/vectors.txt | 129
oracle/mutations.txt | 37

These counts are excluded from the port. Compiler bindings, binaries and scratch workspaces stay outside source control.
