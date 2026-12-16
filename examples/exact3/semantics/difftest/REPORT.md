# Contract difftest integration

The port remains blocked at rung 2. Keep shipping Rust. All ten
[groups](GROUPS.tsv) have code, ledgers and checks. The eight solo
claims kept the original paths and dependency order. The lead retained
compare and the initial five files. No group is open. The
[aggregate](aggregate.csv) lists 41 Rust files and 16,113 physical lines
exactly once. Each row's K paths are relative to its owning table.

| Highest evidence | Files | Physical Rust lines |
|---|---:|---:|
| 0 | 3 | 1,394 |
| 1 | 0 | 0 |
| 2 | 38 | 14,719 |
| 3 | 0 | 0 |
| 4 | 0 | 0 |

Rung 2 includes six complete sources (937 lines), 28 partial sources
(13,506 lines) and four replayed test files (276 lines). A partial
file counts at its full original size. The complete sources are rng,
state_path, census, mirror, shrink and gen/reads. Replayed files are refusal_tests,
both generator test files and recorded_gate. The other test files are
observe_tests, suggest_tests and a2_tests. Those run under Cargo, but
full independent K replays are missing.

## Shared ownership under Update 6

[SEAMS.tsv](SEAMS.tsv) covers 94 dependencies across the original 29
partial sources. These comprise 47 payloads, 15 objects, 12 maps,
11 storage types and nine callbacks. All have tested K interfaces.
Of those, 92 are published and two are adopted. Counts for each
dependency overlap. Their individual line totals measure the size of
affected files. Only one additional file became complete.

The largest dependency was ordered string storage, used by 27 files
covering 13,431 lines. The new implementation carries the full
117-line `gen/reads.rs` through K, including the nested read map,
branch unions, stale checks, replacement and snapshot emission.
The reference compares a million scans, a million stateful sequences
and 5,668 whole generated programs. It rejects all eight skipped calls.
The default Cargo run reaches all eight operations.

The new [public surface](shared/interface.tsv) has 59 layouts and
263 functions. The [publication log](shared/checks.tsv) records
the joined builds and isolated tests while widening. The final linked
shared and provider probe has 101 tests per build, separate from the
group totals below. Comparison with the publishing commits confirmed
the 92 recorded source hashes, the adopted string module, all new
signatures and the 42 original record layouts. The
[group handoffs](LEAD-NOTES.md) cover 283 pairs of seams and files.
[Provider requests](NEEDS.md) separate local adoption work from
compilation, live execution, evaluation and emission owned elsewhere.

## Direct checks

Run `./check.sh` after sourcing the port environment. The check regenerates
the vectors in scratch and compares them with the committed bytes. The
[combined result](combined.json) records the source order, hash and exit
codes. Each group links to its evidence with the actual pins, host and
commands. The test count is per optimized native, sanitizer, Pilot and
Wasm build. Faults and skipped adapter calls count expected failures.

| Group | Tests per build | Selected faults refused | Adapter skips detected |
|---|---:|---:|---:|
| [Lead](evidence.json) | 131 | 46 | 16 |
| [Generate](generate/evidence.json) | 43 | 20 | 8 |
| [Driver](driver/evidence.json) | 70 | 12 | 4 |
| [Scripts](scripts/evidence.json) | 41 | 15 | 5 |
| [Properties](properties/evidence.json) | 32 | 11 | 6 |
| [Semantics](semantics/evidence.json) | 37 | 14 | 10 |
| [Compare](compare/evidence.json) | 465 | 122 | 45 |
| [Validation](validation/evidence.json) | 45 | 14 | 3 |
| [Verification](verification/evidence.json) | 83 | 14 | 6 |
| [Commands](commands/evidence.json) | 43 | 21 | 4 |
| **Total** | **990** | **289** | **107** |

The separate record probe exercises all 42 layouts and 194 fields on
four builds. Four RNG guard checks also passed. The joined native and
Wasm libraries each have 1,996 sites approved by Lean and 1,558 residual
checks. All vendored base files match snapshot 007. The Plan, Core,
Contract, Origin State and Exact Num sources match the integration
tree byte for byte. The [latest joined build](joined.json) includes
the Contract literal writer added after the initial preflight in
combined.json. That preflight recorded 1,984 approved sites and 1,546
residual checks per target. The integration stage built the updated
library before running the live Rust callers.
A separate Contract probe replays five checked documents and two request
traces on four builds. Its Wasm proof has 1,102 approved and 232
residual sites. The live checked-document producer remains in Rust.
The compiler sources match the pin printed in the evidence.

Million-input comparisons run on the native ABI. For example, the
generation harness checked 1,481,004 choices in 5,668 programs, and
the verification probe checked one million cases each for file order,
readable observations, receipt names, command quoting and walk choices.
The gate encoder reproduced 60,909 bytes for 17 programs and 24 cases.
[Research](research.md) records the separate mutation samples,
counterexamples, equivalent changes, test doubles and host boundaries.

