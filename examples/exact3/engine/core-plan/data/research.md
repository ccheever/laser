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

## What the broader replay caught

The first sample is preserved in oracle/sample. Start with the eight
files named in join.txt. The K mutator chose 62 sites and missed nine.
A separate sample of data.lsrk after adding the issuing source and
queue order is in issuer.tsv. It missed the resource lookup gate.

* Narrow tests had never rejected an unfinished dialog or id binding,
  a partially valid module, a resource with the wrong book query, a
  commit with only one enabling flag, or a guard's bad resource span.
  The reports omit a column offset. The ten explicit regressions in
  oracle/regress.py cover every possible occurrence on those six
  original lines. The module prefix mutation also triggers a bounds
  trap on a short package. The unchanged implementation must complete
  the same test on every arm.
* The owner originally failed to test refusal with an already live
  prefix. A second native build caps writes at 16 bytes. The original
  miss changed the live count even on a failed append. All six owner
  faults now fail. The portable test also fills the spare slot after
  refusal, catching the version that always pushes. Testing arithmetic
  at the upper sentinel needed its own pure capacity predicate. This
  makes the difference between the last valid count and the sentinel
  observable without a multi-gigabyte allocation.
* The issuer sample missed an unconditional aggregate where data,
  state or a valid index was absent. The book test now enumerates the
  eight flag combinations. The basis test checks all three sections
  of the ordered snapshot, insufficient capacity and invalid flags.

The main differential entry uses nine single source substitutions
and eleven replicated regression cases including the later lookup gate. The kmutate runs in
oracle/mutations are separate samples and can hit the same sites.
These counts cannot be added to infer independent branch coverage.
The samples are small. They do not prove the absence of other misses.

## Integration method and limits

The overlay starts from the pinned sources, replaces selected bodies
and adds generated bindings in a disposable Cargo workspace. Production
K compiles without an Exact3 tree. Reference vectors use five additional
test probes in a separate copy with unchanged Rust function bodies.
The stock and adapted integrations both run the original test files.
The first adapter build used an Option method directly on MountedState
at terminal_reload.rs lines 215 and 228. Its diagnostic was

```
error[E0599]: no method named `is_some` found for struct `state::MountedState<SELECT>` in the current scope
```

Borrowing the optional state with as_ref fixed both sites. The first
successful build matched stock including its failing census. A later
45-batch runner was stopped before its adapted phase to incorporate
new issuer and basis code. The replacement run exercises those calls
plus boot guard effects, admission and landing recognition.

The adapter materializes region and type descriptors and can rebuild
them per call. It has Rust-owned allocations and more work than a
final loan-based binding. The journal and the portable sort have
quadratic worst-case insertion time. No comparison with optimized
whole-session Rust follows from the address microbenchmark. The only
shared code projected into the standalone build is base UTF-8,
location's byte helpers and the lead's RunLink interface. There is
no platform math call or alternative implementation of libm here.
The queue probe supplies fixture-specific provider responses and
credit. Landing lengths come from real decodes but K sees identity
facts. URL cases exercise construction after target lookup. The
cross-build evidence applies only to these projections.

## Final evidence

The eight final K files refused every sampled fault in their per-file
reruns. The data-only rerun explicitly refused the unconditional
lookup captured in issuer.tsv. The verified production source has
245/379 Lean approvals and 134 retained checks on both targets. The
wasm test build has 1,770/1,918 approvals. Both native owner variants
built with Lean. Their build messages did not give a separate count.

The final paired run used identical K and adapter sources to the
last differential pass. After the run started I added the resource
gate assertions and then included that mutation in the replay of
earlier misses. I reran the differential command in a separate
scratch copy and retained its rung 1 and 2 entries alongside the
paired run's rung 3 entries. I checked the two runs' source files,
version pins, vector totals and command lists before combining them.
The two actual census files compare equal. See REPORT.md for failure
output and test counts. No reference ledger or test was patched.
