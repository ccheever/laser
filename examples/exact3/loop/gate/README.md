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

The first slice implements only lo_gate_stale. The original method answers
42 vectors including processor readings from src/tests/budgets.rs. The Rust
oracle is 31 lines and benchmark 36 lines. No adapter yet.
