# OAuth client in Laser K

This is an experimental port of exact-auth-oauth. Shipping Rust remains the
reference. See coverage.csv for implemented scope. The table specifies the
intended interface before implementation. K names have the prefix oa_.

| Rust API | K entry or representation | Owner |
|---|---|---|
| account_key | account_key | K frames both identities, hashes them and writes lowercase hex |
| AuthConfig { issuer, authorization_endpoint, token_endpoint, client_id, scopes, callback_uri, access_secret }, validate | config, url, field | K validates UTF-8 fields in order and rejects reserved query keys |
| callback_scheme | scheme | K checks and lowercases the custom scheme |
| AuthError (all variants), From<SecretError>, Display, Error | error, secret_error, display | K selects the diagnostic and HTTP status policy. Rust converts public enum tags |
| AuthOutcome { ok, code, message, retryable }, From<AuthError> | outcome | K publishes success or a redacted failure |
| TokenResponse, from_json, expires_in, received_at, refusal | token, lifetime, receipt, refusal | K validates and retains decoded fields and optional receipt time |
| TokenTransport::exchange, LoopbackHttpTransport, HttpsTokenTransport | post, response | K chooses endpoint policy, limits and outcome. Host performs the blocking HTTP and TLS request |
| AccountState { SignedOut, SignedIn, Locked, Unavailable }, AccountSnapshot { state, subject, issuer, account_key, generation, error } | snapshot | K publishes the projection. The adapter lends an immutable Rust view |
| PendingAuthRequest { authorize_url, state, nonce_generation } | begin | K retains verifier, state, revision and nonce. Host fills random bytes |
| committed_revision | record | K decodes the leased metadata and returns its revision |
| AuthSessionController::new, snapshot, committed, turn | init, snapshot, revision, turn | Each controller owns one K state with its config, committed record and generation |
| load_initial, retry_unlock, try_follow_store | restore, follow | K orders reads, checks bindings and publishes load errors, recovery or a new snapshot |
| begin_sign_in, cancel_sign_in, complete_callback | begin, cancel, callback, install | K owns the pending exchange, expiry, retry, staging, rollback and publication |
| sign_out | sign_out, cleanup | K owns the durable tombstone, fence and outstanding slot deletions |
| read_secret_for_header, try_read_secret_for_header | header | K checks revision and expiry on both sides of the read. Host takes a blocking or nonblocking lease |
| refresh, begin_refresh, complete_refresh, refresh_access | refresh, prepare, commit, settle | K selects a retained completion or a new flight and reloads the controller |
| Refresh, revision, turn, run | refresh, revision, turn, settle | Detached K login and endpoint. Store identity stays bound through commit |
| Prepared { Send, Done }, RefreshRequest::send | prepare, send | K hands off a form and an exclusive flight. Rust carries the platform handle |
| RefreshCompletion::commit, Commit { Done, Again }, result | commit, result | K judges store, login and turn. Again retains the answer and flight |
| Refreshed { Committed, Superseded, Joined, Revoked, SignedOut } | result tags | K chooses the terminal result and release point |

Host requests suspend a call until its completion arrives. The host owns OS
handles, clock, random source, I/O and the borrowed backing memory. K owns
the contents and publication of its regions. A trap discards private work.
A durable write may already be visible and requires a reload.

Source the lane environment, set RUST_TREE to the pinned Rust checkout and
run ./check.sh. The paired workload for ./check.sh bench is account_key on
the same UTF-8 pairs, including result production. Alternate order and keep
raw elapsed nanoseconds and peak resident memory. No timing gate.
