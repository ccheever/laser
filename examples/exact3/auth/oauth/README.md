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
| AuthConfig { issuer, authorization_endpoint, token_endpoint, client_id, scopes, callback_uri, access_secret }, validate | open, config, endpoints, validation_room, validate_url, piece, config_room, http, field, pairs, help | K checks each field, sizes URL scratch and serializes endpoints. Rust lends buffers and maps K diagnostics to static references |
| callback_scheme | validation_room, checked_scheme with role 3 | K validates the callback and returns its lowercase scheme |
| AuthError, From<SecretError>, Display, Error | error, secret_error, again | K chooses labels, status text, redaction and retryability. Rust maps tags and static references |
| AuthOutcome { ok, code, message, retryable }, From<AuthError> | success, error | Rust presents K's published values |
| TokenResponse, from_json, expires_in, received_at, refusal | token, answer, refusal, stamp, receive | K validates the body, extracts fields and computes deadlines. Rust carries the bytes and K receipt words |
| TokenTransport::exchange, LoopbackHttpTransport, HttpsTokenTransport | post_plan, post_window, http_request, http_result | K chooses target, authority, headers, limits and response policy. Host executes direct HTTP or TLS |
| AccountState { SignedOut, SignedIn, Locked, Unavailable }, AccountSnapshot { state, subject, issuer, account_key, generation, error } | project, snapshot, load_error | K publishes state and identity. Rust materializes a borrowed view |
| PendingAuthRequest { authorize_url, state, nonce_generation } | begin, authorize, scope_part, url_window | K retains verifier, state, revision and nonce. Host fills entropy |
| committed_revision | revision, record | Host reads leased metadata. K validates the record and extracts its revision |
| AuthSessionController::new, snapshot, committed, turn | config, save, project, scope_room, scope_part, live record | A zeroed frame starts signed out. K manages committed data, pending data and generation |
| load_initial, try_follow_store, retry_unlock | restore (1, 2, 3) | K orders reads, checks bindings, and publishes recovery or load errors |
| begin_sign_in, cancel_sign_in, complete_callback | input_loan, start, browser, callback, install (4, 11, 5) | K handles PKCE, state comparison, cancellation, retry, staging, expiry and rollback |
| sign_out | sign_out, cleanup (6) | K owns the tombstone, fence and remaining slot deletions |
| read_secret_for_header, try_read_secret_for_header | input_loan, header (7, 8) | K checks revision and expiry. Host holds a blocking or nonblocking lease |
| refresh, begin_refresh, complete_refresh, refresh_access | detach, prepare (9), refresh_step (10), route | K selects fresh or retained work, delay, commit and reload. Rust holds the pending flight guard |
| Refresh, revision, turn, run | detach, live record, route | K copies a login, client and endpoint into an independent bank |
| Prepared { Send, Done }, RefreshRequest::send | prepare, request, send, route | K requests one form exchange. Rust moves the flight with the completion |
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

[session_buffers.lsrk](session_buffers.lsrk) declares both public K
records used by the generated bindings. OaInputLoan decides whether the
frame needs the incoming bytes and how far to grow it. OaScopeStream
counts encoded bytes across windows. K encodes the scope suffix once,
then publishes it after the base URL on each sign-in. The host retains
its opaque backing vector separately from the working bank. K validation
uses [config_windows.lsrk](config_windows.lsrk) to size each URL from its
scheme, authority and decoded query names. Validation never buffers
query values. The transport checks path and query windows separately
from its fixed header storage. The public account-key API requires
each individual identity field to have a 32-bit byte length, as in Rust.

The host provides entropy, time, sleep, platform trust, socket I/O and
the caller's credential backend. It constructs the Rust Url required by
the transport trait from K's canonical bytes. No Rust OAuth parser,
controller, digest or retry algorithm is linked into the overlay. The
public DTOs, debug and equality traits, and two private test hooks remain
Rust. Word 43 suspends the active continuation for clock action 18. Word 44
tracks a detached send across the exchange and its receipt clock. The
four partial test rows have disabled platform cases. Two production
rows have limits on oversized URLs and controller storage. See
[BLOCKERS.md](BLOCKERS.md) for the host probe and slice limits.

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

