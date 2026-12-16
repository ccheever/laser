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

## Running the experiment

The [ledger](coverage.csv) describes the strongest evidence for each
owned portion. A partial row leaves work in Rust. No crate-level adoption
or dependent result is claimed. Run the scripts from the group directory,
with the environment from PORTING, Node 24, Python 3 and the Rust pin.

- `bash check.sh verify` regenerates the vectors in a private Cargo overlay,
  requires byte equality, builds both targets, runs the three test arms and
  production Wasm, checks the vendored modules against the latest base
  snapshot and verifies the recorded mutation inputs and outcomes.
- `bash check.sh` also runs stock and adapter cases in disposable indexed
  copies, verifies negative controls and runs the two hourly overlays.
  An unequal set of stock and adapter failures fails the check. Check the
  case names in [integration.json](oracle/integration.json) even if the
  totals agree. Subprocess-only ignored cases retain Rust's normal policy.
- `bash check.sh collect` assembles a split run from verified scratch results
  and the case ledger. It does not run tests. `bash check.sh bench` runs
  the publisher closure benchmark and replaces its raw CSV.
- To regenerate the mutation records, run the Python commands under
  `mutations.commands` in [evidence.json](evidence.json) with a private
  TMPDIR and the lane environment. Each failing baseline stops that sweep.
  The checked-in TSVs include initial survivors. See the separate guard
  results and [equivalence note](mutation-survivors.tsv).

## Data and control

The ABI uses the projections in PLAN. A range packs a byte or element
offset in the high u32 and a count in the low u32. A missing index is
0xffffffff. The caller lends initialized output and scratch. Discard their
contents on refusal unless a function specifically publishes progress.

- Commands take a shared catalog and title spans. Host 2 requests the
  unfiltered list. Each result is a title index, member count and that
  many unit indices. `positions` maps those membership lists back to the
  catalog. `select` returns either a count of sorted catalog indices or
  a packed span into the refusal buffer. All ones refuses the loan.
  `flags` preserves repeated arguments. The scheduler computes publisher
  edges. `closure` retains whole commands and counts edge and seed visits.
  `targets` sorts and deduplicates the layouts' live directory names.
- `limits` returns nanosecond values before wrapper adjustment. `bound`
  accumulates seconds, nanoseconds and whole helper seconds. `end` takes
  an unsigned monotonic epoch. Rust still owns Instant, replay estimates,
  printed formatting and the platform allowance. `failure` writes status,
  capture and timeout fields only after the storage projection succeeds.
- `step` operation 4 borrows 24 state words. Action 0 takes two little-endian
  u64 values, pruning tag and subset argument count. Action 1 carries the
  six-word completion. Action 2 requests cancellation. Pending calls keep
  their sequence until completion. Never execute the same sequence twice.
  Request word 4 identifies the nested operation. Phases 1 through 11 are
  canonicalize, lock, load units, select, load timings, layout, capacity,
  live targets, prune, free space and record. Phase 13 closes the lock.
  Selection returns the command count in reply word 1. The lock returns
  its handle and nonzero generation in words 3 and 4. Completion word 2
  is the error. State word 23 records successful publication.
- `begin`, `next`, `built` and `ran` use a separate six-word header and
  six words per command. Keep the validated scheduler tables unchanged
  between calls. The final job represents the builder. Completion requires
  the outstanding index and ticket. The native overlay still runs the
  Rust worker pool. These private transitions have local tests only.
- `source` takes a diff, NUL-delimited names, concatenated file bytes and
  one span per nonempty name. All ones marks a non-file. The return gives
  required digest scratch. `sampling`, `readings` and `summary` project
  the command decisions from borrowed rows. Rust retains the serialized
  record, callbacks, trace handling and durable publication.

## Scaffolding

Line counts exclude generated bindings, vectors, logs, vendored modules
and evidence. Only the nine K fragments in `order` implement the port.

| Component | Physical lines |
|---|---:|
| K implementation, all nine files | 1,062 |
| Adapter, Rust and installation scripts under oracle/adapter | 432 |
| Oracle and benchmark Rust outside adapter | 229 |
| Harness Python outside adapter | 1,009 |
| K test templates | 236 |
| Wasm probes in JavaScript | 248 |
| Shell entry | 8 |

The three native overlays have different scope. The broad run uses the
core. The outer owner adds `hourly_on`. The full graph also routes catalog
positions, scheduler edges, live targets, deadline sums and source keys.
The Rust functions still assemble the final typed structures. A separate
test build branches between the original and installed bodies of 19
sampled entries. Its gate requires an entry marker in the installed branch
and must detect its absence when the Rust branch runs. A marker proves
routing only. It does not establish that every field came from K.
