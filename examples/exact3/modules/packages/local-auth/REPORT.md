# Local authentication, keyboard and authentication sessions

All nine Rust files reached rung 3 on Laser Update 6. The three native files are complete. The three libraries remain partial because they expose generic Rust serde traits. Tests remain Rust and are replayed against the adapter.

## Seven audit steps

1. **Compiler and toolchain.** Merged the integration branch through b6a8643bd. The compiler tree matches 335a4d4504eec71fe52b2eec6c4cfcbad0c7b039. Rust used rustc 1.100.1 (20ddd0171 2026-11-25) with Exact3 fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f. The silent findings name none of these packages. No package arithmetic uses f32.
2. **Clean archive.** Ran `git archive HEAD | tar -x -C "$archive"` at 6ed392e5ad1d8dbed3b4299731134342232c9507. The runners, vectors, adapters, K code and snapshots match the subsequent compiler merge. The package READMEs changed. After the full checks and benchmarks all 863 archived package files retained their bytes, lengths and modification times.
3. **Standalone K.** With RUST_TREE and EXACT3_BASE unset, `./check.sh k-only` built the library and ran 302 checks on each of native release, forced ASan/UBSan, Pilot and Wasm. The committed Unicode data needs no Rust source at build time.
4. **Runtime calls.** Every one of the 45 exported package bindings was skipped in turn in a separate test executable. Each skip failed a test with the corresponding diagnostic. Original package tests passed 19 cases. Each dependent run passed 41 with 23 ignored.
5. **Coverage.** All nine Rust paths occur once across the port. Newline counts match `wc -l`. Test rows are replayed. Lean approved 526 sites and retained 429 runtime checks. The compiler digest, environment pins, commands and host results are in each evidence.json.
6. **Refusals and limits.** New cases pin checked and optimized counter overflow, simultaneous request and redirect failures, slot counts, output capacities and their boundaries. Conversions check lengths before narrowing. The capacity tests use synthetic lengths for multi-GiB limits.
7. **Mutation testing.** All 80 targeted changes and 359 of 360 sampled changes were refused. The only equivalent survivor is documented in auth-session/mutation-survivors.tsv. No final sample timed out.

## Highest evidenced rung

Rung | Files | Rust lines | Status
---|---:|---:|---
1 | 0 | 0 | All builds advanced to replay
2 | 0 | 0 | All replays advanced to integration
3 | 9 | 3,652 | 3 complete native files (728), 3 partial libraries (1,380), 3 replayed test files (1,544)
4 | 0 | 0 | Reserved for independent review

Package | Rust lines | Lean approved / residual | Rust vectors | Cases per build | Targeted refused | Sample refused | Skips detected | Package tests passed
---|---:|---:|---:|---:|---:|---:|---:|---:
local-auth | 1,018 | 154 / 89 | 71 | 84 | 21 | 120 / 120 | 15 | 3
keyboard | 1,019 | 56 / 67 | 38 | 50 | 19 | 120 / 120 | 11 | 8
auth-session | 1,615 | 316 / 273 | 149 | 168 | 40 | 119 / 120 | 19 | 8
Total | 3,652 | 526 / 429 | 258 | 302 | 80 | 359 / 360 | 45 | 19

## Reproduction and limits

Run each package's `./check.sh`, then `./check.sh bench` with the shared environment and RUST_TREE pointing to the pinned reference. The archived run used the lane's configured compiler cache and Cargo target directory. The reference and substituted packages are built in a scratch mirror. The commands write evidence.json and baseline.json beneath the printed build directory. The committed records are copies of those outputs. The Laser executable SHA-256 was 883ad10007dbf06a2205c3e944dd2106abc980d97acee9a5217df9f855ca2cca.

The original and adapted harvests agreed on 258 committed vectors. The other 44 cases check private state, ordering, capacity and refusals. The optimized comparisons used one million inputs per category across four local-auth, two keyboard and ten auth-session categories. Categories share generated inputs. Whitespace classification and string escaping each ran over 1,112,064 Unicode scalars. The runner compared the committed escape data against the pinned toolchain.

Each package replaced its own implementation in a separate run, preserving the original test bytes. The three registry runs repeated the same 41 tests. The unmodified Cargo baseline had 60 passes and 23 ignored. The extra skip probes do not count toward these totals. Linux ran the local TCP tests. The macOS Swift driver was unavailable and its URL literals ran separately. No live biometric dialog, sheet or identity provider ran. macOS arm64 has a portable runner and remains untested here.

Each kmutate sample used seed 1 with up to 40 faults per implementation file, a 120-second timeout and `./check.sh replay` in an isolated copy. The auth-session schema comparison at line 72 can use either n < 0 or n <= 0. base_quote returns a negative error or a length of at least two bytes. In a separate check on copies of the archive, all 18 private implementation helpers failed a named Wasm assertion when replaced one at a time with a constant result. Each research.md lists the matching tests. The samples cannot rule out additional faults.

## Ownership and remaining capability

- Local-auth selects foreground and gesture checks, prompt, counter update, store actions, error priority and teardown. The host supplies the evaluator, scoped store and door. Tests use an in-memory store.
- Keyboard runs door_latest in a local arena, tracks the pending observation and deadline by index, and controls publication, queue order, slot moves and destruction. Rust lends storage for typed payloads, strings and JSON views. The real dismissal has no resources, so queued and duplicate wakes also have synthetic coverage.
- Auth-session validates grants and redirects, drives listener retry and cancellation, selects sheet actions, writes errors and publishes borrowed result boundaries. The host supplies socket and sheet calls. The loopback address uses the vendored local-server writer. Equal-length state comparisons make no machine timing guarantee.
- The public serializer and deserializer are generic over a caller's Rust trait implementation, associated errors and borrowing lifetime. This holds back declarations spanning 22/406 lines of local-auth, 16/291 of keyboard and 14/683 of auth-session. Each lib.rs stays partial. BLOCKERS.md lists the types and diagnostics from each repro/serde.lsrk. Finishing requires a typed generic trait boundary. The host projections and backing remain visible in each adapter.

