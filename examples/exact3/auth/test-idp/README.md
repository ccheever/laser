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
| protocol::Provider::new, respond, served, refreshes, expire_access, revoke_refresh | id_config, id_respond, id_snapshot, id_control | K owns grants, deadlines and log |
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
processing, -2 for invalid input and otherwise the length to publish.
The header carries response status and kind in words 15 and 16. The host
supplies monotonic nanoseconds and 64 random bytes or an empty slice on
entropy failure. Bits 11 and 12 of the request flags are reserved for the
private Rust test adapter's direct token call and maintenance scan.

Use a fresh ten-word u32 cursor per connection and extend the same input
prefix by at most the requested length. id_read returns 0 for complete,
-1 for a bad request and -2 to close. Retry id_write with its returned
capacity if the output was too small. Publish only a completed response.
Discard the owner on a trap. The host releases loans and OS resources
after shutdown. The original Rust implementation remains the reference.

## Scaffolding

The runner joins the files in `order`, including unchanged base snapshot
002. It generates test functions under scratch/auth-checks from the Rust
oracle and records their hash. There are 596 Rust lines of vector generation,
48 private K test lines, 34 Rust benchmark lines, 414 Rust adapter and
build lines, 143 additional test-only bridge lines, 177 Python lines and
11 Node lines. The bridge copies the public data declarations and original
private test bodies at run time. Generated bindings stay in scratch.
