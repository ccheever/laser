# @exact/sign-in in Laser K

Run `./check.sh` with LASER, LASER_LEAN_CHECK, CARGO_TARGET_DIR, LASER_CACHE_DIR and RUST_TREE set. The benchmark `./check.sh bench` compares nonce digest in alternating optimized pairs after warmup. Keep raw elapsed times and memory measurements. These are exploratory measurements.

## Interfaces and owners

The native session owns client names, grants and revocation membership. K authorizes and verifies the nonce before publishing an assertion. Provider presentation and credential state observations come from the edge. ModuleDoor owns admission, leases and grants. Reducers consume a borrowed session and durable checkpoint, then publish a new pair and an ordered effect list. The caller supplies backing storage and drops it at teardown. K determines logical size and which updates commit. Text loans are UTF-8. Indices are u32, clocks and byte totals u64.

The table names the planned K operations and wire layouts. Fields and variants travel with their enclosing type. See coverage.csv for implementation status.

### lib.rs

| Rust item | K operation or layout |
|---|---|
| `native` | `si_native` |
| `PACKAGE_ID` | `si_package_id` |
| `GOOGLE_SERVER_CLIENT_ID_KEY` | `si_google_server_client_id_key` |
| `GOOGLE_IOS_CLIENT_ID_KEY` | `si_google_ios_client_id_key` |
| `OPTIONAL_CONFIG_KEYS` | `si_optional_config_keys` |
| `SignInProvider` | `si_sign_in_provider` |
| `AppleCredentialState` | `si_apple_credential_state` |
| `SignInAssertion` | `si_sign_in_assertion` |
| `SignInError` | `si_sign_in_error` |
| `hash_nonce_sha256_hex` | `si_hash_nonce_sha256_hex` |
| `authorize_request` | `si_authorize_request` |
| `verify_assertion_nonce` | `si_verify_assertion_nonce` |
| `schema` | `si_schema` |
| `SignInReducer` | `si_sign_in_reducer` |
| `SignInReducer::initial_state` | `si_sign_in_reducer_initial_state` |
| `SignInReducer::step` | `si_sign_in_reducer_step` |

### native.rs

| Rust item | K operation or layout |
|---|---|
| `SignInEdge` | `si_sign_in_edge` |
| `SignInEdge::present_apple` | `si_sign_in_edge_present_apple` |
| `SignInEdge::apple_credential_state` | `si_sign_in_edge_apple_credential_state` |
| `SignInEdge::present_google` | `si_sign_in_edge_present_google` |
| `SignInEdge::revoke_user` | `si_sign_in_edge_revoke_user` |
| `SignInEdge::destroy` | `si_sign_in_edge_destroy` |
| `SignInEdge::is_destroyed` | `si_sign_in_edge_is_destroyed` |
| `UnboundSignInEdge` | `si_unbound_sign_in_edge` |
| `UnboundSignInEdge::present_apple` | `si_unbound_sign_in_edge_present_apple` |
| `UnboundSignInEdge::apple_credential_state` | `si_unbound_sign_in_edge_apple_credential_state` |
| `UnboundSignInEdge::present_google` | `si_unbound_sign_in_edge_present_google` |
| `UnboundSignInEdge::revoke_user` | `si_unbound_sign_in_edge_revoke_user` |
| `UnboundSignInEdge::destroy` | `si_unbound_sign_in_edge_destroy` |
| `UnboundSignInEdge::is_destroyed` | `si_unbound_sign_in_edge_is_destroyed` |
| `SignInNativeHost` | `si_sign_in_native_host` |
| `SignInNativeHost::new` | `si_sign_in_native_host_new` |
| `SignInNativeHost::is_destroyed` | `si_sign_in_native_host_is_destroyed` |
| `SignInNativeHost::revoke_credential` | `si_sign_in_native_host_revoke_credential` |
| `SignInNativeHost::sign_in_with_apple` | `si_sign_in_native_host_sign_in_with_apple` |
| `SignInNativeHost::get_apple_credential_state` | `si_sign_in_native_host_get_apple_credential_state` |
| `SignInNativeHost::sign_in_with_google` | `si_sign_in_native_host_sign_in_with_google` |
| `SignInNativeHost::destroy` | `si_sign_in_native_host_destroy` |
| `SignInNativeHost::run_canonical_scenario` | `si_sign_in_native_host_run_canonical_scenario` |

