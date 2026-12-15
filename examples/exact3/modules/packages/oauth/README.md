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

## Implemented interface

The inventory above gives logical names. The compiled exports below share entry points by operation. Fields are length-prefixed UTF-8 with a little-endian u32 count. Output lengths are signed. A result of -1 on a byte writer asks the caller to discard the unpublished buffer and retry with more capacity.

| Public surface | Implementation and owner |
|---|---|
| PACKAGE_ID, schema and declarations | oa_schema emits the committed schema. Rust presents the constant and public types. |
| base64url, PKCE, verifier and state equality | oa_base64url_encode, oa_base64url_decode, oa_pkce_s256_challenge, oa_derive_pkce_verifier and oa_constant_time_state_eq |
| ProviderConfig, Origin, claims and errors | oa_validate_endpoint_origin, oa_payload, oa_claims and oa_expired decide acceptance. The caller supplies grant triples and maps error tags to variants. |
| OAuthClient and PendingAuthorization | oa_query constructs the URLs. oa_pending makes the stored image. oa_table replaces, finds and consumes entries. oa_callback decides errors. oa_client owns three words for token presence, rotation and revocation. |
| TokenSet, prepare_refresh, complete_revocation and logout | oa_client and oa_query. Rust retains the typed token strings for borrowed access and projects the stored rotation. |
| OAuthReducer | oa_reduce emits initial state, state updates, error and token reply. |
| OAuthCsprng, OsCsprng and generate_csprng_token | oa_entropy_size and oa_base64url_encode. Rust fills the entropy loan. |
| OAuthNativeHost construction, getters and session state | The zeroed 13-word block in native.lsrk holds epochs, flight, login, refresh and destruction flags. Rust holds config, clock input, grants, edge and entropy source. |
| sign_in and retry | oa_login requests entropy, authorization, exchange, verification, storage and reply. oa_admitted and oa_retry decide admission and 401 disposition. |
| RefreshFlightHandle, PendingRefreshFlight, ForeignRefreshFlight, FinishRefreshError and refresh methods | oa_begin_refresh, oa_retire, oa_finish_refresh, oa_coalesced and oa_publish. Rust presents opaque owned outcomes and calls the door for authority. |
| SignOutOptions, SignOutOutcome, sign_out, sign_out_with and destroy | oa_logout and oa_publish fence session work, select revocation and classify browser outcomes. |
| OAuthEdge, UnboundOAuthEdge and canonical scenario | External handlers, error presentation, redacted formatting and the scenario driver remain in Rust. |

The Rust oracle including the benchmark is 496 lines. The adapter is 1,240 Rust lines including declarations and trait implementations. The counts exclude generated bindings. Run the default check for the three builds, mutations, Lean, Wasm, package and registry tests. Generated artifacts stay in the scratch workspace.

## Reproduction details

Use the lane environment or supply the tool paths above, RUSTUP_TOOLCHAIN from the reference and KPORT pointing to the pin files. Outside that environment provide K_PIN and EXACT3_PIN. The harness records the actual Rust version and hashes the compiler executable. It builds a workspace in the parent of CARGO_TARGET_DIR, checks the resolved packages against the pinned lock and uses Cargo offline with the lock enforced. The setup requires Node for Wasm. On macOS a scratch clang launcher selects the Apple linker for the local SDK.

The harness also includes 290 Python lines, 11 JavaScript lines and a six-line shell launcher. The committed vector text and private K tests are test data. The file oracle/kmutate.tsv records the extra mutation sample separately from the directed edits in evidence.json. To repeat it after the default check, run the following in the sourced environment. Give TMPDIR and PATH the same scratch location and clang launcher as the runner.

```sh
export TMPDIR="$(dirname "$CARGO_TARGET_DIR")"
export PATH="$TMPDIR/bin:$PATH"
for file in *.lsrk
do
  kmutate "$file" --max 4 --seed 1 --root . --run 'python3 -B oracle/replay.py' --out "$TMPDIR/$file.tsv"
done
```
