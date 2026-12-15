# oauth in Laser K

Run `./check.sh` with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR and RUST_TREE set. Run `./check.sh bench` for PKCE challenge. Compare alternating paired elapsed times after warmup and record peak process RSS. No replacement claim follows from these samples.

## Interface and ownership plan

The table maps public items including their fields and variants by enclosing type. Names are intended entry points or data layouts. See coverage.csv for implementation status. Callers lend UTF-8 bytes and storage. K chooses output lengths and publication order. A capacity refusal discards scratch output and permits retry. The caller releases the backing storage.

### lib.rs

The client owns pending authorizations keyed by state, tokens, rotation and the revocation flag. Verification consumes a known state before issuer and code checks. The reducer publishes session and durable data together.

| Rust | K |
|---|---|
| `native` | `oa_native` |
| `PACKAGE_ID` | `oa_package_id` |
| `OAuthError` | `oa_oauth_error` |
| `ProviderConfig` | `oa_provider_config` |
| `TokenSet` | `oa_token_set` |
| `PendingAuthorization` | `oa_pending_authorization` |
| `pkce_s256_challenge` | `oa_pkce_s256_challenge` |
| `base64url_encode` | `oa_base64url_encode` |
| `base64url_decode` | `oa_base64url_decode` |
| `validate_endpoint_origin` | `oa_validate_endpoint_origin` |
| `validate_id_token_claims` | `oa_validate_id_token_claims` |
| `OAuthClient` | `oa_oauth_client` |
| `OAuthClient::new` | `oa_oauth_client_new` |
| `OAuthClient::begin_authorize` | `oa_oauth_client_begin_authorize` |
| `OAuthClient::verify_callback` | `oa_oauth_client_verify_callback` |
| `OAuthClient::store_tokens` | `oa_oauth_client_store_tokens` |
| `OAuthClient::prepare_refresh` | `oa_oauth_client_prepare_refresh` |
| `OAuthClient::complete_revocation` | `oa_oauth_client_complete_revocation` |
| `OAuthClient::build_logout_url` | `oa_oauth_client_build_logout_url` |
| `OAuthClient::tokens` | `oa_oauth_client_tokens` |
| `schema` | `oa_schema` |
| `OAuthReducer` | `oa_oauth_reducer` |
| `OAuthReducer::initial_state` | `oa_oauth_reducer_initial_state` |
| `OAuthReducer::step` | `oa_oauth_reducer_step` |

### native.rs

The native session owns login identity, epochs, refresh flights and teardown. The host provides entropy, exchange, revocation, end session and door effects. A foreign completion returns ownership to the caller.

| Rust | K |
|---|---|
| `OAuthCsprng` | `oa_oauth_csprng` |
| `OAuthCsprng::fill_bytes` | `oa_oauth_csprng_fill_bytes` |
| `OsCsprng` | `oa_os_csprng` |
| `OsCsprng::fill_bytes` | `oa_os_csprng_fill_bytes` |
| `generate_csprng_token` | `oa_generate_csprng_token` |
| `SignOutOptions` | `oa_sign_out_options` |
| `SignOutOutcome` | `oa_sign_out_outcome` |
| `OAuthEdge` | `oa_oauth_edge` |
| `OAuthEdge::exchange_code` | `oa_oauth_edge_exchange_code` |
| `OAuthEdge::exchange_refresh` | `oa_oauth_edge_exchange_refresh` |
| `OAuthEdge::revoke_token` | `oa_oauth_edge_revoke_token` |
| `OAuthEdge::end_session` | `oa_oauth_edge_end_session` |
| `OAuthEdge::destroy` | `oa_oauth_edge_destroy` |
| `UnboundOAuthEdge` | `oa_unbound_oauth_edge` |
| `UnboundOAuthEdge::exchange_code` | `oa_unbound_oauth_edge_exchange_code` |
| `UnboundOAuthEdge::exchange_refresh` | `oa_unbound_oauth_edge_exchange_refresh` |
| `UnboundOAuthEdge::revoke_token` | `oa_unbound_oauth_edge_revoke_token` |
| `UnboundOAuthEdge::destroy` | `oa_unbound_oauth_edge_destroy` |
| `derive_pkce_verifier` | `oa_derive_pkce_verifier` |
| `constant_time_state_eq` | `oa_constant_time_state_eq` |
| `PendingRefreshFlight` | `oa_pending_refresh_flight` |
| `PendingRefreshFlight::request_id` | `oa_pending_refresh_flight_request_id` |
| `PendingRefreshFlight::session_id` | `oa_pending_refresh_flight_session_id` |
| `PendingRefreshFlight::generation` | `oa_pending_refresh_flight_generation` |
| `PendingRefreshFlight::token_endpoint` | `oa_pending_refresh_flight_token_endpoint` |
| `PendingRefreshFlight::refresh_token` | `oa_pending_refresh_flight_refresh_token` |
| `PendingRefreshFlight::fmt` | `oa_pending_refresh_flight_fmt` |
| `ForeignRefreshFlight` | `oa_foreign_refresh_flight` |
| `FinishRefreshError` | `oa_finish_refresh_error` |
| `FinishRefreshError::door_error` | `oa_finish_refresh_error_door_error` |
| `FinishRefreshError::from` | `oa_finish_refresh_error_from` |
| `FinishRefreshError::fmt` | `oa_finish_refresh_error_fmt` |
| `OAuthNativeHost` | `oa_oauth_native_host` |
| `OAuthNativeHost::fmt` | `oa_oauth_native_host_fmt` |
| `OAuthNativeHost::new` | `oa_oauth_native_host_new` |
| `OAuthNativeHost::with_csprng` | `oa_oauth_native_host_with_csprng` |
| `OAuthNativeHost::edge` | `oa_oauth_native_host_edge` |
| `OAuthNativeHost::edge_mut` | `oa_oauth_native_host_edge_mut` |
| `OAuthNativeHost::is_destroyed` | `oa_oauth_native_host_is_destroyed` |
| `OAuthNativeHost::has_tokens` | `oa_oauth_native_host_has_tokens` |
| `OAuthNativeHost::auth_epoch` | `oa_oauth_native_host_auth_epoch` |
| `OAuthNativeHost::login_id` | `oa_oauth_native_host_login_id` |
| `OAuthNativeHost::authorize_retry_after_401` | `oa_oauth_native_host_authorize_retry_after_401` |
| `OAuthNativeHost::rotation_epoch` | `oa_oauth_native_host_rotation_epoch` |
| `OAuthNativeHost::set_clock` | `oa_oauth_native_host_set_clock` |
| `OAuthNativeHost::sign_in` | `oa_oauth_native_host_sign_in` |
| `OAuthNativeHost::begin_refresh` | `oa_oauth_native_host_begin_refresh` |
| `OAuthNativeHost::finish_refresh` | `oa_oauth_native_host_finish_refresh` |
| `OAuthNativeHost::retire_stale_flight` | `oa_oauth_native_host_retire_stale_flight` |
| `OAuthNativeHost::refresh_coalesced` | `oa_oauth_native_host_refresh_coalesced` |
| `OAuthNativeHost::sign_out` | `oa_oauth_native_host_sign_out` |
| `OAuthNativeHost::sign_out_with` | `oa_oauth_native_host_sign_out_with` |
| `OAuthNativeHost::destroy` | `oa_oauth_native_host_destroy` |
| `OAuthNativeHost::run_canonical_scenario` | `oa_oauth_native_host_run_canonical_scenario` |
| `Origin` | grants origin fields |
