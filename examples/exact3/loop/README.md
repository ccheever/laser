# exact-loop in Laser K

This is an experimental port of the repository gate, revision checks, merge
queue and hourly runner. [PLAN.md](PLAN.md) defines the common projections,
effect protocol, publication and release. [GROUPS.tsv](GROUPS.tsv) lists all
107 files. [coverage.csv](coverage.csv) tracks the scheduler's three files.
The lead also owns [units](units/README.md) with its own ten rows. The
[process](process/README.md) and lease drivers cover five more paths. The
other thirteen groups account for the remaining 89. The following table is the
interface design. A mapping by itself claims no implementation.

## Public API and intended owner

Module names on the left include their public exports and reexports.
On the right, a group followed by a number denotes the corresponding
`lo_GROUP_step` operation. Record fields in [types.lsrk](types.lsrk)
follow the Rust names. Reserved fields use record_id, array_name,
class_name, prerequisites, range_id or exit_code. Child IDs and ranges
are valid for the lifetime of the publishing owner.

| Rust item | K counterpart | Owner and result |
|---|---|---|
| build.rs implementation_key | inventory 5 | Build job sorts paths and hashes the relative names, little-endian lengths and bytes |
| reap_child_groups | process 3 | Process job retains group identity until reaped |
| GateOptions, BUILD_FILES | LoGateOptions, LO_GATE_BUILD_FILES | Gate fixes request limits before discovery |
| gate, gate_report, Verdict, GateReport | gate 1–2, LoVerdict, LoGateReport | Gate owns tree snapshots and publishes ordered verdict and diagnostics |
| BudgetMiss, stale_declaration, ProcessorConfirmation | LoBudgetMiss, lo_gate_stale_declaration, LoProcessorConfirmation | Gate retains observed costs and independent confirmations |
| Cost, UnitTime, Rerun | LoCost, LoUnitTime, LoRerun | Gate accumulates elapsed work and causes per attempt |
| Finding, AppendLine, Pass | LoFinding, LoAppendLine, LoPass | Gate appends fixes and passes in report order |
| receipt Key, history Cause, work Counts | LoKey, LoCause, LoCounts | Receipt key and ordered history travel with reports. Work counts are per invocation |
| checks CheckOptions, CheckReport, CheckFinding, exemptions Count | LoCheckOptions, LoCheckReport, LoCheckFinding, LoExemptionCount | Revision owns pattern results and exempted rows |
| checks default_deny, check | lo_checks_default_deny, checks 1–5 | Revision resolves deny inputs, scans files and publishes the report |
| owners Owners, Shared, Owner, Owners::parse, row, coverage | LoOwners, LoShared, LoOwner, policy 1–3 | Policy owns validated prefix and shared-table rows. Lookup borrows a row |
| pieces ceilings, transition, validate | pt_ceilings, pt_transition, pt_validate via pt_run | Vendored piece table owns ordered checks, policy retains the checked totals |
| units Unit, Unit::gate, Awaited, Platform, BudgetDistribution | LoUnit, lo_units_gate, LoAwaited, LoPlatform, LoBudgetDistribution | Catalog fixes tiers and declarations and publishes pricing |
| lockfiles check | inventory 4 | Inventory owns lock graph and stale-manifest findings |
| measure measure, selections | cli 2–3 | Measurement owns readings and selection report until JSON transfer |
| queue SubmitOptions, QueueVerdict, Cleanup | LoSubmitOptions, LoQueueVerdict, LoCleanup | Queue owns branch and worktree lease until cleanup or named failure |
| queue submit, check, check_admission | queue 1–3 | Queue verifies an integrated tree. Only submit may advance the ref |
| hourly hourly, hourly_with_pruning, hourly_with_selection | dispatch 4 with defaults or explicit pruning and selection | Dispatcher holds checkout lock, commands and workers to completion |
| hourly Record, DispatchWork, ProcessorClass | LoHourlyRecord, LoDispatchWork, LoProcessorClass | Run owns record, cost counters and host classification |
| hourly AwaitedRow, Command, Phase, Timeout | LoAwaitedRow, LoCommand, LoPhase, LoTimeout | Run records each command outcome including log references and deadlines |
| hourly Pruning, Subset, Tier, Tier::EVERY, parse, name | LoPruning, LoSubset, LoTier, LO_DISPATCH_EVERY, lo_dispatch_parse, lo_dispatch_name | Dispatcher validates flags before starting work |
| hourly planned_private_targets, refresh_apple_trace | artifacts 7, trace 5 | Plan owns target set. Trace owner replaces successful observations |
| hourly artifacts Plan::key, cacheable, for_command | lo_artifacts_key, lo_artifacts_cacheable, lo_artifacts_for_command | Plan owns parsed commands, build identity and evidence requirements |
| hourly artifacts Guard::new, own_target, reserve_caches, prepare, directory, counts, shell | LoGuard, artifacts 4–6, lo_artifacts_own_target, lo_artifacts_reserve_caches, lo_artifacts_directory, lo_artifacts_counts | Guard retains targets and counts through shell exit |
| hourly apple_trace Capture::begin, finish | LoTraceCapture, trace 3–4 | Trace owns before image and scratch through observation |
| hourly::defects reexported as defects, TABLE, PLATFORM_VARIABLE, PLATFORMS, QUALIFIED | defects, LO_DEFECTS_TABLE, LO_DEFECTS_PLATFORM_VARIABLE, LO_DEFECTS_PLATFORMS, LO_DEFECTS_QUALIFIED | Immutable defect metadata |
| defects Table, Defect, Record | LoDefectTable, LoDefect, LoDefectRecord | Candidate job publishes revision and witness together |
| defects Defect::active, witness_prefix, misshapen, shape, run | lo_defects_active, lo_defects_witness_prefix, lo_defects_misshapen, defects 1 and 3 | Candidate job checks rows in order and records actual outcomes |

