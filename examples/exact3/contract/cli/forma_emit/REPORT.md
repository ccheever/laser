# Forma conversion lane

**Blocked at rung 2. Keep shipping Rust.** The session pass targets
Exact3 fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f and Laser
3214567e49a7c269f30b969994aa3e2fde1541a2. The clean comparison uses
0fae1a858a with Rust 1.100.1 on macOS arm64. The local integration
base is 03cc742837. No shipping or compiler sources changed.

| Highest rung | Files | Rust lines | Status |
|---|---:|---:|---|
| 0 | 2 | 1,431 | Icons and motion untouched |
| 1 | 0 | 0 | |
| 2 | 6 | 2,399 | Four partial sources (2,095) and two replayed tests (304) |
| 3 or 4 | 0 | 0 | |
| Total | 8 | 3,830 | Whole Rust rows, including retained code |

All eight paths occur once across the integration ledgers. The two
generation fixtures cover 10 cases and the Rust golden. Neither the
icon nor motion tests call the converted modules. Their Rust results
give no K coverage.

## Session context

One row changed and none rose. src/forma_import_css.rs remains partial
at rung 2. K now creates the session owner's operation 34, opens the
shared context, issues the producer request and validates the reply
through cli_call_resume. The cache lease lasts through the completion.
The scratch overlay bridge borrows the chosen source and compiler cache
to call compile_path_all_in. It no longer runs Rust CompileSession or
with_cx on this path. The lead still lists the admission producer as
open. The evaluator, compiler, cache implementation, isolated app build,
SVG copies, paths and I/O remain in Rust.

Clean replay without a Rust tree passed 951/951. The full clean
comparison passed with zero differential regressions. The smoke run passed
25 controls and refused all 25 selective bypasses.
The CSS control compares the original overlay function with the adapted
path for a valid proposal over a broken file and for a compiler refusal.
All 215 targeted checks passed. Bypassing the shared open failed 100
of 196 interface cases. Replacing the returned status failed 32.
One million changed replies were refused. The seed-1 sample on
admission.lsrk rejected seven of eight with no timeout. The remaining
predicate tests values fixed at construction, as explained in
mutation-survivors.tsv. The initial smoke build failed with missing
documentation on FeCache and fe_overlay. Both now have documentation.

## Audit changes

AUDIT-RESPONSE.md covers F1–F4. The one-byte stem mutation now fails
four captured Rust cases. The base files match snapshot 007 in both vendor
directories. The sibling emitter and Plan view are current. The full
comparison inventories the Rust it binary and reruns every case lost
to an abort. Its differential and strict outcomes are separate.

Generation uses the shared app parameter table for both missing-design
decisions. CSS uses the shared session, design overlay, compiler call
and diagnostics to select a producer and update the retry set.
The command loop, real compiler, checked values and host effects still
depend on Rust. No row rose in this pass.

| File | Lines | Work still needed |
|---|---:|---|
| forma_icons.rs | 1,125 | cli_compile_path, icon bake and layout |
| src/forma_gen.rs | 622 | cli_params_of loader, checking, vocabulary, non-colour conversion and file calls |
| src/forma_import_css.rs | 582 | cli_compile_path_all_in, compiler cache, isolated admission, evaluation, source locations and I/O |
| src/forma_import.rs | 542 | forma_import_dtcg_import_with, other importers, serde_json::Value, isolated worker and filesystem traversal |
| src/forma_export.rs | 349 | forma_export_dtcg, digest, metadata and file reads |
| forma_motion.rs | 306 | cli_motion_sites and app compiler |

The six entry probes are in repro/. See NOTES.md for provider contracts
and BLOCKERS.md for width limits. LSR1005 and LSR0107 still reproduce
but have workarounds. No production line depends on a compiler change.
The lane bars other agents and reviewers, so no design panel was
convened. The Astra 6.3, Fable and Neon seats remain open.

## Session checks at 0fae1a858a

The local run passed 949/949 K tests on native O3, ASan/UBSan and
Pilot. It compared 1,018 Wasm answers. Replay against a nonexistent
RUST_TREE passed 951/951 including the two private guards. Both Plan
cases passed and failed on bypass. All six Rust captures matched,
including the golden and the type declarations. The optimized Rust
comparisons covered 2,224,128 Unicode inputs and 15 groups of one
million generated cases. See research.md for domains and limits.

| Lean build | Approved | Residual |
|---|---:|---:|
| Conversion, each of native and Wasm | 1,647 | 996 |
| Sibling emitter, each of native and Wasm | 1,705 | 921 |

Bypassing all 35 conversion entries failed 793 of 949 cases. The four
name changes, five boundary changes, one-byte stem mutation and two
private guard faults each failed by name. The first diagnostic deletion
failed to compile with LSR0202 for an unused import. The corrected
form compiled and failed 55 cases. Changing the ID failed 34.
The new mutation samples and equivalent changes are in oracle/audit,
research.md and mutation-survivors.tsv.

## Integration at 0fae1a858a

`./check.sh check` exited 0 in a clean checkout. The differential
comparison found no new failures. The strict integrated result remains
false. Both Cargo runs exited 101. The checker recorded the same
inventory hash, failing tests, ignored cases and stack abort on both
sides. The comparison controls reject a changed inventory, failure,
ignored test, abort or missing required group.

| Run | Passed | Failed | Ignored | Aborted | Dependent |
|---|---:|---:|---:|---:|---:|
| Stock | 2,294 | 116 | 2 | 1 | 19/19 |
| Adapted | 2,294 | 116 | 2 | 1 | 19/19 |

Each initially reported 1,813 passes, 82 failures and one ignored.
Of 1,928 tests in the it binary, 517 went unreported. Reruns found
481 more passes, 34 more failures, one more ignored case and the
stack overflow in stack_depth::deep_whens_fit_a_small_stack. The
recovery parser now handles Rust's expected-panic test labels.

Both runs passed 10 generation, four export, one import and 10 Forma
CLI cases. The Rust paths outside this group passed 10 motion and
23 of 24 icon tests. The grouped icon mismatch reproduced in isolation.
The failing Cargo targets were compile_cost, it, llp1248_wave1, pages,
ported and vnext. The notes app exceeded 33,762,858 instructions in
both runs (34,356,922 stock and 34,567,140 adapted). These results
do not isolate the cost of conversion. See evidence.json and the
failure traces in oracle/. All 25 adapter controls passed and each
failed when the test bypassed its own binding.

## Measurement

In 15 optimized pairs per workload, median K/Rust ratios were 1.393
for camel case, 1.535 for screaming snake case, 2.857 for CSS cascade
and 2.943 for retry including the adapter. All four regressed. Cascade also borrows
28(N+1) bytes for an N-byte sheet. See samples.txt and research.md
for protocol, uncertainty and capacities. No end-to-end speed or
memory parity is claimed.

## Repository gate

The final combined `npm run check` passed in 26.87 seconds with
the updated evidence staged. The earlier timeouts are recorded below.

The initial `npm run check` budget scan passed all seven categories.
The other three commands ran out of time. The gate printed “4 check(s)
failed in 60.09s.” A second run passed budgets, 22 cap tests and issue
format. The reference check reported “spawnSync python3 ETIMEDOUT”
and the gate reported two failures in 60.02s including its deadline.
The separate commands passed 22/22 cap tests, issue format and ref-check
with 337 LLP documents, 2,305 references in 60,867 files, zero errors
and zero unchecked.
