# Gate group

The implementation boundary is loop/src/gate.rs. Rust owns the six test
files, their fixture constructors, gate_with and gate_with_work reexports,
the seeded census and their assertions. This table specifies the intended
interface. See coverage.csv for the implemented subset.

| Rust surface | K interface | Owner and lifetime |
|---|---|---|
| GateOptions, BUILD_FILES | LoGateOptions, LO_GATE_BUILD_FILES | Caller lends root, base, cache, deny, remeasure and allowances through the invocation. |
| gate, gate_report, evaluate, integrated_gate, run_gate, Invocation | lo_gate_step operations 1 through 4, LoInvocation | Gate holds selection, charges, pending work and private index until terminal transfer. Run is the inner loop of evaluate. |
| Verdict, GateReport, GateReport::interruption | LoVerdict, LoGateReport, lo_gate_interrupted | Gate publishes ordered findings, passes, diagnostics and the first interruption. Caller releases result tables. |
| BudgetMiss, BudgetMiss::stale_declaration, ProcessorConfirmation | LoBudgetMiss, lo_gate_stale, LoProcessorConfirmation | One miss owns its optional confirmation. Qualification copies only retained readings. |
| Cost, UnitTime | LoCost, LoUnitTime, lo_gate_debit | Gate accounts for attempts and separates build and test time. |
| Rerun, Pass | LoRerun, LoPass | Receipts supplies key and causes. Gate appends a pass after reuse or successful write. |
| Finding, AppendLine | LoFinding, LoAppendLine | Verdict owns command, reason and optional unredacted append payload. |
| deps_files, deps_files_with | lo_gate_deps | Gate owns count, deadline and lock lifetime. Host enumerates directories and performs OS effects. |
| build_command, prepare_part_only_builds, text | lo_gate_build, lo_gate_prepare, lo_gate_text | Caller lends UTF-8 and output space. K classifies and writes the committed bytes. |
| Snapshot, Snapshot::new, Snapshot::work, tree_id, tree_difference | LoSnapshot, LoSnapshotTrees, lo_gate_snapshot | Gate owns the private index lease. Inventory owns work counters and listings. Return tree IDs before cleanup. |

All shared fields follow ../types.lsrk. Ordered calls and completions follow
../PLAN.md. Native and Wasm exports take scalars and slices. Use bash check.sh
with RUST_TREE pointing to the pinned checkout. The benchmark workload is
repeated classification of the same mix of default and explicit unit misses,
including saturation. Alternate which optimized implementation runs first,
compare totals and retain paired nanoseconds and process peak RSS. This
measures the predicate and boundary alone.

## Implemented boundary

The joined module uses the files in order and imports the unchanged
vendor/base/text.lsrk from snapshot 007. To build independently, copy
that file, ../types.lsrk and ../shared/process_output.lsrk beside
gate.lsrk. Use oracle/ledger_replay.py join to move the three imports
to the head of the module in order. Run
`laser build gate.lsrk --release --lean --static-lib libgate.a`.
The combined driver rewrites the text import into the common base module.

* command.lsrk implements Cargo derivation and the shlex subset needed
  for preparation. Diagnostic replacement lives in diagnostic.lsrk.
  A writer returns the exact size or u64::MAX for refusal. A short
  loan can contain scratch. Publish only when the result fits.
* policy.lsrk owns the discovery clamp, stale threshold, interruption
  recognition, failure classification, verdict and saving decisions,
  failure retention count, receipt eligibility, cost updates and
  processor confirmation decisions. The phase loan holds seconds as
  binary64 bits, waiting, prerequisite, processor and wall milliseconds,
  timeout and success, in that order. The host supplies the clock,
  phase, remaining duration comparison and Unit::hard_over result.
* pending.lsrk owns the stable price and ID order, command grouping,
  failed and passed command slots and FIFO for confirmations. Inputs
  are catalog price, ID and derived command spans for selected indices.
  Span offsets occupy the high half. One checked loan of 6+5n words
  lasts through the final pop. When a leader fails, lo_gate_outcome
  replaces the pending miss slot with a one-based failure index. A
  follower reads the single command and reason already in the verdict.
  The host must keep those failures in insertion order until the final pop.
