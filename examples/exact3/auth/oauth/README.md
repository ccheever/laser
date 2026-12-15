# OAuth client in Laser K

The experimental library replaces all six production modules of
`exact-auth-oauth` in a scratch workspace. The shipping crate stays
unchanged. [Coverage](coverage.csv) separates the implemented logic from
the host and ABI work. The public Rust API is preserved for the test
suites, including the dependent `exact-apple-auth`.

## Public interface

K names in this table omit the `oa_` prefix. Controller operations
enter through `step`. Numbers in parentheses identify the operation.
A request pauses the machine until the host supplies the completion.

| Rust item | K counterpart | Ownership |
|---|---|---|
| account_key | account_key, hash | K hashes both framed UTF-8 identities and writes lowercase hex |
| AuthConfig { issuer, authorization_endpoint, token_endpoint, client_id, scopes, callback_uri, access_secret }, validate | config, http, field, pairs | K checks fields in order and serializes URLs and scopes. Rust lends the public strings and maps static help text |
| callback_scheme | url with role 3 | K validates the callback and returns its lowercase scheme |
| AuthError, From<SecretError>, Display, Error | error, secret_error, again | K chooses labels, status text, redaction and retryability. Rust maps tags and static references |
| AuthOutcome { ok, code, message, retryable }, From<AuthError> | success, error | Rust presents K's published values |
| TokenResponse, from_json, expires_in, received_at, refusal | token, answer, refusal | K validates the body, extracts fields and computes deadlines. Rust carries the bytes and optional host timestamp |
| TokenTransport::exchange, LoopbackHttpTransport, HttpsTokenTransport | http_request, post, response | K chooses target, authority, headers, limits and response policy. Host executes direct HTTP or TLS |
| AccountState { SignedOut, SignedIn, Locked, Unavailable }, AccountSnapshot { state, subject, issuer, account_key, generation, error } | project, load_error, frame words 4–6 | K publishes state and identity. Rust materializes a borrowed view |
| PendingAuthRequest { authorize_url, state, nonce_generation } | begin, authorize | K retains verifier, state, revision and nonce. Host fills entropy |
| committed_revision | record | Host reads leased metadata. K validates the record and extracts its revision |
| AuthSessionController::new, snapshot, committed, turn | config, save, project, live record | A zeroed frame starts signed out. K manages committed data, pending data and generation |
| load_initial, try_follow_store, retry_unlock | restore (1, 2, 3) | K orders reads, checks bindings, and publishes recovery or load errors |
| begin_sign_in, cancel_sign_in, complete_callback | start, browser, callback, install (4, 11, 5) | K handles PKCE, state comparison, cancellation, retry, staging, expiry and rollback |
| sign_out | sign_out, cleanup (6) | K owns the tombstone, fence and remaining slot deletions |
| read_secret_for_header, try_read_secret_for_header | header (7, 8) | K checks revision and expiry. Host holds a blocking or nonblocking lease |
| refresh, begin_refresh, complete_refresh, refresh_access | detach, prepare (9), refresh_step (10), route | K selects fresh or retained work, delay, commit and reload. Rust holds the pending flight guard |
| Refresh, revision, turn, run | detach, live record, route | K copies a login, client and endpoint into an independent bank |
| Prepared { Send, Done }, RefreshRequest::send | prepare, request, route | K requests one form exchange. Rust moves the flight with the completion |
| RefreshCompletion::commit, Commit { Done, Again }, result | refresh_step, standing, commit_error | K judges store, login and turn. Again retains the answer and guard |
| Refreshed { Committed, Superseded, Joined, Revoked, SignedOut } | finished | K selects result tags 1 through 5 |

## State and trust boundary

The 135-word frame and its byte bank are one logical owner. See
[frame.lsrk](frame.lsrk) for offsets and [flow.lsrk](flow.lsrk) for the
dispatcher. K advances the cursor, selects spans to copy on compaction,
and charges scratch capacity with `room`. The adapter allocates the
backing vectors. It holds a lease until K returns or releases it, and
carries the exclusive flight across the unlocked exchange and any retry.
It invokes K inside the backend's conditional installation callback.
A trap discards private work. A previous durable write can remain visible
and require a reload. The internal ABI assumes a valid frame and sufficient
disjoint buffers. It is not a public untrusted-input interface.

The host provides entropy, time, sleep, platform trust, socket I/O and
the caller's credential backend. It constructs the Rust Url required by
the transport trait from K's canonical bytes. No Rust OAuth parser,
controller, digest or retry algorithm is linked into the overlay. The
public DTOs, debug and equality traits, and two private test hooks remain
Rust. The four partial source rows describe these boundaries.

## Running the checks

From this directory, provide the pinned LASER, LASER_LEAN_CHECK,
LASER_PIN, LASER_CACHE_DIR, RUST_TREE, CARGO_TARGET_DIR and pinned Rust
toolchain. Set EXACT3_PIN for a source snapshot without Git metadata.
In the lane, source its environment and use the disposable Rust checkout.

```sh
export RUST_TREE="$LANE_ROOT/rust"
./check.sh
./check.sh bench
```

The default command writes [evidence.json](evidence.json). It verifies
the compiler tree, builds K with Lean, regenerates the Rust answers,
checks optimized native, forced-check sanitizer and Pilot builds, rejects
the mutations, runs the seeded grammar and Wasm comparisons, and compares
the names and counts of unmodified Cargo tests. On macOS the Apple suite
includes its two normally ignored Swift compiler tests. A disabled K dispatcher
must fail the state comparison test. The isolated Cargo workspace contains
the five reachable path packages and checks locked registry pins. Cargo
runs offline and locked. The check needs clang, Node and Python 3.

`./check.sh build` verifies and builds only K. `./check.sh replay` checks
committed vectors without the Rust source. [order](order) gives the join
order. The build imports selected complete declarations from the grants
snapshot. Vendor files are unchanged copies from base snapshot 006, secrets and grants. The bench alternates eight
pairs of 20,000 account_key calls and compares every result with Rust.
Peak RSS includes both implementations. See [research.md](research.md)
for the baseline and limitations.

## Scaffolding

Physical line counts exclude generated bindings and build output.

| Files | Lines |
|---|---:|
| Rust adapter including build.rs | 1,084 |
| Rust oracle, grammar, probes and benchmark | 941 |
| Python driver, Wasm runner and shell entry | 226 |
| K test host and private tests | 234 |
| Generated K vectors and traces | 1,655 |
| OAuth K implementation excluding vendor and tests | 2,092 |

Only the last row is authored implementation. The Rust manifests, lock,
evidence, workload samples and mutation lists are data.
