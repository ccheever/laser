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

## Reproduction

Source the lane environment first. Use the pinned Rust tree and toolchain, offline Cargo dependencies, Python 3, Node, clang and the Lean checker. The package script delegates to the shared driver in `../media/oracle`. It builds in CARGO_TARGET_DIR, locks a disposable copy of RUST_TREE, runs the reference tests and records Rust answers. It replays the cases on three test arms and wasm32, injects the named faults, replaces only the package implementation in the copy and compares passing test names and test source bytes before running exact-module-registry. It writes `evidence.json` after all checks succeed. Use `./check.sh mutate` for a separate deterministic kmutate sample of four faults per implementation file against `oracle/vectors.txt`. Its output is `oracle/kmutate.tsv`. Run `./check.sh bench` for the raw seven-pair baseline in `oracle/baseline.json`.

The shared harness adds 209 lines of Python for the audit driver, 17 for the mutation replay and 12 of JavaScript for wasm32. Each launcher is eight lines. Use `./check.sh combined` to link all four packages with a single copy of each shared K file and run all four suites and the registry together. The combined output is in `../media/oracle/combined.json`.

Excluded scaffolding totals 214 lines of Rust oracle, 454 lines of Rust adapter (186 library and 268 native), and 21 lines of benchmark. The K-only refusal and state tests occupy 61 lines. Compiler-generated bindings are temporary.