* ledger.lsrk owns a local Arena[LoGateRow] with an imported LoSpan
  per row. The name table is sorted once and searched for each gate
  and hourly selection in input order. The retention table compares
  signed Unix seconds, nanoseconds and filenames and publishes removal
  indices in increasing order. Rust projects MetadataExt timestamps,
  lends UTF-8 and removes the paths requested. A refused result leaves
  the output index loan unpublished.
* lo_gate_debit computes the phase increment and commits sums in Rust
  statement order. On checked overflow the return identifies the first
  uncommitted slot. The adapter publishes the prefix and performs an
  overflowing add under the actual Rust build setting. When it wraps,
  K replays the original loan in wrapping mode. No OS operation repeats.
* message.lsrk writes wall, build, timeout, exit and confirmation
  messages. It borrows the full log and uses lo_output_tail for the
  final 12000 Unicode scalars. A second projection writes the note
  retained with a processor miss. The host still supplies the rounded
  build milliseconds and converts the initialized bytes to Strings.
* deps.lsrk and index.lsrk own separate 21-word operations. The first
  16 words follow the parent request protocol. Pass action 0 once,
  then 1 with six reply words. Action 2 records cancellation. Complete
  the outstanding request and drain subsequent closes. Sequence,
  handle and generation must match. The host performs each requested
  OS call once. Word 16 returns the fullest directory or the held-slot
  mask. Only successful private-index acquisition transfers a temporary
  directory and live lock. The Snapshot owner still releases them in Rust.

The public gate, report, evaluate and integrate step and lo_gate_snapshot
in the interface table are outstanding. The adapter retains the outer
Rust run loop, time and file primitives, Git commands and tree comparisons,
discovery and selection calls, the receipt and history services, process
dispatch, other diagnostic formatting, serde conversion and report storage. It does not provide a complete K gate.

## Reproduction

Run `bash check.sh` and `bash check.sh bench` with the lane environment
and the Rust tree selected. The harness uses separate Cargo targets for
the control, private-method oracle, adapter and optimized comparisons.
It never edits the reference tree or an original test. The original
control and adapter must produce identical per-test statuses. Inspect
evidence.json and the stock failure excerpts before interpreting a green
comparison. Bypass controls use the extra adapter contract. They show that
the sampled calls affect that contract. They do not prove every original
test traverses the replaced code.

The gate runner compiles the Rust oracle with Cargo offline and locked.
The additional rustc probes use the pinned toolchain and the exact code
blocks from gate.rs, units.rs and process.rs with small input projections.
They compare bytes, order, integer state and floating-point bits. The
checked and wrapping probes build with the opposite debug assertion
setting. The K replay consumes the stored Rust vectors on all three
arms and on Wasm.

The first-call contract exercises the bindings discovered in the installed
adapter. A skipped call must break the contract. A wrong scalar after the
real call must also break it even if K wrote all the output bytes. For the
substitution control, a correct scalar hides that fault and the return-use
check must detect the lost failure. Seven initial answers are captured
from stock Rust. The other entries use the fixed protocol results in
oracle/integration.py. Some contract calls go directly to the binding.
This does not prove that every caller uses the answer in every branch.

The six original mutation records are pinned in oracle/original-inputs.txt.
The verifier checks the K, vendor, replay cases and vectors against those
hashes and retains the original runner digests. The new recorded sweeps
use 40 faults and two jobs per changed file, with a fixed-vector fast
stage. Run python3 -B oracle/ledger_sweep.py or the corresponding
message_sweep.py only after the relevant inputs change. For the ledger
survivors, oracle/recheck.py tests just the four non-equivalent changes
against oracle/ledger-extra.lsrk. The main check verifies all records
and exercises the new cases.

Use python3 -B oracle/stress.py after building the adapter for the two
ignored resource-heavy fixtures. The ignored signal subprocess is invoked
by its parent. The workspace-wide seed test requires Git history.
