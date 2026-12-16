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
| Cost, UnitTime | LoCost, LoUnitTime, lo_gate_charge | Gate accounts for attempts and separates build and test time. |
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
that file beside the concatenated gate.lsrk and run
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
  lasts through the final pop. K retains indices into borrowed tables
  and the caller stores failure strings by leader index.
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
dispatch, diagnostic formatting, serde conversion, failure-file ordering
and report storage. It does not provide a complete K gate.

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

The Rust harness has 160 lines of harvesters, 58 generated-input driver
lines and 36 benchmark lines. The adapter has 222 Rust lines plus a
39-line contract. Its two Python installation scripts have 114 lines.
These and the Python and JS test drivers earn no port credit.

The normal check uses the recorded mutation digest. To refresh after a
source or compiler change, run `python3 -B oracle/sweep.py` with the
check environment, inspect each survivor and copy the resulting
`$CARGO_TARGET_DIR/gate/sweep-result.txt` to oracle/sweep-result.txt.
Use `python3 -B oracle/stress.py` after building the adapter for the two
ignored resource-heavy fixtures. The ignored signal subprocess is invoked
by its parent. The workspace-wide seed test requires Git history.

The supplement in oracle/guards.lsrk exercises queue corruption and stale
lock completions. After refreshing the primary sweep, run
`python3 -B oracle/guards.py record` to replay every surviving
non-equivalent change against those cases. The guard driver tests each
matching location when two operators on a line have the same spelling.
Both the primary and supplemental records carry digests. The normal check
verifies them before accepting their counts.
