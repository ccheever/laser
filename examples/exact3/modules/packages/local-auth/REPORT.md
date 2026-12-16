# Local authentication, keyboard and authentication sessions

All nine Rust files reached rung 3 on Laser Update 7. The three native files are complete. The three libraries remain partial because they expose generic Rust serde traits. The three Rust test files are replayed. Each package has an AUDIT-RESPONSE.md with the independent findings and the tests for each fix.

## Highest evidenced rung

Rung | Files | Rust lines | Status
---|---:|---:|---
1 | 0 | 0 | All builds advanced to replay
2 | 0 | 0 | All replays advanced to integration
3 | 9 | 3,652 | 3 complete native files (728), 3 partial libraries (1,380), 3 replayed test files (1,544)
4 | 0 | 0 | Reserved for independent review

Package | Rust lines | Lean approved / residual | Rust vectors | Cases per backend | Targeted refused | Sample refused | Skip + wrong detected | Package tests passed
---|---:|---:|---:|---:|---:|---:|---:|---:
local-auth | 1,018 | 157 / 91 | 76 | 91 | 23 | 120 / 120 | 15 + 15 | 3
keyboard | 1,019 | 56 / 67 | 38 | 50 | 19 | 120 / 120 | 11 + 11 | 8
auth-session | 1,615 | 318 / 275 | 166 | 189 | 44 | 120 / 120 | 19 + 19 | 8
Total | 3,652 | 531 / 433 | 280 | 330 | 86 | 360 / 360 | 45 + 45 | 19

## Audit and reproduction

1. The integration branch was merged through e8e8008207. The compiler matches 3214567e49a7c269f30b969994aa3e2fde1541a2. Rust used rustc 1.100.1 (20ddd0171 2026-11-25) at fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f. Each evidence file records the compiler binary hash and joined kernel hash. Lean approved 531 sites and retained 433 runtime checks.
2. I exported the three package directories and base snapshot 007 from integration to scratch and applied the repairs there. The snapshot comparison originally stopped all three runs at `base differs from 007: schema/vendor/base/toml/reader.lsrk`. The refreshed peer and nested copies matched all 804 upstream K files, including 95 base files. The final integration and benchmark runs preserved the package inputs, sizes and modification times.
3. Run each package's `./check.sh k-only`, `./check.sh` and `./check.sh bench` with the environment in its README. The standalone runs cleared both Rust tree variables. Native release, ASan/UBSan, Pilot and Wasm each passed 330 tests. The version 2 report must contain the requested path and every expected passing test. The stock and adapted harvests agreed on 280 committed vectors. The other 50 cases exercise private state and boundaries.
4. The generated side-by-side comparisons produced 18,224,128 matching results across 18 categories. Categories share inputs. Each package took its own turn replacing its implementation in the Rust mirror. The unmodified tests passed 19 package cases in total. Each run repeated 41 registry tests with 23 ignored. The Swift driver was unavailable on Linux. The audit host's Darwin native linker failure was not reproduced here.
5. All nine Rust paths appear once across the port. Line counts match the original files. Each of 45 binding skips and 45 wrong successful returns failed the extra test executable. The seeded Rust fallback passed every skip probe and the driver then rejected it at `WRONG_ENTRY la_capable`.
6. The original Wasm replay accepted L1, L5, A3, A4, A9 and A10. New vectors and private checks refuse all six. A8 is equivalent. `test_au_exact_redirect_capacity` failed before the redirect change and now passes. A percent-decoded value fits within its encoded input. JSON and debug writers process scalar-aligned chunks of at most 65,536 bytes per field and preserve K framing and escaping. The checked and wrapping counter paths both match the pinned reference.
7. All 86 targeted edits were refused. The recorded seed 1 samples refused 360 of 360 faults in nine files. The current compiler ran 200 samples on changed K or changed K tests, with 600 seconds allowed per fault. The unchanged keyboard files and local-auth library retain the 335a4d4504eec71fe52b2eec6c4cfcbad0c7b039 results from 72263197da. Each isolated copy runs `./check.sh replay`. The per-file records preserve their commands and pins. `RESWEEP=1 ./check.sh` forces every sample.

