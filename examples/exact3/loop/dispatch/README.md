# exact-loop dispatch

Experimental group under [PLAN](../PLAN.md). Shipping Rust stays in place.
Run `bash check.sh` with the compiler, checker, pinned Rust tree and scratch
directories from PORTING. Use `bash check.sh bench` for paired timings.
The table is the interface plan. The ledger distinguishes implemented parts.
Function names below have the prefix `lo_dispatch_`. Shared records include
all fields in [types](../types.lsrk) declaration order.

| Rust surface | K counterpart | Ownership |
|---|---|---|
| subset, Subset, record_stem | LoSubset, stem | Selection owns sorted IDs and verbatim flag order. Stem writes into the caller's loan. |
| Tier, Default, EVERY, parse, name, runs, records, STORAGE_NAME | LoTier, tier, parse, runs, text | Immutable tags and labels. Absent unit means workspace. |
| subset::Selection, full, tiered, select, label, record_directory | select, closure, text | One invocation owns command positions, pending stack, retained bits, refusals and flags. Publish only on success. |
| commands_for, commands_in | commands | Borrow catalog and labels. Run owns ordered groups and due members. |
| HELPER_LIMIT, Dispatch::announce | helper, bound | Dispatch accumulates phase and helper waits. Replay supplies estimate. |
| Limits, for_row, for_dispatch, for_all | LoLimits, limits | Run owns LoDuration pairs. Defects supplies wrapper allowance. |
| Phase, Timeout, PhaseError, failed_output, output, interrupted, From | LoPhase, LoTimeout, LoPhaseError, error | Command owns status, log and timeout. Storage owns captured bytes. |
| Deadline, new, end, record_failure, setting | LoDeadline, end, failure, setting | Worker owns allowance and start. Host supplies clock and environment. |
| DispatchWork, Record, Command, AwaitedRow | LoDispatchWork, LoHourlyRecord, LoCommand, LoAwaitedRow, summary | Run owns rows through publication, storage takes published record. |
| ProcessorClass, Pruning | LoProcessorClass, LoPruning, processor, policy | Run owns detected class and pruning policy. |
| hourly, hourly_with_pruning, hourly_with_selection, hourly_on | step operation 4 | One run holds root lock and tracks requests, pending, active, leases and completion. Drain on interruption and release on panic. |
| live_targets | targets | Caller takes sorted distinct target names from replay layouts. |
| hourly_fixture, hourly_with | step with supplied completions | Test host owns temporary repository, callbacks and fake timings. |
| apple_trace, refresh_apple_trace, artifacts, planned_private_targets, schedule, defects, timings | trace, artifacts, schedule, defects, replay sibling modules | Reexports and module declarations. Each sibling owns its state. |
| apple_trace_tests and other test modules | Rust oracle only | Test harness owns fixtures. |

No Exact3 source changes. The oracle and adapter are scaffolding.