The [Update 6 mutation sweep](oracle/update6-mutations.tsv) sampled
only changed K implementations. Of 882 changes, 844 were rejected,
[37 survived](mutation-survivors.tsv) and one timed out. Changing
`dot+=1` to `dot+=0` stops the path scan from making progress. The
timeout is excluded from the rejection count.

The [timing sample](oracle/bench.txt) has nine pairs after warmup. One
million bounded draws took a median 2.11 ms in Rust and 4.01 ms in K.
Both peaked at 1,536 KiB. The measurement includes one ABI call per draw.

The [portable check](portable.json) passed the joined build and all ten
groups with RUST_TREE, EXACT3_BASE and LANE_ROOT unset. Its joined
source hash, test arms and proof counts match the standalone run.
The repository check passed 22 tests, issue formatting and reference
validation.

## Environment and test harness

The first Update 6 portable run stopped on the vendored Base marker
when the integration tree moved from snapshot 006 to 007. All eight
source files matched 007 byte for byte. The marker was updated and
the portable run restarted with the provider check intact.

The compiler changed during a check. An intermediate build failed
with `Lean certify gate failed on number`. With the updated checker the
same source passed in a fresh cache and again with the original cache.
Both runs spanning the change were stopped and restarted. Another run
reported `clang failed (exit status: 1)` on a property companion mutation,
then `OSError: [Errno 28] No space left on device` copying the base
number module. Only the first warnings were visible for the Clang
failure, so its exact cause is unknown. That run was stopped and
repeated. Neither error counted as a rejected mutation.

The focused run found two harness issues. Cargo ran two binary tests
twice when it discovered both source trees, yielding 103 passes. The
scratch manifest now selects only the explicit binary. Also, the
suggestion precision timer differed by 32 microseconds. The CLI
comparison retains all four wall times separately and compares every
other field. No candidate count or diagnostic text is excluded.

## Integrated checks

The full command exited 1. Its nine independent group checks and
the joined builds passed. The lead stage retained the integration
failures in [evidence.json](evidence.json).

* Both default suites ran the same 112 names with identical test name
  hashes. Each had 101 passes, one failure and ten ignored tests.
  The adapted suite called 78 distinct K bindings, including the
  Contract literal writer. Every required binding was observed
  across the runs.
* The opt-in suites had matching test names and results, five passes
  and five failures each. The live state-path comparison and modified
  record refusal passed separately as well. The original recorded gate
  and a fresh Lean derivation agreed on 17 programs and 24 cases.
* All 14 tests passed in the real development dependent,
  exact-core-difftest. Its fixture uses the two local file packages
  copied in scratch in place of an installer.
* All seven RNG operations ran through the public Cargo API and matched
  2,004 Rust streams byte for byte. The two binaries agreed on the
  seeded runner-only verification, overflow, absent proof argument,
  unknown option and help. The five exits were 0, 2, 2, 2 and 0.
  The command log uses the target directory variable in place of
  local executable paths.

## Integration blockers

The pinned stock and adapted default suites both report

    suggest::precision_tests::caltrain_suggestions_survive_without_existing_property_suppression
    suggest_tests.rs:211:25
    not suggested without existing block: caltrain: chooseScheme writes only none

The four opt-in lowering checks report the same discrepancy

    OPCODES the plan's table differs from Vm.opcodes
    OPCODES plan has 61, lean 54

The opt-in test of a press waiting for due work after refused batches
reports the following failure at observe_tests.rs:722

    assertion `left == right` failed
      left: 2
     right: 0

No assertion, expectation, recording or digest was refreshed. The first
check during implementation also reached scripts while that directory
was incomplete. The subsequent focused check passed its group stage.
The lane's BLOCKERS.md has commands and diagnostics for each group.

## Replacement blockers by group

* Generate needs Contract compilation for send-twice retries. Recursive
  emission and environment state remain Rust.
* Driver needs Core Plan Session::due and run_due for the live runner.
  Host answers, storage, transcripts and timing remain Rust.
* Scripts needs that driver for settlement, Contract for authored tests,
  and Bun and JSON for launch facts.
* Properties needs Contract property parsing and checking. Evaluation,
  writer histories and final suggestions remain Rust. The Caltrain
  assertion also blocks the full integrated suite.
* Semantics needs Contract type checking and checked Lean emission.
  Rust still handles AST traversal, arithmetic expectations, Lean
  modules, processes and caching.
* Compare needs compiler, runner, property, script and Lean providers.
  Rust still supplies OS calls, typed backing and gate JSON decoding
  and validation.
* Validation needs the compiler and module emission for both sides.
  The four opcode disagreements also block opt-in lowering checks.
* Verification needs the mapped compiler, live driver, property checker
  and Lean embedding. Rust retains prefix state, identity and proofs.
* Commands needs those complete execution paths. Other subcommand
  parsers, git, sorting, scheduling and reporting remain Rust.
