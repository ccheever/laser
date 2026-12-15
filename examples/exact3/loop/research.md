# Loop port study

## Probe requests

The first slice asks how many callbacks Rust's next_counted would issue
when granted every visit. The two production callers either count visits
or consume replay credit. A quiet or checkout holder prevents any probe.
The debug excess fixture charges another 100 probes per job per candidate.
The K request is allocation free. It borrows the caller's job projections,
retains no bytes and cannot itself start work. Rust still chooses a row.

At this checkpoint the three arms matched 435 distinct snapshots across
37 tests. The 100 to 99 mutation failed four tests on the fixed set.
The 601 stored observations include repeated calls. A fresh 600 calls
produced a different set because real workers complete in different orders.
The oracle compares answers for each snapshot, never the number of races.
The added generator initially failed to compile with E0308 on two usize
lengths passed to a u64 draw. Explicit widening fixed both calls.

Compiler update 3 lets the scheduler import LoJob from types.lsrk unchanged.
The private projection helper stays in the scheduler. No borrowed text is
stored and no K declaration is copied into Rust. No dependency stand-in is
needed. The external scheduler entry is on typed job rows and string spans.
No allocator, tree index or code from directory or layout_graph was needed.

## Measurement rule

Measure the full scan once candidate selection is present. Use the same
fixed set of prepared job arrays, credit and active IDs for optimized Rust
and native K. Compare the selected index and charge. Alternate order, keep
paired elapsed times and a repeat of Rust as a noise control. Report heap
allocation calls and requested bytes separately for marshalling and scans.
Report results as a baseline only. A shared-host sample does not establish
parity or adoption.

## Whole scheduler

K owns the defaults, slots, named limits, reservations, full scan and
publisher resolution. Admission checks both directions of reader conflicts.
A holder with duplicate names contributes once per candidate resource.
The candidate supplies the limit. The priority comparison uses the raw
binary64 payload so it reproduces total_cmp on negative zero and NaNs
without performing float conversions. Overflow of the slot sum becomes
an explicit status on the checked path. The optimized path wraps as the
64-bit Rust release does. The assumed workload has u32-addressable arrays
and a u64-representable visit count.

A reverse search resolves the last publisher for each prerequisite in
unit order. It retains no map or references between calls. This exchanges
Rust's BTreeMap allocation for worst-case quadratic search when the rows
are dense in dependencies. Repeated lookups may justify an index later.
Missing publishers panic in Rust. K returns status 1 and a scratch prefix.
The adapter raises the corresponding failure without publishing any edges.
A short output gives status 2. A larger loan and the same inputs can retry.

The Rust adapter retains typed caller values and lends their projection.
It converts actual index vectors and calls visit for the attempted prefix,
including the denied visit. On refusal it asks K again with the accepted
credit. Evaluation against borrowed immutable data is unobservable before
publication. Only the two count-based callers have been checked. The
projection is private. The Rust boundary takes String and str, so the
names are already valid UTF-8. A future raw table reader must validate
before publishing the ranges. A malformed span is a caller invariant
violation and aborts unpublished work.

### Misses retained

* A seeded swap of requested simulator slots for the pool limit survived
  the first comparison. Both values had been equal in the direct fixture.
  The new inputs give the two fields different values.
* The first sweep of 308 faults refused 296 and left 12 for investigation.
  The added cases include an eight-job debug scan, zero-cost holders,
  missing edges at different offsets and short private output loans.
  A direct bound on the publisher byte range also avoids comparing a
  missing name as a full-length needle on a very large input.
* In the first combined run Cargo reused the capture binary for the stock
  command. It looked for a trace file where stock has none. Separate
  target directories now isolate the three test programs and the release
  comparison. The following lines are from that failed run.

```
called `Option::unwrap()` on a `None` value
failures:
    hourly::pool_tests::a_panicking_worker_or_compilation_fails_its_rows_and_frees_its_slot
    hourly::pool_tests::many_early_cargo_rows_build_in_a_bounded_target_pool
    hourly::schedule::checks::platform_tests::real_shell_resources_quiet_failure_and_tree_writes_use_the_same_runner
    hourly::schedule::checks::resource_tests::a_prebuilt_cache_is_published_once_and_failure_refuses_its_readers
    hourly::schedule::checks::resource_tests::a_ready_publisher_precedes_a_reader_of_its_write_resource
    hourly::schedule::checks::resource_tests::an_independent_resource_starts_beside_real_compilation
    hourly::schedule::checks::resource_tests::simulator_capacity_and_shared_readers_use_named_resources
    hourly::schedule::checks::tests::quiet_rows_exclude_every_other_job
    hourly::schedule::checks::warm_tests::warm_builds_precede_checks_and_a_failed_warm_build_does_not_stop_them

test result: FAILED. 4 passed; 9 failed; 0 ignored; 0 measured; 497 filtered out; finished in 5.55s

error: test failed, to rerun pass `-p exact-loop --lib`
```

* An early Wasm probe used --emit-abi and then an unprefixed export.
  The diagnostics were `wasm32 builds produce a Wasm module, not native artifacts`
  and `symbol exported via --export not found: lo_schedule_probes`.
  Building with -o uses the normal laser_ prefixed exports.
* The first mixed-resource benchmark selected no candidate and exited
  with `assertion left != right failed`, both values 4294967295. Four
  active rows covered every eligible resource. Three additional distinct
  names give a feasible case with a nonempty answer. The timed check
  still requires a winner and exact agreement.