The K ABI uses u32 slice lengths. Synthetic tests cover arithmetic at the limit. An unrepresentable allocation or slice on a host interface without a failure result causes an explicit failure. Full Rust parity for inputs requiring more than u32 addressable storage has not been demonstrated. The generic trait reproducers still fail on Update 6. Its new private function parameters require a named target and do not implement a public generic Rust serializer.

All 795 vendored K files matched their upstream or snapshot sources, including 95 base files from snapshot 006. The build joins only the required dependency declarations. The adapters continue to call the original typed host dependencies.

## Paired baselines

Workloads cover 500,000 capability evaluations, 4,096 keyboard frames with 32 pushes each, and 10,000 redirect verifications. Each used optimized Cargo host-dev builds with one warmup and seven alternating measured pairs. Every pair had matching checksums. K includes its adapter. GNU time measured process peak RSS. Timings are medians under shared-machine contention.

Package | Rust ns | K ns | K / Rust | Rust peak KiB | K peak KiB
---|---:|---:|---:|---:|---:
local-auth | 2,108,657 | 3,362,856 | 1.59 | 2,300 | 2,320
keyboard | 917,105 | 1,987,429 | 2.17 | 2,304 | 2,308
auth-session | 7,786,668 | 7,325,070 | 0.94 | 2,316 | 2,396

## Failures encountered and dispositions

- The early archive and Wasm probes printed `ar: error: unknown option -` and `clang: error: unable to execute command: posix_spawn failed: No such file or directory`. The runner supplies the archive filename and a scratch link to the bundled Wasm linker.
- The first zero-site parser raised `AttributeError: 'NoneType' object has no attribute 'groups'`. The driver handles the compiler's no-sites output. Direct linking produced `error[E0464]: multiple candidates for rlib dependency serde_json found`. The locked Cargo example now resolves dependencies. A keyboard comparison raised `AssertionError` when warnings entered stdout. Diagnostics now remain separate.
- Local-auth integration printed `error[E0308]: mismatched types` with `expected (), found Vec<HandleId>`. The adapter discards the list of released handles.
- Auth-session passed 110/114 in the first expanded replay. Pilot reported `slice.eq_at(0, len=16) out of bounds (slice len=2)`. Prefix checks now guard lengths. LSR1003 on tail_mut required both arguments to declare edit explicitly. LEAN_CUTPOINT_FAIL in test_au_tags stopped the first schema scan with `kmutate: the command does not pass on the unchanged copy`. Splitting the assertions into smaller groups kept all comparisons.
- Initial samples reported 5, 9 and 9 survivors in local-auth lib, native and schema. Keyboard had 8, 16 and 38. Auth-session had 5 and 9 before the schema failure. Added probes cover operation phases, vocabulary, scenario order, malformed backing, exact output bounds and error propagation. Later survivors exposed decimal powers, duplicate insertion and clipped callback, state and reply buffers. All remaining sampled changes are accounted for above.
- Early wait4 results included the launcher memory peak. The new Linux measurements read VmHWM in each process. An interim evidence audit read the previous auth-session evidence before the final check had written its digest and raised `KeyError: 'binary_sha256'`. The final audit checks all three refreshed records.
- Earlier Wasm arena builds reported `use of undeclared identifier 'LaserArena'`. Update 5 builds the real door transition. A preflight sample path collision printed `NotADirectoryError: [Errno 20] Not a directory`. The check now uses its own mutation-inputs directory.
- Keyboard first accepted four stream changes. A second run accepted a false-to-true change in the caller. Budget probes now force both allocation failures, verify failure propagation without losing pending state and require allocation-free destruction. Local-auth accepted a native initialization change from `phase==3` to `true`. Checks now require the initialization action and a cleared counter.
- The keyboard rerun rejected all 120 sampled edits, then raised `AssertionError` for the stale native.lsrk line 33 exception. The seed no longer selected that equality change after the implementation grew. The stale row was removed and the full check repeated.
- The first updated auth-session library run reported `40 seeded, 33 refused, 1 timed out, 6 SURVIVED`. Eight added Rust vectors cover malformed schemes, lookalike hosts, exact IPv6 prefix length and unknown reducer operations. Private tests exercise grant offsets and release on cancellation. A mutation suppressed advancement past an ampersand and looped forever. The Wasm runner now bounds the synchronous test loop to ten seconds after loading the module. This detects nontermination inside the outer build and replay timeout.
- The earlier whitespace check reported `fields.lsrk:172: new blank line at EOF` in an unchanged vendored schema file. The current merge contains the same upstream file. The current branch diff passes the whitespace check.
- The scratch launcher printed `No such file or directory` before starting the checks when refreshing the compiler environment reset its loop variable. Assigning the package after sourcing the environment corrected the launcher.
- The development reference at the maximum counter reported `attempt to add with overflow`. The new harvest catches the panic and verifies its text. The optimized comparison separately checks wrapping to zero.

## Repository checks

The combined `npm run check` reported `Gate exceeded its 60-second budget.` after 60.02 seconds. Caps tests, issues and the reference check printed ETIMEDOUT. Following the compiler guidance, the same commands ran separately. `node scripts/caps.mjs` passed all seven budget categories, `node scripts/caps.test.mjs` passed 22/22 and `node scripts/issue.mjs check` passed. `python3 ref-check` found 328 LLP documents and 2,169 references in 49,097 files with zero errors or unchecked references.
