# @exact/sign-in in Laser K

Run `./check.sh` with LASER, LASER_LEAN_CHECK, CARGO_TARGET_DIR, LASER_CACHE_DIR and RUST_TREE set. The benchmark `./check.sh bench` compares nonce digest in alternating optimized pairs after warmup. Keep raw elapsed times and memory measurements. These are exploratory measurements.

## Interfaces and owners

The native session owns client names, two SiGrant decisions and revocation membership. K authorizes and verifies the nonce before publishing an assertion. Provider presentation and credential state observations come from the edge. ModuleDoor owns admission, leases and grants. Reducers consume a borrowed session and durable checkpoint, then publish a new pair and an ordered effect list. The caller supplies backing storage and drops it at teardown. K determines logical size and which updates commit. Text loans are UTF-8. Indices are u32, clocks and byte totals u64.

The direct replay interface still accepts grant frames. Each frame uses a little-endian u32 length before each UTF-8 value. An ordinary revocation page is an in-place K byte trie. The host lends at least eight zeroed u32 words, preserves them between calls and grows the loan on SHORT. Only K writes its links, terminal flags and free list. Use the original or enlarged loan on retry. Operations 0 through 3 query, insert, erase and clear. The query returns 1 or 0 and successful edits return 0. Error 4294967294 rejects invalid UTF-8 and 4294967295 requests more space. The root handles the empty ID. A missing suffix is reserved before linking, so a short insert leaves the set unchanged. Erasure recycles each unused ancestor up to the first shared prefix. Clearing invalidates each page root. Within one page each byte needs at most 256 sibling comparisons. Page and oversized-key searches are linear in the number of candidate pages or keys. A sheet advances only after the preceding command succeeds. The digest status is 0 success, 1 unsupported, 2 denied, 3 invalid, 4 mismatch or 5 short. The adapter retains client strings and the provider handle. K renders the provider variant, target and escaped details with si_error. K quotes the token and user ID.

The driver joins the files in `order`, followed by the additional modules in `units/` and their shared imports. It removes import lines and expands tabs. This works for native and wasm32. No Rust sources generate package code or declarations. The schema operation returns a byte length or −1. Reducer input tags 1, 2 and 3 mean call, stimulus and stream tick. Other tags have no effect. Inputs include the compact, sorted JSON of each checkpoint component and payload. The result contains the replacement session and ordered effects. The original durable value is retained. Discard the output on 4294967295 (grow and retry) or 4294967294 (malformed input). A trap discards the unpublished step and leaves its charge unknown. Only the owner may construct or mutate a session header.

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
| `authorize_request` | si_grant_part and si_login |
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
| `SignInNativeHost::new` | Host client strings, two K decisions and empty revocation pages |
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

## Large fields

The shared adapter lends at most 65,536 bytes of UTF-8 per part. For a bounded vocabulary or length refusal K sees a validated first part that already exceeds the maximum. Opaque long JSON strings and keys use escaped handles. The host expands only the handles selected by K. The compact structural JSON and each ordinary array loan still use u32 offsets.

For each immutable client K folds pairs of byte slices from successive grant candidates. The first pair resets mismatch, the last commits a nonempty exact match. This handles a split scalar, empty ID and unequal tails. After construction the host discards the input set. K uses only the two generated SiGrant records to authorize calls. K stores revocation trie links and terminal bits in independently growing pages. The si_store operation uses SiCursor to choose each probe, resize and new page. Rust lends the selected storage. Keys longer than 65,536 bytes use K comparisons on every matching chunk and a separate terminal. K copies and probes each byte range in a loan selected by its cursor. Rust allocates or releases the requested buffer. The number of words across pages has no u32 counter. The generated comparison forces 40-word pages, reinserts and removes IDs, distinguishes long keys differing in the last byte and clears the set.

## Reproduction

Set `EXACT_WIDE_NONCE=1` for the additional 4 GiB nonce check. The standard limit checks exercise multipart inputs without that allocation.

