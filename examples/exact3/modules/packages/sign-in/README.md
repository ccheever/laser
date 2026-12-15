# @exact/sign-in in Laser K

Run `./check.sh` with LASER, LASER_LEAN_CHECK, CARGO_TARGET_DIR, LASER_CACHE_DIR and RUST_TREE set. The benchmark `./check.sh bench` compares nonce digest in alternating optimized pairs after warmup. Keep raw elapsed times and memory measurements. These are exploratory measurements.

## Interfaces and owners

The native session owns client names, grants and revocation membership. K authorizes and verifies the nonce before publishing an assertion. Provider presentation and credential state observations come from the edge. ModuleDoor owns admission, leases and grants. Reducers consume a borrowed session and durable checkpoint, then publish a new pair and an ordered effect list. The caller supplies backing storage and drops it at teardown. K determines logical size and which updates commit. Text loans are UTF-8. Indices are u32, clocks and byte totals u64.

Grant and revocation sets use a little-endian u32 length before each UTF-8 value. K finds the matching frame, inserts, removes or clears it into a disjoint loan. A sheet advances only after the preceding command succeeds. The digest status is 0 success, 1 unsupported, 2 denied, 3 invalid, 4 mismatch or 5 short. The adapter retains client strings and the provider handle and encodes token and user as JSON strings.

The driver joins the files in `order` after removing import lines and expanding tabs. This works for native and wasm32. No Rust sources generate package code or declarations. The schema operation returns a byte length or −1. Reducer input tags 1, 2 and 3 mean call, stimulus and stream tick. Other tags have no effect. Inputs include the compact, sorted JSON of each checkpoint component and payload. The result contains the replacement session and ordered effects. The original durable value is retained. Discard the output on 4294967295 (grow and retry) or 4294967294 (malformed input). A trap discards the unpublished step and leaves its charge unknown. Only the owner may construct or mutate a session header.

The adapter supplies storage, translates the public Rust types, uses serde to cross the typed JSON boundary and invokes the injected ModuleDoor and platform interfaces. The table includes these host bindings. Public constants in the adapter mirror the K declarations. See `coverage.csv` for the distinction between integrated evidence and ownership.

### lib.rs

| Rust item | K operation or layout |
|---|---|
| `native` | native.lsrk |
| `PACKAGE_ID` | si_declaration.package_id |
| `GOOGLE_SERVER_CLIENT_ID_KEY` | si_config 0 |
| `GOOGLE_IOS_CLIENT_ID_KEY` | si_config 1 |
| `OPTIONAL_CONFIG_KEYS` | si_config pair (2, 1) |
| `SignInProvider` | si_authorize_request provider 0 Apple or 1 Google |
| `AppleCredentialState` | si_label 0–3 |
| `SignInAssertion` | si_verify_assertion_nonce and si_assertion, unused code retained by caller |
| `SignInError` | si_authorize_request status and si_label 10–14 |
| `hash_nonce_sha256_hex` | si_hash_nonce_sha256_hex |
| `authorize_request` | si_authorize_request |
| `verify_assertion_nonce` | si_verify_assertion_nonce |
| `schema` | si_schema |
| `SignInReducer` | si_initial and si_step |
| `SignInReducer::initial_state` | si_initial |
| `SignInReducer::step` | si_step |

### native.rs

| Rust item | K operation or layout |
|---|---|
| `SignInEdge` | Host callbacks selected by si_dispatch and si_next |
| `SignInEdge::present_apple` | si_next 2 |
| `SignInEdge::apple_credential_state` | si_dispatch 2 |
| `SignInEdge::present_google` | si_next 3 |
| `SignInEdge::revoke_user` | si_revocations insert then host callback |
| `SignInEdge::destroy` | Host teardown |
| `SignInEdge::is_destroyed` | Host query |
| `UnboundSignInEdge` | si_unbound one-byte state |
| `UnboundSignInEdge::present_apple` | si_unbound op 0 |
| `UnboundSignInEdge::apple_credential_state` | si_unbound op 2 |
| `UnboundSignInEdge::present_google` | si_unbound op 1 |
| `UnboundSignInEdge::revoke_user` | si_unbound op 3 |
| `UnboundSignInEdge::destroy` | si_unbound op 4 |
| `UnboundSignInEdge::is_destroyed` | si_unbound op 5 |
| `SignInNativeHost` | si_door, si_dispatch, si_next and si_revocations |
| `SignInNativeHost::new` | Host client strings, grant frames and empty user loan |
| `SignInNativeHost::is_destroyed` | Host query via edge |
| `SignInNativeHost::revoke_credential` | si_revocations 1 |
| `SignInNativeHost::sign_in_with_apple` | si_door op 0 and si_next |
| `SignInNativeHost::get_apple_credential_state` | si_door op 2 and si_dispatch |
| `SignInNativeHost::sign_in_with_google` | si_door op 1 and si_next |
| `SignInNativeHost::destroy` | si_revocations 3 then edge and Door teardown |
| `SignInNativeHost::run_canonical_scenario` | si_scenario and si_label |

## Native protocol

si_host keeps the current operation and consumes Door and credential completions. It decides cancellation, error notification and destruction order. si_assertion takes raw UTF-8 and quotes it with base_quote. A replay follows each canonical step and tests failure at every sheet transition. The ignored macOS bridge case requires Swift 6 on macOS.

Rust still implements generic serde for SignInProvider, AppleCredentialState, SignInAssertion. These public trait implementations can receive arbitrary downstream serializers and visitors. The affected source rows remain partial.

## Reproduction

Use the pinned environment with LASER, LASER_LEAN_CHECK, K_PIN, EXACT3_PIN and the offline Rust dependencies. RUST_TREE selects the reference checkout and defaults to EXACT3_BASE outside a lane. CARGO_TARGET_DIR and LASER_CACHE_DIR select build storage. The shared driver in ../media/oracle uses Python 3, clang, Node and Cargo. No step writes into the reference tree.

Run `./check.sh` to verify the vendored Base files, build native and wasm32, run the generated differential, harvest the unmodified Rust vectors and compare the K replay on all four targets. The named faults get separate copies of the affected call paths. The driver verifies every failing test name, checks that bypassing K fails the unmodified Rust suite and runs the package and exact-module-registry with the K adapter. Only a successful run writes evidence.json.

Use `./check.sh generated` for just the seeded differential after the builds. Use `./check.sh mutate` to sample four kmutate faults per local implementation file with seed 1. It runs the committed tests reachable from each changed definition in a temporary copy. An unchanged copy must first pass the whole replay. Raw results go to oracle/kmutate.tsv. Use `./check.sh bench` for seven timed pairs in oracle/baseline.json and `./check.sh combined` for all four packages and the registry in one link. The combined evidence is in ../media/oracle/combined.json.

The excluded scaffolding comprises 316 package-specific Rust oracle lines, 512 Rust adapter lines (191 library and 321 native), 21 benchmark lines, 156 private K test lines and 12 launcher lines. The shared harness adds 388 Python lines, 12 JavaScript lines and 77 Rust template lines. Generated bindings stay in build storage.
