# @exact/auth-session in Laser K

Run `./check.sh` with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR and RUST_TREE set. Use `./check.sh bench` for paired timings.

## Interface and ownership

Native items follow the native module entry. Borrowed text uses UTF-8 and lengths use u32. Each instance owns its state. A host completion belongs only to the issuing instance.

Rust item | K counterpart | Ownership
---|---|---
PACKAGE_ID and schema() | au_schema | immutable K data, caller owns returned ModuleSchema
AuthSessionReducer (Default, Clone, L1Reducer.initial_state and step) | au_reduce | K selects state changes and ordered effects, doubles own external state
AuthSessionRequest (auth_url, callback_url, state, ephemeral)|au_request arguments|caller lends text
AuthSessionResult (callback_url, code, state, error)|au_redirect ranges|K decodes, caller receives result
AuthSessionError and From<LocalServerError>|au_error and au_core status|K classifies, host lends I/O detail
validate_auth_url, callback_matches_grant, validate_request, verify_callback_redirect|au_url, au_grant, au_request, au_redirect|K owns validation, query decoding and comparison
AuthSessionCore.default, begin, is_ephemeral_active, accept_loopback_callback, complete_redirect, cancel, destroy|au_core, au_loopback, au_retry|K owns active identity, flags and retry limit. Host binds, serves and closes requested listener
native.AuthSessionEdge.launch_sheet, cancel_active, destroy, is_destroyed|au_native requests|injected sheet owns OS state
UnboundAuthSessionEdge (Default and AuthSessionEdge)|au_edge|K manages refusal and destruction
AuthSessionNativeHost.new, edge, is_destroyed, last_result, open_auth_session, destroy|au_native|K selects launch, publication and teardown. Adapter lends grant and result backing
AuthSessionNativeHost.run_canonical_scenario|au_scenario|K sequences fixture