Set `LASER`, `LASER_LEAN_CHECK` and `K_PIN` from the pinned compiler environment. Select `CARGO_TARGET_DIR` and `LASER_CACHE_DIR` outside the sources. The shared driver in `../media/oracle` uses Python 3, clang, Node, a wasm linker and Cargo. For the Rust comparison use the pinned `RUSTUP_TOOLCHAIN`, cached offline dependencies and `RUST_TREE` or `EXACT3_BASE`. A Rust tree without Git metadata also needs `EXACT3_PIN`.

Run `./check.sh k` with `RUST_TREE` unset for the native library, Lean verification and wasm32 build. It uses the committed K sources and writes `k-only.json`. A toolchain linker lookup may use `rustc --print target-libdir`.

Run `./check.sh` for the full check. It verifies vendored Base bytes, runs a generated differential against the original crate, regenerates the Rust vectors in scratch and checks the exact bytes against `oracle/vectors.txt`. The replay runs on three Laser arms and Node wasm32. Each named fault must fail its selected test. The original package tests must fail twice, once with native K calls disabled and once with all K calls disabled. The successful run must reach the expected package entries. The driver changes one successful binding result per original suite run. Each run must identify the changed result in at least one failing original test. See rung3.wrong_answer_controls in evidence.json. The driver checks the compiler pin and requires a complete version 2 report for each Laser test file. The successful package and registry runs record K entry counts in `evidence.json`. The integration call graph bounds what those entry points can reach. It does not establish that every conditional branch ran.

`./check.sh generated` runs the seeded comparison after building. `./check.sh mutate` uses seed 1 and up to 40 mutations per local implementation file. Each unchanged copy runs the full committed replay. The fast stage selects tests whose call graph reaches the edit. Survivors face the whole committed replay. `oracle/kmutate.tsv` preserves the fresh discovery run. `oracle/mutations` pairs named tests with source edits. `mutation-survivors.tsv` explains equivalent changes and pins their source hashes.

The full check verifies oracle/mutation-pins.tsv against the pin, source, joined local units and order, vendor tree, private tests, vectors, replay scripts and result rows. Group hashes cover sorted paths and SHA-256 digests. See ../media/oracle/sweep.py. Each discovery survivor is listed in `oracle/resolutions.tsv` with the failing test name or equivalence reference. The suffix `_faultN` is the zero-based row in `oracle/mutations`. Where the discovery tool omitted the operator column, the named gate can test several positions on the same line. A timed-out mutation is recorded separately. The Node runner now stops a looping WebAssembly replay after 60 seconds.

`./check.sh bench` measures seven alternating optimized pairs after warmup. On macOS it reads peak bytes from BSD time, and on Linux it reads KiB from GNU time. `TIME_BIN` can select the executable. `./check.sh combined` tests all four packages and the registry linked together.

All outputs go under `$CARGO_TARGET_DIR/audit_sign-in` or `$CARGO_TARGET_DIR/audit_combined` for the combined run. The driver never refreshes the tracked copies. To retain a successful run, copy `evidence.json` to the package root and `baseline.json` to `oracle/`. The combined report belongs in `../media/oracle/combined.json`.

Excluded scaffolding includes 519 package-specific Rust oracle lines, 642 Rust adapter lines, 21 benchmark lines, 327 private K test lines and 5 launcher lines. The four packages share 704 Python lines, 20 JavaScript lines, 94 Rust template lines and 135 Rust lines for chunk transport. Generated bindings stay in build storage.


## Additional unit checks

The original discovery vectors and file hashes are unchanged. Each new K file has a matching directory under `oracle/`. Its `cases.lsrk` is the discovery corpus. The regular check also runs any `regressions.lsrk` and appends any `compare.rs` to the unmodified Rust comparison executable. It checks the stored discovery inputs and result hashes, including dependencies.

For a changed unit, run `./check.sh mutate NAME` with its file stem. This stages only that file as editable, with the original kernel and imported units as prerequisites. It writes the two TSV files below the package audit directory in CARGO_TARGET_DIR. A survivor makes discovery exit nonzero. Review each survivor, add a regression or explain equivalence and keep the original discovery output with its pin. Shared Debug escaping is swept once under Media. The committed endpoint bytes are reproducible with the pinned rustc and `../media/oracle/debug/table.rs`.
