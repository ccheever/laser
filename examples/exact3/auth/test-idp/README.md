# Local test identity provider

Run `./check.sh` here to build the original in scratch, generate the
vectors, replay them, check mutations, verify with Lean, run Wasm and
link the K library into the Rust test workspace. See [evidence](evidence.json)
and [coverage](coverage.csv). Run `./check.sh bench` for paired optimized
PKCE challenges on the protocol test verifier, alternating order and
checking every result.

| Rust | K counterpart | Owner |
|---|---|---|
| FaultConfig (wrong_state, wrong_iss, access_denied, http_500_token, malformed_token_json, expired_token, token_in_subject, reject_bearer, token_status, token_body) | id_faults, id_route | host lends fault snapshot at accept, K decides effects |
| Served (method, path, status) | id_insert, id_snapshot | K appends rows in decision order |
| IdpConfig (accounts, default_account, faults, allowed_callback_schemes, code_ttl, access_ttl) | id_register, id_config | immutable configuration and K header |
| TestIdp::spawn, listen, issuer | id_service, id_issuer | K chooses phases, host owns loopback listener |
| TestIdp::set_faults, refreshes, served, expire_access, revoke_refresh | id_faults, id_control, id_snapshot | host swaps input under lock, K owns counts and grant changes |
| TestIdp::hold_refresh, wait_refresh_held, release_refresh, drop | id_hold, id_service | K owns waiter count, epoch and shutdown order, host sleeps, wakes and joins |
| protocol::Provider::new, respond, served, refreshes, expire_access, revoke_refresh | id_config, id_respond, id_snapshot, id_control | K owns grants, deadlines, log and per-request field arenas |
| protocol::is_refresh | id_token, header word 14 | K classifies before token outcome |
| wire::Request (method, target, bearer, form), read | id_timeout, id_read | K owns parse progress and spans |
| wire::Response (Content, Redirect), json, code, bad_request, write | id_quote, id_status, id_bad, id_write | K produces JSON, status and wire bytes, host writes |
| exact-auth-idp main | id_arg, id_diagnostic, id_service | K parses options, host starts, prints and parks |

## Calling contract

Use the immutable configuration built by id_register in tag order starting
with the issuer. Keep it with one private 20-word header initialized by
id_config and one growable byte loan. Serialize access under the provider
lock. Preserve the used bytes on growth. id_space sizes the arena, response
and scratch loans. id_respond returns -1 on insufficient space before
processing, -2 for invalid input, -3 for the invalid status slice,
-4 for an unrepresentable access deadline and -5 when a K workspace
allocation fails. The adapter restores the Rust panic for -3 and -4
and calls the allocation-failure handler for -5, as Rust aborts there.
-2 covers only malformed slices: a target or form is not bounded by the
16384-byte wire limit on a direct call. K sizes the decoded-field
buffer, the field index and the host scratch from the input as arenas,
so any target up to 1,431,655,765 bytes (where three bytes per input
byte still fit a u32 index) is answered as Rust answers it.
Other returns give the length to publish.
The header carries response status and kind in words 15 and 16. The host
supplies monotonic nanoseconds and 64 random bytes or an empty slice on
entropy failure. Bits 11 and 12 of the request flags are reserved for the
private Rust test adapter's direct token call and maintenance scan.
Bit 13 reports a failed checked addition on the host clock. The host
also retains the listener, accept loop, threads, mutexes and waits.
For that reason src/lib.rs is partial.

Use a fresh ten-word u32 cursor per connection and extend the same input
prefix by at most the requested length. id_read returns 0 for complete,
-1 for a bad request and -2 to close. Retry id_write with its returned
capacity if the output was too small. Publish only a completed response.
Discard the owner on a trap. The host releases loans and OS resources
after shutdown. The original Rust implementation remains the reference.

The host rejects configurations and storage requests outside the K
index range before allocation. The command-line integration check
exercises five errors and a successful ephemeral loopback launch.

See [the audit response](AUDIT-RESPONSE.md) for the regression cases.

## Portable checks

Set LASER to the compiler, K_PIN or LASER_PIN to its commit, LASER_LEAN_CHECK
to its Lean checker, LASER_CACHE_DIR and CARGO_TARGET_DIR to writable
build directories and RUST_TREE to the pinned Exact3 source. For a
source export without Git metadata supply EXACT3_PIN. Select the pinned
Rust toolchain with RUSTUP_TOOLCHAIN=1.100.1. Cargo runs locked and
offline. Clang, Node, Bash, Git, Python 3.10+ and the Rust tools must
be on PATH. Run these from the crate directory.

* `./check.sh` regenerates the Rust vectors and requires byte equality
  with oracle/vectors.lsrk. It tests the joined K on three arms, seeds
  mutations, verifies with Lean, runs Wasm and exercises the adapter.
* `env -u RUST_TREE ./check.sh build` joins the committed K in order
  and emits the verified native library and ABI without Rust sources.
* `env -u RUST_TREE ./check.sh replay` runs every committed case
  with the native K runner, including the additional private checks.
  For each local implementation file use
  `kmutate FILE.lsrk --seed 17 --root . --run './check.sh replay'`.
* `./check.sh bench` runs eight alternating timing pairs. The peak RSS
  covers the single process running both implementations.

Fresh evidence.json, bench.csv and build outputs go under
`$CARGO_TARGET_DIR/kport-auth`. No tracked file is rewritten.
The checked-in evidence and oracle/bench.csv are snapshots.

The [fault log](oracle/kmutate.tsv) records each original result.
A `retested` entry failed when replayed with the expanded cases.
The [survivor table](mutation-survivors.tsv) explains equivalent changes.
The fixed seeds run by `./check.sh` are separate from that sample.

## Scaffolding

The Rust generator is 703 lines, the committed vectors
1414 lines, the private K tests 581 lines and the Rust benchmark
34 lines. The runner uses 235 lines of Python, 11 lines of Node
and 5 shell lines. The Rust adapter, build and client sources total
586 lines. This includes 148 test-only bridge lines. The CLI client
adds 24 Python lines. Generated ABI files stay in the build directory.
