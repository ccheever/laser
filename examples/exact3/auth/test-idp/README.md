# Local test identity provider

Interface plan for the loopback test fixture. K decides requests under
one provider lock. A call borrows bytes and monotonic time. Only a normal
return publishes output. Discard the owner on a trap. The host executes
socket, clock, entropy, thread, wake and process operations. See coverage.csv.

| Rust | K | Owner |
|---|---|---|
| FaultConfig (wrong_state, wrong_iss, access_denied, http_500_token, malformed_token_json, expired_token, token_in_subject, reject_bearer, token_status, token_body) | id_faults | configuration snapshot at accept |
| Served (method, path, status) | id_served | provider appends in response order |
| IdpConfig (accounts, default_account, faults, allowed_callback_schemes, code_ttl, access_ttl) | id_config | provider owns validated configuration |
| TestIdp::spawn, listen, issuer | id_listen, id_issuer | K selects bind and startup, host holds listener |
| TestIdp::set_faults, refreshes, served, expire_access, revoke_refresh | id_control | K changes provider and exports snapshots |
| TestIdp::hold_refresh, wait_refresh_held, release_refresh, drop | id_hold, id_close | K owns release epoch, host sleeps and joins |
| protocol::Provider::new, respond, served, refreshes, expire_access, revoke_refresh | id_config, id_respond, id_control | K owns grant storage, deadlines and logs |
| protocol::is_refresh | id_refresh | borrowed request |
| wire::Request (method, target, bearer, form), read | id_read | K owns parse progress and spans |
| wire::Response (Content, Redirect), json, code, bad_request, write | id_write, id_status, id_bad | K owns response bytes, host writes |
| exact-auth-idp main | id_arg | K parses arguments, host starts and parks |

Run `./check.sh` here. The benchmark compares PKCE challenge generation
on the protocol test verifier, alternating optimized runs and checking bytes.
