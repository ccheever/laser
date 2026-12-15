# Session waits report

## Coverage

This lane covers five files and 809 Rust lines. Both production files
are partial. The production logic, test projections, dependencies,
scaffolding and commands are described in README.md and research.md.

| Highest rung | Files | Rust lines | Status |
|---|---:|---:|---|
| 0 | 1 | 238 | wait_conditions.rs has an unrun simulator case |
| 1 | 0 | 0 | |
| 2 | 4 | 571 | two partial sources (349) and two replayed test files (222) |
| 3 | 0 | 0 | integrated gate failed |
| 4 | 0 | 0 | no independent review |

## Checks

* 135 of 135 tests on each of native O3, ASan and UBSan, Pilot and wasm32.
  The library approved 1,516 sites with 923 residual. The replay approved
  3,611 sites with 924 residual. The K-only build also passed without
  RUST_TREE.
* 106 recorded cases plus 18 presentation decisions agree. The native
  generator matched one million operand splits and one million UTF-8
  classifications. All eight adapter early-return faults were detected.
* Nine paired samples of 20,000 presentation decisions gave medians
  of 6.986 ms for Rust and 10.536 ms through K. Per batch the measured
  allocation requests were 30,000 totaling 3,680,000 bytes for Rust
  and 24,948 totaling 3,826,688 bytes through K.
* The first samples of condition, compile and observed left six, six and fourteen
  surviving mutations respectively. After strengthening the tests, 159 of 160
  seeded changes are refused. The exception changes order < 0 to
  order <= 0 after equality has returned. See mutation-survivors.tsv.

## Integrated result

The adapter run passed 446 tests, failed 11 and ignored 73. The 32
test targets have identical counts and individual failing names to
the unmodified control. Both zero-test documentation targets finished
successfully through the adapter. The test sources assigned to this
group compare byte for byte with the pin. The harness redirects five
temporary path literals to the lane's scratch area. It changes no
assertions or expectations. The adapter uses two private session
modules, the observation bridge and visibility changes to route fields
in its disposable copy.

All four condition and six observed tests passed. Three engine CLI
cases and both separately selected hourly browser cases passed. The
dependent exact-session-host-engine passed all 14 cases. The sixth
CLI case was ignored with the message `requires a dedicated iOS
simulator`. The unfiltered run returned Cargo status 101. The evidence
writer returns failure for this result even though the same failures
occur in the control. I ran the build, mutations, native oracle,
integration and evidence stages separately while developing the runner.

The repository gate passed all four checks including 22 caps cases.
A branch-wide `git diff --check` reports `new blank line at EOF` for
codec.lsrk and model.lsrk in the evaluator's vendored location files.
Both are byte-identical to their source. I left them unchanged under
the vendor rule. The same check excluding vendor passes.

## Control and failed checks

The reference run had 446 passing tests, 11 failures and 73 ignored
across session and its engine host. The failing output is excerpted in
oracle/stock.json. In that run the separate zero-test documentation
targets also failed with E0463 for exact_core_engine and exact_session
when an overlapping cargo build for the oracle replaced artifacts.
The isolated offline Cargo retry built both targets successfully.
Neither contains doctests. The normal check serializes Cargo invocations. The two ignored web
tests are invoked separately, so they still appear in the ignored
count of the main run.

| Target | Failures | Output excerpt |
|---|---:|---|
| session unit tests | 3 | `the first badge must be selectable`, `Absent { reason: Ambiguous }`, `4 tests, 0 failed` vs `3 tests, 0 failed` |
| fixtures | 1 | `verify.incomplete` produced a termination finding for carried state `items` in timer `poll` |
| hosts_cli and notes_cli | 2 | `Err(("lookup what is not mounted", ...))` vs `Ok(())` |
| origin_module | 1 | `not within the bound; last seen: no node has test id module-failed` |
| record_cli | 4 | `the record, whole` differed before the three seeded why assertions |

Earlier problems remain relevant for reproduction. The initial Rust
fixture extractor stopped at an embedded string with
`syntax-unterminated-string`. Matching whole compile invocations
fixed it. A first mutation baseline failed to compile because a shift
needed parentheses. The tool reported `the command does not pass on
the unchanged copy (exit 2 after 0 s); nothing was seeded`. The first
integration attempt reported `path must be shorter than SUN_LEN`.
Moving TMPDIR to the short private parent of CARGO_TARGET_DIR fixed
socket creation. A later run passed 441 with 16 failures and 73 ignored.
Five web unit failures reported `ResolveMessage: Cannot find module`
for playwright-core. Linking the already cached pinned version in the
disposable checkout let the web tests start. No packages were installed.

## Remaining work

See BLOCKERS.md. The complete Contract parser and compiler, native Plan
representation, route setup, retained Until and typed scope handles
remain Rust dependencies. The Linux host cannot supply the dedicated
iOS simulator. The unfiltered Rust suite must pass before any integrated
rung can be awarded. The lead can use the current shared declarations
without changes. No files outside the waits group need a commit here.