## Ownership and remaining capability

- Local-auth selects foreground and gesture checks, prompt, counter update, store actions, error priority and teardown. The host supplies the evaluator, scoped store and door. Tests use an in-memory store.
- Keyboard runs door_latest in a local arena, tracks the pending observation and deadline by index, and controls publication, queue order, slot moves and destruction. Rust lends storage for typed payloads, strings and JSON views. The real dismissal has no resources, so queued and duplicate wakes also have synthetic coverage.
- Auth-session validates grants and redirects, drives listener retry and cancellation, selects sheet actions, writes errors and publishes borrowed result boundaries. The host supplies socket and sheet calls. The loopback address uses the vendored local-server writer. Equal-length state comparisons make no machine timing guarantee.
- The public serializer and deserializer are generic over a caller's Rust trait implementation, associated errors and borrowing lifetime. This holds back declarations spanning 22/406 lines of local-auth, 16/291 of keyboard and 14/683 of auth-session. Each lib.rs stays partial. BLOCKERS.md lists the types and diagnostics from each repro/serde.lsrk. Finishing requires a typed generic trait boundary. The host projections and backing remain visible in each adapter.

The K ABI uses u32 slice lengths. Bounded output transfers eliminate the audit's three inferred expansion cutoffs. Large inputs and contiguous host payloads that still exceed a single ABI span can fail at infallible interfaces. Synthetic limits and multichunk tests were run. No multi-gigabyte allocation was attempted. BLOCKERS.md gives the remaining trait boundary, the exact Update 7 compiler diagnostic and the platform limits. The next step for the partial rows requires a typed bridge for caller-defined serde operations.

## Paired baselines

The workloads run 500,000 capability evaluations, 4,096 keyboard frames with 32 observations each and 10,000 redirect verifications. Each pair used optimized host-dev builds. Seven alternating pairs after warmup had matching checksums. Values are medians under shared-machine load.

Package | Rust ns | K ns | K / Rust | Rust peak KiB | K peak KiB
---|---:|---:|---:|---:|---:
local-auth | 1,489,653 | 3,180,513 | 2.14 | 2,300 | 2,380
keyboard | 858,505 | 2,134,896 | 2.49 | 2,304 | 2,308
auth-session | 11,407,229 | 13,534,270 | 1.19 | 2,300 | 2,400

## Failures encountered and dispositions

- The first test invocation printed `unexpected test option: --lean`. The new runner retains Lean on release and Wasm builds and checks the complete JSON test report.
- The first chunk tests produced LSR0109 and LSR0105 for incorrect named argument order. Passing arguments in declaration order fixed both diagnostics.
- A service fault produced `TimeoutExpired` at 60 seconds. The probe now changes the result to a terminal service error. The harness requires a Rust test failure and the binding diagnostic. It rejects timeouts.
- `undetected WRONG_ENTRY au_double`, `la_protects`, `la_error` and `kb_wake` exposed missing assertions. The tests now check the exact callback, protection bit, failure text and resumed request. The synthetic keyboard contention fixture also runs against stock Rust.

- The first sweep collector stopped on an unused schema line 73 exception after the new sample rejected 40 of 40. The first two files had also rejected 40 each. The revised ledger distinguishes the old sample and A8 from active exceptions. I verified the input copies and reconstructed the counts from the three TSV logs. The final checks validate the recorded source and replay hashes before reuse.

## Earlier failures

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

On Node 24.18.0 the combined `npm run check` printed `Gate exceeded its 60-second budget.` at 60.50 seconds and again at 62.57 seconds on retry. The caps tests, issue check and reference check printed ETIMEDOUT. Under the compiler team's timeout guidance I ran each command separately. All four exited 0. `node scripts/caps.mjs` passed seven categories. `node scripts/caps.test.mjs` passed 22/22. `node scripts/issue.mjs check` passed. `python3 ref-check` found 337 LLP documents and 2,288 references across 58,255 files with zero errors and zero unchecked references.
