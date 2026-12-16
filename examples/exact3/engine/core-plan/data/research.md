# Session data experiment

## Mutation cell baseline

Workload defined in oracle/cells.rs before measuring. Time one million
addresses per arm in nanoseconds, alternating order, nine pairs. Require
the same checksum. The Rust comparator is the unchanged private function
from data.rs compiled with rustc -O. K includes the generated ABI call.
The first 220 addresses use the two table sizes in data_work_tests.rs
as both base and count. They exercise address calculation in isolation.
All nine replay batches passed. A three-cell stride failed every batch.
Neither arm allocates in the loop. baseline.json records combined process
peak RSS and raw samples. Both sample ranges vary widely on the shared
host. No speed or memory parity conclusion. The session integration
remains outstanding.

## Scheduling and graph operations

The queue fixture in state/door_tests.rs distinguishes a continuation
that failed to open from a refusal after the ticket was consumed.
The former is rearmed at its original deadline. The latter can publish
an empty settlement and report the original error. K sorts and removes
duplicate writes only after a nonempty follow-up. It filters preimages
after the last turn. The adapter still owns the backing for value loans.
The three-build checks cover first-write lookup, compaction, firing
boundaries, raw total ordering and all settlement outcomes.

## Type, list and guard operations

Terminal types use a 65-frame stack instead of recursion. The three
fixed arrays occupy 780 bytes before compiler padding. The adapter
interns field names across both plans. The region walk bounds ancestor
traversal by the number of regions. Landing tests distinguish allocation
identity from equality. Guard redirects borrow UTF-8 text from base
snapshot 007 and escape individual bytes with the location provider.
No changes to the shared declarations. The owner join uses the lead's
existing location and base declarations. The group build projects
the same definitions from unchanged local copies. The first expanded
replay had eight private tests and nine address batches. This is
insufficient evidence for whole-file equivalence.

## Differential results before integration

The reference runner adds tests only in a disposable copy. It runs five
probes with one test thread to preserve vector order. The 621 lines
include one type table. The remaining 620 carry results. The 16 queue
cases include the 12 authored cutoffs and four successful drains.
The probe supplies the fixture's provider actions and budget. Rust
writes the mutation slot even on a refused continuation. A successful
continuation adds the user slot in sorted order. A denied initial
settlement leaves the old time. Depth 64 passed and 65 failed. The 120
redirect cases include Unicode, duplicate fragments, existing query
strings and self redirects. The landing cases use two list layouts
and three lengths. This does not harvest every crate fixture.

All 37 test batches passed on the three native arms and wasm32.
The five seeded changes failed 11, 3, 1, 1 and 1 batches respectively.
The stock census failed at line 1. The wider sweep and paired adapter
run are separate checks. No test-file ownership is claimed.

## Allocation and traversal

The scheduled overlay now creates a native CpDataJournal. Two K arenas
hold the first occurrence of each slot and the live write prefix.
The Rust provider retains cloned Values for the first occurrence, calls
the session, and compares the final values. The owner test checks
two live journals, repeated captures, order, teardown and reuse. A
portable test exhausts both arenas and reads the last accepted prefix.
The separate owner build uses the same journal helpers. Rebuilding
the generated owner ABI matters because the owner and standalone
bindings expose different entry points.

The guard cursor orders active and background visits, bounds hops,
requests replacement with open fallback, records background holds,
truncates forbidden visits and resets a forbidden root. Effect loans
carry no Rust pointers. The caller retains a cloned router until K
returns its final verdict. The new tests exercise a failed replacement,
a redirect chain at the hop limit, reset, hold and a stale completion.
The earlier private tests missed incomplete modal descriptors. The
first mutation sample also exposed missing module and book gates.