## Lead scope and dependencies

The internal hourly schedule API feeds layout, subset, replay, dispatch
and unit settings. LoPools holds three limits. LoJob projects the admission
fields. The caller retains prerequisite edges and job labels. See the
[scheduler projection](PLAN.md#scheduler-projection).

The piece-table K files are copied unchanged in vendor/piece_table.
Use the base 006 dependencies in vendor/base, including toml, with that
graph. The scheduler requires no piece-table call. The process driver
runs its own host operations and supplies a policy module. Units
imports the process stop classifier for workspace discovery. Rust
still supplies parsed shell steps and decoded checkout metadata. The
group reports distinguish the implemented K operations from the
remaining Rust work.

## Scheduler implementation

The lead port is [schedule/admission.lsrk](schedule/admission.lsrk).
It imports the frozen LoJob projection. Only the test and benchmark
harnesses need a Rust checkout. A standalone build needs that source and
types.lsrk staged together. The public K calls take borrowed arrays and
UTF-8 names projected from typed inputs. All ranges, job IDs and required
output sizes are private caller invariants.

| Rust in hourly/schedule.rs | K counterpart and result |
|---|---|
| Job, Pools, both Default implementations, default_simulators, default_browsers, one_simulator | LoJob, LoPools and lo_schedule_defaults write the nine initial words |
| EARLY_TARGET, EARLY_TARGETS | lo_schedule_early_name and word 6 of lo_schedule_defaults supply the two Rust constants |
| Pools::limit, Job::slots, Job::reserved_simulator_slots | lo_schedule_limit, lo_schedule_slots, lo_schedule_reserved distinguish an absent limit or reservation from zero |
| publisher_dependencies | lo_schedule_dependencies writes ordered edges into private scratch. The caller publishes on success |
| next, next_counted | lo_schedule_next selects the job and reports credit and status. lo_schedule_probes quotes the visit count for an unlimited scan |

The caller owns immutable job data, eligible indices and running workers.
K keeps all tentative ranking and resource state on the stack. A denied
probe erases the candidate and counts the attempt. Status 0 ends a scan,
1 cancels it, 2 reports debug slot addition overflow. A result of
0xffffffff means no winner. The adapter runs the two actual counters and
replays a refused prefix through K. No partially evaluated choice is
published. The dispatcher alone can start work or release a reservation.
The production host contains no scheduler call into Rust from K.

## Reproduction

Set LASER, LASER_LEAN_CHECK, K_PIN or LASER_PIN, RUST_TREE, EXACT3_PIN,
CARGO_TARGET_DIR and LASER_CACHE_DIR. Use Rust from rust-toolchain.toml,
an offline Cargo cache, Bash, Node 24, Python 3.9+ and a native linker.
The lane environment defaults to its own rust directory. For a separate
audit, RUST_TREE takes priority over EXACT3_BASE and missing output and cache
directories default to temporary storage. The benchmark and checks share
scratch directories. Run them sequentially.

The unmodified hourly test requires 32 GiB free on the filesystem of
its temporary repository. Set LOOP_FIXTURE_DIR to an existing writable
directory on a volume with enough room if the default temporary path
has less. The three scheduler test stages use it for temporary files.
Cargo artifacts and Laser caches keep their configured locations.

```bash
bash check.sh
bash check.sh bench
bash check.sh fault
kmutate schedule/admission.lsrk --root . --run 'bash check.sh fault' --max 500 --jobs 2 --timeout 40
```

The check writes [evidence.json](evidence.json). Its inventory counts
the physical lines for each highest reported rung. Unreported groups
remain separate from rung zero until their coverage tables land.
The combined entry
records which group sources landed, their checks in dependency order,
the native and Wasm builds, cross-module record round trips and the
joint Rust adapter. Its cases overlap the group suites. Count originals
once across the two adapters. For process, the joined native test
links the prefixed reader and digest libraries. It tests configuration
include traversal and channel values. The standalone process check
also runs the original Rust cases and reports its own stock failures.
See [the recipe](PLAN.md#combined-check) and [lead notes](LEAD-NOTES.md).

For schedule, the check works as follows. Stock runs the thirteen
assigned cases in the original workspace. A scratch copy adds call capture
around the private Rust functions and checks all frozen answers against
their original bodies. Every fresh and frozen input runs in three K modes
after deduplication. The Node runner uses the production Wasm ABI on every
call, repetitions included. An optimized Rust comparison generates a
million cases. The adapter workspace replaces schedule.rs bodies, keeps the
two Rust data carriers and uses both original test files unchanged. It
also runs two internal replay tests and a separate bypass check. The
adapter build gets the two constants from compiled K. All nonconstant
decisions run at call time. Only test builds observe completed calls.

The isolated mutation command needs the local K sources and committed
vectors. [Research](research.md) covers the evidence limits, failed trials
and [raw paired times](oracle/bench.csv). Keep shipping Rust.

## Scaffolding

Physical lines exclude generated build products and reference tests.
The oracle outside adapter/ uses 753 Rust lines (capture, frozen, bench),
901 Python lines, 171 JavaScript lines and a 54-line K test template.
The adapter directory contains 270 lines of Rust marshalling, constants
and forwarding, 34 lines of test code and a 37-line Python installer.
The 21-line Bash launcher is separate. None counts as ported Rust.
