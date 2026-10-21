# SQLite-like page-store experiment

Date: 2026-10-21. Owner: Codex, requested by ccheever.
Proposal: [LLP 0001.009 §3](../../llp/0001.009-sqlite-and-embedded-databases.rfc.md#3-first-experiment-and-acceptance-criteria).

This plan precedes implementation measurements. The user authorized running
the proposed experiment, including on the Hetzners. Its source, runners, and
retained evidence implement that request; they add no repository gate, compiler,
production database, or implementation-language decision.

## Bound and questions

Build one native, single-writer transactional integer key/value page store:
512-byte pages, a three-slot cache smaller than the fixture, a bounded two-level
B+tree with a real leaf split, a retained logical cursor, and a rollback journal.
Exercise begin, insert, lookup/scan, commit, rollback, close, and reopen. Use
explicit capacity errors at the tree's bound. A complete before-image journal
is acceptable in this first bounded protocol; count its copying and I/O rather
than presenting it as an optimized SQLite pager. SQL, WAL, multiple processes
writing concurrently, SQLite file compatibility, and arbitrary-depth trees
are outside this experiment.

Compare callback and scoped-aggregate lending over the same native algorithm
and reservation rules, with a direct native control. This is a test of API
shape and explicit checks. C++ does not enforce Laser's proposed escape rules;
the result cannot establish Laser safety, ergonomics, or compiled performance.
Use an independent Python byte reader and SQLite for overlapping logical
transaction behavior. Neither oracle shares the native decoder or tree code.

## Acceptance fixed before measurement

1. **Page access:** actual eviction and parent/child splitting must occur.
   Disjoint reservation succeeds; duplicate mutable access and reentry fail
   before views are exposed; failed acquisition releases prior reservations.
   Test slot incarnation reuse, cursor invalidation/re-seek, and refused close
   without losing the resource. Access shape adds zero page-payload copies.
   Journal, codec, and cache-transfer copies are counted separately.
2. **Failures:** enumerate all allocation and I/O boundaries reached by the
   finite successful fixtures, and inject each once and persistently. Include
   initialization, transaction, and recovery paths; record denominators and
   unreachable paths. Expected errors return without aborting, leaking pins,
   or falsely acknowledging commit. Recovery may refuse while resources remain
   unavailable, then succeeds when failures clear. Explicit allocator counters
   cover the store, not the host, C++ runtime, or tracing infrastructure.
3. **Durability:** use the actual pager's ordered I/O trace with an independent
   volatile/durable byte model. Per-file successful sync persists preceding
   writes; unsynced bytes may be lost, retained, or torn under named schedules.
   Recover complete old or new transactions after interruption; a durable
   commit acknowledgement requires the new transaction. Include failures
   after sync effects, and interruption during recovery. Process termination
   retains the kernel's cache and is separate evidence from power-image tests.
4. **Malformed inputs and embedding:** independently mutate lengths, page
   headers, counts, child references, and capacities. Reject bounded malformed
   input without unsafe access. A separately compiled C caller exercises the
   exported ownership, callback, reentry, and close contract. Run native
   correctness cases under address and undefined-behavior sanitizers.
5. **Instrument validation:** deliberately break durability ordering and access
   validation. Require the independent checks to detect each named defect.
   Record the counterexample and distinguish a mutant's expected failure from
   a candidate failure. Do not change the oracle merely to make a run pass.

Exact fixture seeds, command interfaces, binary format, and crash schedules are
specified in the native/oracle READMEs before the measured campaign. Preserve
any repairs or scope changes with their reasons in the report. A finite corpus
is evidence, never a proof or a qualification of a physical device.

## Measurements and comparison

Correctness gates precede timing. Run matched optimized native binaries on one
host, with identical cache capacity, bytes, validation, journal, and durability
policy. Use five repetitions and report medians and ranges. The exploratory
access-shape budget is at most 1.25 times the direct control's median latency,
with identical logical results and no access-induced page copies. A missed
budget is a finding, not permission to widen it. Timing on the shared host may
be inconclusive; do not infer a Laser speedup or compare SQLite's production
engine throughput to this small tree.

Record operation latency, retained/peak application allocation bytes, allocation
count, copies, cache lookups/evictions, sync calls, executable size, compile time,
maximum RSS where available, and repair effort. Keep application accounting
distinct from process RSS and instrumentation. Native raw-pointer operations
are an explicit trusted implementation surface, not proof of a small Laser
unsafe core.

## Execution and evidence

Use `expo-build-1000` (`expose-builder-pixel`) under its existing warm parent
`/home/ccheever/projects/fire-experiments/lanes/`, in a task-specific directory.
Preflight on 2026-10-21 around 07:08 UTC found 96 logical CPUs, about 235 GiB
available memory, 49 GiB free disk, and load 9.33. Other jobs are running; use
one compilation and one measured process at a time. Do not install packages,
clone a repository, alter services, or touch another lane. A secondary host
probe failed host-key verification; no host-key policy was weakened.

Retain source hashes before and after, commands, PIDs, exit codes, toolchain and
filesystem details, initial bytes, seeds, schedules, JSON observations, and logs.
All subprocesses have bounded waits and recorded PIDs. Review the same frozen
source/evidence packet independently with Sol and Grok, without exposing one
review to the other. Investigate findings and preserve the actual responses.
Update the covering Draft RFC and integration links with results and limits,
then run the existing `npm run check`. No Draft becomes accepted by this run.

## Review-driven coverage expansion

After the second measured run, independent review exposed a missing public-API
sequence: explicit rollback could report failure after restoring durable bytes,
then allow stale dirty cache pages to be committed. The original three fault
phases did not exercise this continuation. The next run adds explicit rollback
to baseline, every-site fault injection, crash replay, and process-kill coverage,
and adds a same-connection C regression across all five rollback I/O boundaries.
The same regression is run against the retained old and repaired cores. A failed
rollback must block ordinary use until retry succeeds, and rollback recovery
must yield the old state. This expands coverage without relaxing prior checks
or the timing budget; earlier plans, sources, and results remain in raw archives.
