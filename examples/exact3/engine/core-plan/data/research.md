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