The default command writes a fresh report to
`$CARGO_TARGET_DIR/oauth-check/evidence.json` and prints its path. The
[committed report](evidence.json) is a snapshot of that output. The check
leaves the checkout unchanged. It records the environment pin and
fingerprints the compiler executable and joined K source. A checkout
may include newer compiler sources than the installed executable.

The gate regenerates vectors from unchanged Rust, checks all K tests on
optimized native, ASan/UBSan, Pilot and Wasm, and rejects the explicit
seeds in `oracle/mutations.tsv`. The driver checks completion, names,
statuses and fuel in version 2 of each three-arm test report. The
seed driver first passes the original program, then uses `laser run`
to stop at the first differing assertion for each change. Seven
generated grammars compare one million inputs each in release mode.
Cargo runs offline and locked in a scratch workspace containing the
five reachable packages. Both native suites
must match by name and count before the negative controls run. A
separate integration test replaces a record after the refresh answer
arrives at the same revision and turn. Both the original and overlay
execute it. The scratch trace checks each adapter entry against the
compiled reference. The adapter digest records the reviewed sources.
Each adapter call is individually disabled in a scratch copy of the
generated bindings. The selected test must pass normally and fail when that call
is skipped. Two additional controls substitute Rust answers for scheme
parsing and token refusal. The Apple suite runs both normally ignored
Swift checks on macOS. The Linux check requires the file-store cases and records the
unavailable Swift tests by name.

`./check.sh build` uses the committed K and needs no Rust tree.
`./check.sh replay` runs the committed vectors without regenerating them.
[order](order) lists the join order. The build selects whole declarations
from unchanged grants sources. The snapshots also include base 007 and
secrets. [The manifest](oracle/vendor.json) names each origin and
pins its SHA-256. A full checkout compares all nine base files to the
newest published snapshot. A standalone export uses the pinned hashes.
The full check uses clang, Node and Python 3. The benchmark
alternates eight pairs of 20,000 account-key calls. RSS includes both
implementations. See [research.md](research.md) for the baseline.

## Mutation replay

[The input manifest](oracle/sweeps/inputs.json) distinguishes results
kept from earlier compilers and shared inputs from the round 2 runs.
The full gate checks the current digests, the complete set of modules
and each replay or equivalence. No sweep runs in the ordinary gate.

For a changed module, set `file` and `OA_FOCUS` to the module and its
test group. For example, the URL window sweep uses the config group.
The fast stage runs the relevant committed K cases and transitive
definitions. Only survivors go to the remaining fixed replay, which
also stops on its first failure. The full replay has no Rust dependency.

```sh
file=config_windows
export OA_FOCUS=config
kmutate "$file.lsrk" --root . --max 40 --jobs 2 --timeout 25 \
    --fast 'python3 -B oracle/screen.py "$OA_FOCUS"' \
    --run 'python3 -B oracle/screen.py all' --out "$TMPDIR/$file.tsv"
```

Preserve the initial report. After adding distinguishing cases, put
the TSV in `oracle/sweeps` and run `python3 -B oracle/recheck.py "$file"`.
The replay tests all columns for an ambiguous operator. The recorded
failure count for first-refusal runs is one. [Equivalence notes](mutation-survivors.tsv)
explain surviving cases. Recompute input digests only after reviewing
the relevant changes. [AUDIT-RESPONSE.md](AUDIT-RESPONSE.md) describes
the direct audit seeds separately from the random sweeps.

## Scaffolding

Physical lines exclude generated ABI bindings and build output.

| Files | Lines |
|---|---:|
| Rust adapter including build.rs | 1,330 |
| Rust oracle, generators, benchmark and host probe | 1,619 |
| Python drivers, Wasm runner and shell entry | 743 |
| K test host, private tests and probes | 1,095 |
| Generated K vectors and traces | 1,996 |
| OAuth K implementation excluding vendor and tests | 2,446 |
