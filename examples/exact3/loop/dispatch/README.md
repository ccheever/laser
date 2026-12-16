# exact-loop dispatch

Experimental group under [PLAN](../PLAN.md). Shipping Rust stays in place.
Run `bash check.sh` with the compiler, checker, pinned Rust tree and scratch
directories from PORTING. Use `bash check.sh bench` for paired timings.
The table is the interface plan. The ledger distinguishes implemented parts.
Function names below have the prefix `lo_dispatch_`. Shared records include
all fields in [types](../types.lsrk) declaration order.

| Rust surface | K counterpart | Ownership |
|---|---|---|
| subset, Subset, record_stem | LoSubset, record_stem | Selection owns sorted IDs and verbatim flag order. Stem writes into the caller's loan. |
| Tier, Default, EVERY, parse, name, runs, records, STORAGE_NAME | LoTier, parse, tier_error, runs, text | Immutable tags and labels. Absent unit means workspace. |
| subset::Selection, full, tiered, select, label, record_directory | resolve, select, closure, text | One invocation owns command positions, pending stack, retained bits, refusals and flags. Publish only on success. |
| commands_for, commands_in | commands | Borrow catalog and labels. Run owns ordered groups and due members. |
| HELPER_LIMIT, Dispatch::announce | helper, bound | Dispatch accumulates phase and helper waits. Replay supplies estimate. |
| Limits, for_row, for_dispatch, for_all | LoLimits, allowance, extend | Run owns LoDuration pairs. Defects supplies wrapper allowance. |
| Phase, Timeout, PhaseError, failed_output, output, interrupted, From | LoPhase, LoTimeout, LoPhaseError, error | Command owns status, log and timeout. Storage owns captured bytes. |
| Deadline, new, end, record_failure, setting | LoDeadline, end, failure, option | Worker owns allowance and start. Host supplies clock and environment. |
| DispatchWork, Record, Command, AwaitedRow | LoDispatchWork, LoHourlyRecord, LoCommand, LoAwaitedRow, associate, record, charges | Run owns rows through publication, storage takes published record. |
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
- `bash check.sh` also checks a million generated cases per comparison in the native
  test overlay. It runs stock and adapter cases in disposable indexed
  copies, verifies negative controls and runs the two hourly overlays.
  An unequal set of stock and adapter failures fails the check. Check the
  case names in [integration.json](oracle/integration.json) even if the
  totals agree. Subprocess-only ignored cases retain Rust's normal policy.
- `bash check.sh collect` assembles a split run from verified scratch results
  and the case ledger. It does not run tests. `bash check.sh bench` runs
  the publisher closure benchmark and replaces its raw CSV. After
  the full build, `python3 -B oracle/selection_bench.py` times shipping
  Rust and the K subset adapter in the original crate. Each invocation
  clones the same commands, selects publishers and materializes a result.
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
  edges inside `resolve`. `closure` retains whole commands and counts edge and seed visits.
  `targets` sorts and deduplicates the layouts' live directory names.
- `allowance` takes three binary64 readings and the exclusive resource
  names. It applies Rust's NaN rules, refuses invalid durations and calls
  `limits` for exact nanoseconds. `extend` compares the full seconds and
  nanoseconds of the optional allowance. `option` produces a value, a
  default request or a complete environment error. `bound`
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
- `associate` returns the first awaited row, quiet flag and preferred unit
  for each command. `record` returns counts, raw binary64 sums, ordered
  pending and awaited indices and publisher frequencies in byte order.
  `charges` folds the eight work counters in a shared LoDispatchWork.
  A checked overflow asks the host whether Rust traps or wraps. The
  test in oracle/overflow.py checks all eight fields with overflow checks
  and debug assertions toggled independently in four optimized builds.
- `resolve` takes catalog words, grouped member ranges, shell flags, the
  host and tier, and the original requests. Its statuses are success (0),
  refusal text (1), grow edges (2), grow text (3), malformed input (4),
  missing publisher (5), and no filter (6). A retry discards unpublished
  results. The four output words are selected count or refusal span,
  flag count, visit count or requested edge capacity, and retained count.
  `record_stem` performs the whole hash operation. The Unicode ranges for
  Rust debug quoting are checked in, generated by oracle/debug_table.rs.

## Scaffolding

Line counts exclude generated bindings, vectors, logs, vendored modules
and evidence. Only the twelve K fragments in `order` implement the port.

| Component | Physical lines |
|---|---:|
| K implementation | 1,429 |
| Rust adapter and installers in oracle/adapter | 597 |
| Rust oracle, probes and benchmark outside adapter | 608 |
| Harness Python outside adapter | 1,459 |
| K test templates | 322 |
| Wasm probes in JavaScript | 389 |
| Shell entry | 8 |
| Isolated reproducer code outside the build | 68 |

The broad run installs the combined graph. Two focused overlays replay
the three subset and two tier cases, first with the outer owner and then
with publication, live targets, source keys and deadline sums connected.
The original reference is staged separately. No assigned Rust test is
edited. `oracle/generated.py` appends a test module to the reference crate
and a constructor for private timing data. For the record fold it copies
the pinned expressions between exact delimiters instead of publishing
a million records to disk.

The control build enumerates all changed methods in the three source
files, including the lifetime on unit_for and the String conversion.
It instruments successful generated ABI returns in the innermost method.
It then chooses the original body for each method in turn. A missing
expected return must be detected. The installed method and projection
hashes in oracle/routes.json additionally reject a changed adapter
which calls K and then discards the answer. Reassess those hashes on
changes to the adapter. These checks cover the installed replacements.
The broader Rust worker and serialization paths remain outside the port.

The lead's units overlay covers three validation-only cases. The sibling
build and negative controls are in oracle/catalog_cases.py. The full
check combines those results with the broad suite by exact test name.
[Routes](oracle/test-routes.json) records every platform, tier and subset
case. Replayed means the inputs reached the relevant K operation. It
does not imply that the whole case executed without Rust.
