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
| ProviderConfig, Origin, claims and errors | oa_validate_endpoint_origin, oa_payload, oa_claims and oa_expired decide acceptance. oa_claim_detail returns mismatched issuer and expired timestamp. The caller supplies grant triples and maps error tags to variants. |
| OAuthClient and PendingAuthorization | oa_query constructs the URLs. oa_pending makes the stored image. oa_table replaces entries. oa_consume performs lookup, consumption and oa_callback validation. oa_client owns three words for token presence, rotation and revocation. |
| TokenSet, prepare_refresh, complete_revocation and logout | oa_tokens, oa_refresh_token, oa_client and oa_query publish, select and invalidate the private token image. Rust exposes the one borrowed TokenSet and drops the temporary image. |
| OAuthReducer | oa_reduce emits initial state, state updates, error and token reply. |
| OAuthCsprng, OsCsprng and generate_csprng_token | oa_entropy_size and oa_base64url_encode. Rust fills the entropy loan. |
| OAuthNativeHost construction, getters and session state | The zeroed 13-word block in native.lsrk holds epochs, flight, login, refresh and destruction flags. Rust holds config, clock input, grants, edge and entropy source. |
| sign_in and retry | oa_login requests entropy, authorization, exchange, verification, storage and reply. oa_admitted and oa_retry decide admission and 401 disposition. oa_bundle encodes the public access token and expiry. |
| RefreshFlightHandle, PendingRefreshFlight, ForeignRefreshFlight, FinishRefreshError and refresh methods | OaFlight, oa_ticket, oa_begin_refresh, oa_retire, oa_settle, oa_finish_refresh, oa_coalesced and oa_publish. Rust presents opaque owned outcomes and calls the door for authority. |
| SignOutOptions, SignOutOutcome, sign_out, sign_out_with and destroy | oa_start_logout, oa_logout and oa_publish fence session work, select revocation and classify browser outcomes. |
| OAuthEdge, UnboundOAuthEdge and canonical scenario | oa_host sequences the scenario, entropy and teardown. oa_redact maps the public error. Rust dispatches host requests and formats Debug. |

See AUDIT-RESPONSE.md for the reviewed boundaries, mutation results and compiler identity check.

oa_message renders refused schemes, reserved parameters, PKCE and CSPRNG errors. See messages.lsrk.

## Reproduction details

The harness needs Rust 1.100.1, the pinned Laser and Lean tools, Node, RUST_TREE, K_PIN and EXACT3_PIN. It also accepts KPORT pointing at the pin files. The reference build resolves the registry closure offline, compares dependency versions and checksums with the pinned lockfile and builds with Cargo offline and locked. The macOS launcher selects the SDK linker. The base refresh check rejects stale or edited shared files.

The release example compares the adapter with a second package containing the unchanged Rust source. The fault probe then runs a separate test binary once as a control and once per skipped entry. Supplemental boundary tests run only in that binary. The default crate and dependent suites retain the original tests. See evidence.json for the test inventories, comparisons, hashes, proof sites and directed mutations.

### Standalone build

Run `./check.sh k` without RUST_TREE or EXACT3_BASE to build the committed K for native64 and wasm32. The full check uses RUST_TREE, falling back to EXACT3_BASE. Use an absolute CARGO_TARGET_DIR for persistent outputs. With no target directory the runner creates a temporary one. The scratch linker, generated vectors and evidence go under `$CARGO_TARGET_DIR/exact3-modules/oauth/`. The benchmark writes baseline.json there too. The check requires generated vectors to match oracle/vectors.txt byte for byte. It leaves the checkout unchanged.

Scaffolding comprises 801 Rust oracle lines including the benchmark, 1,362 adapter lines, 565 Python lines, 14 JavaScript lines and 15 shell lines. These counts exclude generated bindings and test data.

The additional fault trials are in oracle/kmutate.tsv. See oracle/kmutate-pins.tsv for the compiler and hashes of each sweep. Run this only for changed implementation files, passing their names as arguments in the same environment. check.sh verifies the current hashes in oracle/replay-inputs.json. After reviewing new ledger and source hashes, run `python3 oracle/inputs.py --record "$K_PIN"` to refresh the current input manifest before the full check. Each unchanged copy must pass. The default sample tries up to 40 faults per file. Timeouts are reported separately. Each surviving change has a test or an explanation in mutation-survivors.tsv.

```sh
export TMPDIR="$CARGO_TARGET_DIR/exact3-modules/oauth"
export PATH="$TMPDIR/bin:$PATH"
for file in "$@"
do
  kmutate "$file" --max 40 --seed 1 --timeout 28 --root . --jobs 2 --fast "python3 -B oracle/focus.py $file" --run 'python3 -B oracle/replay.py --wasm' --out "$TMPDIR/$file.tsv"
done
```
