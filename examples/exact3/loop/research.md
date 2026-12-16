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

## Mutation follow-up

With the extra probes and explicit range check, the second run reported
`308 seeded, 303 refused, 0 timed out, 5 SURVIVED`. One deletion replaced
the final publisher byte comparison with true. The corpus distinguished
different-length names and repeated identical names but missed two
different names of the same length. The new Rust case gives publishers
blue, blue2 and lime, with a reader requesting all three in that order.
There is a separate explicit mutation for the equality check.

The [survivor register](mutation-survivors.tsv) distinguishes changes to
private capacity and redundant strictness from changes to the chosen
row, resource decisions, output bytes or refusal. The short-loan checks
call the Wasm ABI directly. The public precondition must fail before any
write on a too-small fixed result. The variable-length edge list instead
has a recoverable capacity status, verified on a one-short loan.

The [final sweep](oracle/kmutate.tsv) exited 1 with the following output.
The four listed changes are equivalent for the reasons in the register.
None of the original name comparison faults remains.

```
kmutate: schedule/admission.lsrk: 308 seeded, 304 refused, 0 timed out, 4 SURVIVED
  SURVIVED schedule/admission.lsrk:115  `1` -> `2`   var limit: FixedArray[u64, 1]=fixed_new()
  SURVIVED schedule/admission.lsrk:144  `>` -> `>=`   if left.publishes!=right.publishes: return left.publishes>right.publishes
  SURVIVED schedule/admission.lsrk:145  `>` -> `>=`   if left.seconds_bits!=right.seconds_bits: return lo_schedule_rank(left.seconds_bits)>lo_schedule_rank(right.se
  SURVIVED schedule/admission.lsrk:146  `<` -> `<=`   return a<b
```

## Baseline for a mixed-resource admission scan

[Raw samples](oracle/bench.csv) come from `bash check.sh bench`. One
optimized executable runs [the driver](oracle/bench.rs) with the pinned
schedule.rs unchanged and calls the Lean-checked native release through
the generated ABI. The input is 32 jobs, 4 active, 28 pending, 10 resource
names and 28 visits. This tests selection and charge with no rejected
probes. Winner and progress must agree before timing and each arm must
produce the same checksum. There is one warm-up and 11 measured pairs of
4,000 scans. Each pair brackets prepared and repacked K with two Rust
runs and alternates their order.

| Path | Median ns per scan | Median paired time / Rust | Range of paired ratios | Heap requests per scan | Bytes requested per scan |
|---|---:|---:|---:|---:|---:|
| Rust | 1,116 | 1.00 | 1.00–1.00 | 0 | 0 |
| Rust repeat | 1,115 | 1.00 | 0.60–2.08 | unrecorded | unrecorded |
| K with prepared input | 2,832 | 2.57 | 2.44–3.18 | 0 | 0 |
| Rust projection and K | 4,449 | 3.99 | 3.94–6.17 | 20 | 7,050 |

Ratios use each sample's own Rust denominator. Ranges show observed
variation on a shared machine. All 11 K measurements took longer than
their Rust controls. The prepared K time includes the ABI and a scan of
nine-word job projections with name spans. The last row also copies
the strings, packs rows and narrows indices. It excludes adapter logging,
external callbacks, worker threads and the rest of the hourly run.
The counting allocator records Rust heap requests and K certifies no
allocation in the scan. Stack, peak RSS and retained capacity were not
measured. There is no parity claim. Retain the Rust implementation.

The record import worked on both targets. Storing Slice[u8] directly in
a record gave LSR1001 and the callback probe gave LSR0101 and LSR0102.
The operation only needs a count and a possible first denial. A credit
parameter and temporary projections suffice. Reusing the prepared packet
in dispatch is worth testing before any language change. The measurement
does not isolate a compiler cost or support a language change on its own.

A narrower follow-up to WORKAROUNDS 18 tested the bindings directly.
A read-only `Slice[LoEntry]` failed with LSR0102. The diagnostic suggested
`SlabView[LoEntry]` or an editable slice and both compiled. An indexed
read from `SlabView[LoJob]` with the actual frozen import produced a Rust
`&[LoJob]` binding and one Lean approval. This offers an alternative to
the word array. It still needs separate storage for variable-length names.
The tested port retains the agreed word format for all three runners.

## Differential and integration results

The [group evidence](evidence.json) covers the pinned code on Linux-6.8.0-149-generic-x86_64-with-glibc2.39.
Both release targets passed Lean with 77 approved and 40 residual sites
each. The test filters selected 13 original cases and all passed before
instrumentation. The capture workspace passed 15 tests, including the
boundary generator and independent re-evaluation of every saved answer.

The combined 978 stored and 978 fresh observations reduced to 775
distinct cases. There were 724 scans, 36 resource projections,
14 publisher lists and one defaults projection. The optimized,
sanitized and Pilot arms each passed 78 batches. Wasm matched all
1956 observations with repetitions intact. Counts vary with worker
interleavings. The seeded native comparison passed 1,000,000 iterations
across six entry points. All 25 named Wasm faults compiled and then
failed a comparison. The check validates the separately saved sweep
against the source lines and reasons. Run kmutate to repeat that sweep.

The adapter passed all 13 assigned tests with unchanged test files, the
two adjacent replay cases and the contract test. All six early returns
failed the contract. The original cases and their workers made 503
selection and 44 publication calls. Only 10 of the original case
names appear with calls. The panicking worker fixture uses an unnamed
thread and the trace cannot associate each worker with its parent.
The missing processor query and old browser record exercise dispatch
without entering the scheduler. Both test rows stay at zero.

The other 15 groups own 104 paths. Cargo metadata lists no dependent of
exact-loop at this pin. The checks cover the lead group and give no
crate-wide rung 3 evidence. Independent review remains with the coordinator.

## Joining landed groups

All 89 frozen rows with 503 fields passed a cross-file identity test.
The generator gives each field a different value within its row. The
consumer constructs the row, the provider accepts and returns it, and
the consumer compares each field. Both use the same declaration-only
sibling. The same test ran on native O3, sanitizers, Pilot and compiled
Wasm. The first combined build had 78 approvals and 40 residual sites
per target including the scheduler, and its Wasm exports replayed 978
stored observations. A test import without a call failed with LSR0202.
The combined harness now passes a LoSpan through each real module and
checks the return. The result verifies module linkage and record layout.
Each group still needs its own behavior checks and full integration.

Public functions can import plain records directly. Private functions
and constants cannot be imported into a separate module. The minimal
probes gave LSR0203 plus LSR0102 at the use. Keep a group's private
fragments together. No frozen declaration was moved, renamed or changed.

## Catalog queries in the joined graph

The lead claimed units in 504c96560 before implementation. This adds
nine portable queries, three partial files and no complete file. See
[unit findings](units/research.md) for differential results and baseline
failures. The group has two stock failures in the indexed workspace.
Only the named passing inputs are used for the query adapter claim. The
first joined build of schedule and units had 122 approvals and 53 residual
sites on each target. Its Wasm replay covered both groups' frozen inputs.
The root coverage file remains specific to schedule. The other ten
lead-owned rows are in [units/coverage.csv](units/coverage.csv).

## Integration on compiler update 4

The merge at 2cd2451f3 brought in the first published Loop group rows
and a newer piece-table. The comparison correctly stopped at
`AssertionError: vendor/piece_table/api.lsrk`. The two differing files
were api.lsrk and parse.lsrk. I copied the published K files unchanged
and retained the byte check. Base 006 was already current. No other
group directory or type change request had arrived. The check now
compares replay field counts explicitly for Python 3.9 and turns off
release Cargo LTO for the portable integration build.

The complete check on the new compiler passed both group drivers,
including 779 distinct scheduler cases in 78 batches, 1,952 Wasm
observations, 4,899 unit cases and both release comparisons. The joined
native and Wasm targets each retained 122 approvals and 53 residual
sites. No approval was lost. Standalone scheduler and query builds also
kept their previous counts. The joined binary replayed 978 scheduler
observations and 4,897 unit observations. The per-group timings and
original broad mutation sweeps above predate update 4. Both groups ran
their named faults again with the new compiler.

The old workaround for typed row slices changed. The previously rejected
local Slice[LoEntry] now builds. Imported LoJob fails as either a Slice
or SlabView with LSR1003. A one-field imported row reproduces it. All 89
record parameters and results still succeed. Keep the existing projections.

## Stock fixture volume

After merging 3b5476346, the unmodified scheduler suite stopped at
hourly/schedule_tests.rs:127 in the case
real_shell_resources_quiet_failure_and_tree_writes_use_the_same_runner.
Its second run dispatches through the normal free-space check.
This occurred before the adapter or replay. The relevant output was

```
called `Result::unwrap()` on an `Err` value: "hourly-disk-space: 29463003136 bytes available on the volume for target/hourly. To dispatch, free disk space until 34359738368 bytes are available and retry scripts/hourly."
test result: FAILED. 12 passed; 1 failed; 0 ignored; 0 measured; 495 filtered out; finished in 21.23s
```

LOOP_FIXTURE_DIR allows the temporary test repositories to use the
larger local volume. The disk test and the fixture are unchanged.

The rerun with the alternate fixture directory passed all 13 stock cases,
15 capture cases and the adapter checks. It exercised 771 distinct
scheduler observations in 78 batches per arm and 1,956 calls in Wasm.
The units replay passed 228 batches per arm. See units/research.md for
its scope. The joined builds now include Active and report 164 approvals
and 161 remaining sites on each target. The same Wasm module replayed
978 scheduler calls, 4,897 unit queries and 828 price events, plus all
503 fields across 89 records. No other group directories or requests had
landed as of 3b5476346.

## Joined ranking and package queries

The 14:55 UTC fetch returned 3b5476346 again. No additional group
directories or notes appeared. The complete check at ecb4da07f passed
with 204 approvals and 220 residual sites per joined target. Its Wasm
module replayed 978 scheduler observations, 4,897 unit queries, 836 price
events, 71 ranking calls and 185 dependency queries alongside all 503
field checks. Schedule had 776 distinct answers in 78 batches and the
units suite passed 466 batches in each arm. The coverage snapshot in
this run preceded the final budget mutation sweep at 30bc1f244.

## Joined trigger paths

The 15:14 UTC merge again reported 3b5476346. The full check at
999c7dd05 passed 77 scheduler batches and 756 unit batches per arm,
then 89 records with 503 fields in the joined graph. Both joined
targets reported 317 approvals and 323 residual sites. Wasm replayed
the 20 frozen trigger runs alongside scheduler calls, unit queries,
price events, ranking calls and package queries. The combined evidence
now includes both refusals of the exact trigger case with one K call
bypassed at a time. Six rows cover 2,113 Rust lines at rung 2. Seven
rows remain at zero. The other writers have no coverage table here yet.

## One native adapter run

The joined compiler emits a separate binding module for each member.
Use abi/schedule.rs and abi/units.rs from that build. The scheduler
installer links the single combined archive under its expected name.
The units installer adds no second link. A cold trial passed all 16
original tests and two contracts in a single process. The trace counted
508 next calls and 45 dependency lookups including the contract.
Turning off next_counted failed the scheduler contract. Turning off
trigger_step failed the original dead-trigger test. The complete root
command now repeats this after both group checks and the Wasm replay.
It still covers a subset of the crate. There is no dependent claim.

## Process policy in the joined library

The merge of 49a000de2 brought in the first process slice. On compiler
9d7587d8 the three-group probe built both targets with 429 Lean approvals
and 393 residual sites apiece. All three K modes passed the record probe
for 89 types and 503 fields. Each group returned the loaned LoSpan.
The joined Wasm module matched the 265 original process vectors for
environment keys, stop classes and UTF-8 suffix boundaries. The same
build passed 978 scheduler calls, 4,897 unit queries, 836 budget events,
71 ranking calls, 185 dependency traversals, 20 trigger runs, 274
resource checks and 1,065 argument lists. The standalone probe skips
the Rust overlays. The root check also builds and runs those overlays.

## Joined replay of package ownership and registry selection

The 15:54 UTC merge on December 15 retained 49a000de2. For overlapping
runs use an isolated copy of the input tree for the new check. The copy
here included the lookup and registry changes through efceb2ede. All
163 input files matched the committed tree before collecting evidence.
The three-group graph had 444 approvals and 412 residual sites on each
target. Its Wasm replay added 486 directory and file queries. The process
check reproduced all 265 answers on Linux and detected all three named
changes. Its 12 replay batches passed in each mode. The scheduler ran
78 batches per arm on 776 distinct inputs, with 1,955 Wasm observations
including repetitions. Interleavings vary between runs.

The native graph passed 16 original cases plus two contracts, with 506
admission and 45 dependency calls. Both bypasses failed their intended
tests. The group run passed 1,127 batches per mode and the separate
registry selection test. Disabling price events failed the latter case.
No dependent exists at the pin. The two stock failures recorded in
units/oracle/stock-failures.log still prevent any clean suite claim.

## Workspace pricing in the joined graph

The 16:13 UTC merge retained 49a000de2. The complete run for
883302ab8 matched all 172 input files before evidence collection.
The three-group builds had 451 approvals and 449 residual sites on
each target. The joined Wasm graph added 99 workspace pricing calls.
The scheduler passed 78 batches per mode on 776 distinct calls and
1,954 Wasm observations. Units passed 1,227 batches per mode, the
million generated catalogs, seven original cases, one contract and
the separate registry test. All 24 contract bypasses failed.

The joined native library ran 16 original cases and two contracts,
recording 505 selections and 45 dependency calls. Both joined
bypasses failed the intended tests. These are overlapping suites.
Process replay still runs independently and in the joined Wasm graph.

## Process service integration

The 16:33 UTC merge of 74a884c05 brought in command execution,
configuration, cleanup and lease support. The first combined build
exited 2 with this diagnostic.

```
process.lsrk: K line 3: shared type `base_Decimal` conflicts with a declaration in fields.lsrk
```

Staging a single copy of fields, number and text fixed the conflict.
Both groups now import the same records. The standalone nested_
library joins its own dependencies in the process group's order.
The main archive and Wasm build each reported 1,604 approvals and
1,403 residual sites on the command and margin sources. The nested
reader reported 1,578 and 1,224. Digest reported 142 and 17. The
process group's native fixture linked all three archives. It changed
and restored an included file and verified the digest followed both
changes. It also checked the four Rust channel vectors.

The follow-up build probe included the game step, ordered refusals
and a candidate row selector. It matched 278 process policy and PID
answers and 17 additional text calls through Wasm. The latter cover
malformed UTF-8 conversion, shell arguments, capture results and
I/O messages. These probes exclude the full group adapters. The
group's own Darwin run still reports a wide ps assertion in both
the stock and adapted suites. Keep that evidence separate from Linux.

## Linux joined run at a6d45619e

The full check passed with the process services, unit commands and
margins. The capture matched 248 input files at that revision. All
89 records and 503 fields passed, as did the three include traversals
and the 278 process policy and 17 process text calls in Wasm. Linux
passed 13 process originals in each of stock and adapted form, 38
replay batches per mode and the 14 mutation controls.

Scheduling passed 78 batches per mode with 774 distinct observations
and 1,956 Wasm calls. Units passed 1,293 batches per mode. The joined
native overlay passed 16 original cases and two contracts. It recorded
507 scheduler selections and 45 dependency lookups. Both bypasses
failed their intended cases. These counts overlap the standalone
checks. The later game step, ordered refusal and route changes have
separate unit evidence.

## Linux joined run at 5fe8d5e08

All 266 source and test inputs matched the staged revision. Game step
and ordered refusal replay passed through both the separate group and
the combined Wasm module. The latter compared another 237 steps and
222 lists. The native and Wasm builds each reported 1,655 approvals
and 1,426 residual sites. Scheduling passed 78 batches per mode with
778 distinct inputs and 1,956 Wasm calls. Units passed 1,332 batches
per mode. The joined adapter passed 16 original cases and two contracts,
including 506 scheduler calls and 45 dependency lookups. Both bypasses
failed the intended tests. This run predates the 17:11 UTC integration
of the larger process buffers and the new typed piece-table source.

## Process growth and the typed reader

The 17:11 UTC merge of 0b618a2e6 added the typed piece-table source
and updated api, parse and tests. The lead copied all twelve top-level
K files unchanged and checked their set against the original. The
piece-table TOML reader matches the vendored base 006 copy.

The joined build probe on the sources of 9f6d1a963 passed all five
include traversals, including 1,100 aliases that force growth. Native
and Wasm each reported 1,827 approvals and 1,632 residual sites. Wasm
also matched 71 covered paths, 300 chains and 425 workspace inputs.
This probe builds the common graph without running the group suites.
The unit group independently exercised its own overlays. Its evidence
and mutation history are in units/research.md.

## Change to compiler 91ed8193

The running check at f9f156fc9 straddled the compiler update. Its
Linux process step reported 13 originals passing in both stock and
adapter, 49 replay batches per mode, 17 mutation refusals and 22
bypass refusals. Discard its build totals for pin-specific evidence.

Two new unit checks and the previous unit source all failed during
the transition with the following leading diagnostic.

```
Lean certify gate failed on `number` (237 residual site(s)): base_scale10 (function 2) failed Lean cutpoint check
```

On the new compiler and checker a clean cache built the extended unit
graph unchanged in both native and Wasm form. The new whole check uses
the updated pin. No vendored code has changed for this issue.

## Full Linux run with compiler 91ed8193

The combined check at 0b75b3ad1 passed. All 322 inputs matched the
staged revision. Scheduling passed 78 batches per mode with 775
distinct observations and 1,954 Wasm calls. Units passed 1,391 batches
per mode and a million native comparisons per operation. Process passed
49 batches per mode, 17 targeted mutations, 22 bypasses and the 13
stock and adapter cases on Linux. The recorded Darwin failure stands.

The joint archive passed 17 originals and two contracts. It recorded
506 scheduler selections and 45 dependency lookups. Each of the two
bypasses failed its selected case. All 89 shared records and 503 fields
still worked across modules. The service link passed the five include
traversals and four channel fixtures.

On this graph the compiler moved seven sites from residual to approved
on each target compared with the earlier build probe. Both now show
1,834 approved and 1,625 residual. The unit library alone reports 773
and 750. The scheduler alone reports 77 and 40. These figures overlap.
The numeric checks left at run time are still enabled.

## Repeat on 0a045889d

The next Linux run passed on 91ed8193. The 322 inputs matched the
revision before the path index landed. The scheduler captured 773
distinct observations and matched 1,955 Wasm calls. The number of
live calls can vary with worker scheduling. The 78 scheduler, 49
process and 1,391 unit replay batches passed in each mode. The joined
adapter passed the same 17 originals and two contracts, with 506
selection and 45 dependency calls. Both bypasses failed as expected.
The build totals were unchanged. The five includes and four channel
probes passed again. The 17:57 UTC merge of 513a16a27 now includes
the compiler pin and brought no additional Loop or vendor changes.

## Joining catalog workspace discovery to process

The workspace fragment now imports lo_process_reason from the
production process module. No shared layout changed. With the new
copy pricing, diagnostic ordering and timing file scanner, the
combined library built on 91ed8193 for both targets. Each reported
2,094 approved and 1,998 residual sites. All 89 records and 503
fields passed. The nested service link passed five include traversals
and four channel cases. The new Wasm entries agreed on 574 timing
checks, 324 workspace transcripts, 132 sorts and 216 copy walks.

That probe skipped the separate group checks and the combined Rust
adapter. The larger unit run is in progress. Both evidence files
retain the previous run's input digests. Reader and census coverage
await the live replay. See units/research.md for the standalone
comparisons, the missed cases and the four separate timeout retries.

## Price events in the combined library

The full Linux check on 111bd8f6a passed with compiler 91ed8193.
The evidence copy matched 344 tracked files by Git object ID before
publication. Native and Wasm each had 1,914 approved and 1,778 residual
sites. Each K mode passed 78 scheduler, 49 process and 1,449 unit
batches. There were 777 distinct scheduler inputs and 1,954 Wasm calls.
The common module replayed 256 path index cases and 193 event traces.
All 89 records and 503 fields passed. A joint adapter passed 17 original
cases and two contracts. It made 507 selection calls and 45 dependency
queries. Both bypasses failed their controls. The five process service
walks included a chain of 1,100 aliases.

This checkpoint predates workspace discovery and copied declarations.
The first standalone replay of those changes reached the Wasm lookup
timeout recorded in units/research.md. The compact lookup trial passed
on its own. Coverage remains unchanged until the expanded group passes.

## Vendored TOML reader

vendor/toml holds reader, position, diagnostic, render, projection and
map from examples/exact3/base/toml at c0653f73d unchanged (see
vendor/toml/SOURCE). units/decode.lsrk uses schema 4 for Unit. These
are not part of snapshot 006, whose 13-word reader under
vendor/base/toml stays with the process services archive. The two
layouts never share a module. Replace with the snapshot that
publishes the 16-word reader when it lands.

## Unit declarations, validation and selection in K

On compiler 335a4d45 the units group moved the remaining Rust bodies of
unit loading into K, apart from file IO. lo_units_decode replaces
parse_unit through the vendored TOML reader and projection. Unit
validation, settings, pooled limits, the budget path projection,
undeclared-path classification and selection each have their own K
entry and LOOP_UNIT_BYPASS control. The Rust adapter now only lists and
reads table files, interns the catalog and computes artifact keys. See
units/README.md for the interfaces and units/research.md for the
evidence.

Two kinds of evidence changed the code this session:

* Mutation ledgers. Retesting each survivor against the harness showed
  four gaps: unknown message codes, subjects that are not UTF-8, a
  dotted timing path, and an owner-less match on an empty package. New
  Rust rows and replay checks close them. The decode sweep showed that
  a generous dst precheck hid every capacity guard. The replay now
  searches the least loan of each kind for every row.
* A native differential test of one million mutated declarations. It
  found that the vendored projection accepted `platform.linux = "p"`
  and located an unknown variant given as a table at its value.
  decode.lsrk now matches serde on both. It also found that the
  vendored reader converts numbers while reading, while toml 1.x
  converts them lazily. That is reported against base/toml in
  BLOCKERS.md, and its 172 refusals are counted apart from passes.

All 107 pinned files now have a coverage row. The lead's ledger holds
untouched rows for the 89 files of groups that have not started.

## Moving the seams between groups into K

Compiler 335a4d45 lets a `pub record` cross files, lets a pub function
take `edit` parameters with `requires` across files, and lets a
sibling borrow an arena within one invocation. SEAMS.tsv lists the 16
places where a group's work still crossed through Rust, by the Rust
lines waiting on each.

The largest seam, the unit catalog (3,163 waiting lines), is published
as shared/unit_catalog.lsrk. It has three records (unit, package, copy),
create, find and edit functions, and a word projection that the host
keeps between calls. The units group adopted it first: units/report.lsrk
loads the catalog and replaces all of Units::budget_report_for, which
completes budget.rs (320 lines). The same step closes the
BudgetDistribution seam, because K now assembles the distribution
itself. The named timing controls (1,728 waiting lines once
receipt.rs is counted) are published as shared/unit_controls.lsrk,
with the exact change each consumer needs in LEAD-NOTES.md. EXPORTS.md
fixes both contracts. NEEDS.md lists the types that other crates own.

What the published modules cost and found:

* A failed `requires` traps natively but makes a wasm32 export return
  status 4 without writing its result. The earlier replays ignored the
  export status. The catalog and report replays now assert it.
* `arena_new(n)` is a byte budget. Rows of the catalog take 208, 28,
  40 and 8 bytes. A push into `arena_new(0)` cannot fail, so every
  storage-failure branch survived mutation until the tests used
  budgeted arenas. The catalog sweep went from 48 survivors to 5.
* An arena cannot be lent as a slice, so the host keeps words and every
  call reloads them. For the catalog this is one validated copy per
  report. BLOCKERS.md asks for `Arena.as_slice`.
* The catalog limits (65,535 units, packages and copies; 1,048,575
  labels and numbers) keep every offset in u32 and let the replay load a
  catalog at each exact limit on wasm32. The pinned tables hold 786 unit
  files.

### Controls, the table load and compiler 3214567e

The controls sweep ran on compiler 3214567e: 388 seeded faults,
342 refused, 4 endless loops (timeouts) and 42 survivors. The
survivors showed four gaps in the tests: no map at the 65,535 row or
unit limit, no storage failure past unit 63, no row whose hit span
runs past the hit arena, and no read of a stored hit after `add` or
`set`. The replay now loads maps at each limit and one past it. Three
K tests build those rows by hand. All 42 survivors were retested on
the stronger check. 31 now fail. The other 11 are equivalent, or are
weaker preconditions that every caller already meets.
shared/mutation-survivors.tsv gives each reason and the command that
reproduces each refusal.

The unit table load (1,396 waiting lines) is published as
shared/unit_load.lsrk. It is the first callback seam. Rust's
toml_files and read_declarations called the file system between
decisions. In K the decisions are separate steps around two host
operations, a stat and a read. K lists the entries, checks the kinds,
keeps the TOML files, applies the unit name rule and writes each
refusal. The host only stats and reads. The wasm32 model found a bug
in the first entry list. Equal entries can be apart in byte order.
`dir/a`, `dir/a-b.toml` and `dir/a/x` give `dir/a` twice, because `-`
sorts before `/`. K now sorts and then removes duplicates. A short
list returns a length that suffices instead of the exact count. The
units adapter routes `toml_files`, the name rule and the `disappeared`
refusal through these calls. Its contract compares them with the
stock functions on the real listing and on a scratch tree with
directories, a link and missing files.

kmutate seeded all 458 possible faults of the load module: 406 were
refused, 2 never ended and 50 survived. The survivors showed five gaps:
no listing without words, no empty path at the end of the text, no
entry span outside the text for the kind checks, no root named
`.toml`, and no limit case (0xfffff paths, a 0xffff-byte name, and the
bytes beside the allowed name ranges). test_lo_load_edges and a limit
phase in shared/oracle/load.js now cover them, and 26 of the 50 fail.
The other 24 are unreachable guards, sentinels and equivalent bounds.
The first units adapter for the load never compiled. It named the K
bindings as `super::lo_port` from inside units.rs, and its dry run had
checked only the text substitution. Compiling the adapter with the
owner map found it.

Update 7 changed `laser test` to run every named file, and it reports
a file with no runnable test as an entry error while `failed` stays 0.
All four places that read the report now require exit 0, no entry
errors and one complete entry with every test passed. None of the K
test files in this crate had a `test_` function with parameters.

### The owner map

The owner map (SEAMS.tsv, 1,315 waiting lines) is published as
shared/unit_owner.lsrk. Rust kept `owner_by_directory`, a HashMap from
each package directory to its name, and walked a path's ancestors
against it. The units group already had the lookup in K
(units/lookup.lsrk), but the adapter rebuilt the K table from the Rust
HashMap on every call. K now builds the table once from the package
projection and the host only keeps its words. The projection carries
each package's name span beside its directory, so K's answer names the
owner without a host-side list. The Units adapter replaces the HashMap
field with these words, and the stock lookup is removed. Other callers
of Units::owner (receipts, the format and declared checks) need no
change. No row is freed by the map alone.

The module passes seven K tests in all three arms. The wasm32 replay
(shared/oracle/owner.js) matched an independent model of the HashMap
and the ancestor walk on 129,224 calls in dev and release, with refused
projections, tables K did not write and short tables. kmutate seeded
all 147 possible faults: 130 were refused and 17 survived. One survivor
was a gap: no span started at the very end of the text, as an empty
root directory can. A test and the replay now cover it. The other 16
are hash constants, sentinels whose changed value still marks a bad
table, and bounds of 16 GiB and 4 GiB that no target can reach. With
LOOP_UNIT_BYPASS=owner or dirs, the units contract fails, and so does
the unmodified reader test
blocking_rows_retain_their_inputs_from_the_pooled_selection. The
generated comparison of the units check asks the stock HashMap and the
published map the same 1,000,000 lookups.

### The process output table

The process output seam (SEAMS.tsv, 1,165 waiting lines in process.rs
and process_tests.rs) is published as shared/process_output.lsrk. It
uses the LoOutput record frozen in types.lsrk, unchanged. Rust's
`Output` was built in four places with its own rules: `run_until` after
wait (success only for an exit 0 without a timeout, no code on a
timeout), `command_output` (a `budget-exceeded` error becomes a
timed-out result), hourly artifacts `execute` (a fold of each test
executable into one total) and `Unit::missing_requirements` (the
message built from `tail(output.log.trim(), 2000)` of each failed
requirement). The module gives each of these one K entry over a
host-held table: six words per row and log spans over one UTF-8 byte
store.

[observed] Writing it turned up three details a port has to keep.
`str::trim` is Unicode White_Space: U+0085, U+00A0, U+1680, U+2000 to
U+200A, U+2028, U+2029, U+202F, U+205F and U+3000 besides ASCII, and not
U+FEFF, U+200B or U+001F; the replay checks this against the regular
expression engine's own `\p{White_Space}`, not against the K table.
`process::tail` counts scalars, so a 2,000-scalar tail of two-byte text
is up to 4,000 bytes. The artifacts fold adds u64 times with `+=`, which
panics in a Rust test build on overflow; the K fold refuses the overflow
and edits nothing, and the adapter can panic as the test build does.

The module passes seven K tests in native-o3, native-asan-ubsan and the
Pilot. The wasm32 replay (shared/oracle/output.js) matched the model on
206,291 calls in dev and release (20,000 rounds): 9,599 refused tables,
10,410 calls a precondition stopped, 19,509 failure texts, 5,206
written messages, 1,687 short messages left untouched and 3,576 folds
stopped by a timeout. The model decodes logs with a fatal UTF-8
decoder, so a log with a malformed sequence must be refused.

kmutate seeded 500 of 693 possible faults: 461 were refused, 9 timed
out and 30 survived. The 9 timeouts change the next-byte index of the
UTF-8 decoder, so a validation loop never ends. 25 survivors were gaps
in the first replay, which drew neither the edges of each UTF-8 length
nor most malformed forms (a follower outside 0x80 to 0xbf, overlong E0
and F0 forms, U+10FFFF), had at most four rows, and never lent words
that end inside a row. The replay now draws all of these and calls
lo_output_get, the failure query and the fold on short words; each of
the 25 is refused on retest, one mutant at a time. The other 5 are
equivalent: 127 and 128 are white space on neither branch of the
white-space test, the backward trim step starts on the first byte of a
scalar, and a private copy's precondition is already guaranteed by its
only caller. Each reason is in shared/mutation-survivors.tsv.

Units adopted it for `Unit::missing_requirements` (units/output.lsrk).
Rust still runs each requirement through the caller's closure and
returns the first error; K decides which runs failed, cuts each failure
text and writes the message. The units contract compares the K message
with the stock body over 604 fixed and seeded runs. With
LOOP_UNIT_BYPASS=requirements the contract fails, and so does the
unmodified test
tests::followup::requirements_resolve_the_configured_executable_in_the_working_tree.
The unmodified hourly regression test
hourly_records_keep_generated_reasons_with_large_logs, which checks the
saved message of five failed 2,001-scalar requirements, passed through
K and failed under the bypass when run by hand with temporary files on
the root volume. It is not in the units check: it dispatches through
hourly, which needs 32 GiB free where its temporary files are, and the
units check keeps them on the shared build volume (8 to 28 GiB free
during this work).

The process group has its own lane, so the change for process.rs is
written in LEAD-NOTES.md (run.lsrk builds the result with
lo_output_finish, the budget stop uses lo_output_stopped, and the run
adapter reads six words instead of state slots 26 to 33). The artifacts
fold is noted there too. No row is complete from this seam alone:
process.rs also waits on the child group guards and the interrupt
registrations, the next two seams.

### Tree digests

The artifact keys seam (SEAMS.tsv: 1,122 lines of units.rs wait on it
through artifacts::identify) is published as shared/tree_digest.lsrk.
`tree::digest` writes each part as its length in eight little-endian
bytes, then its bytes, and gives the SHA-256 as 64 lower-case hex
digits. Input fingerprints, artifact keys, workspace directories and
receipt digests all use it. `tree::content_key` hashes an identity and
then, for each input name in order, the input's fingerprint. For an
absent input it hashes the digest of "absent" and the name instead. The
K module takes parts and names as span words over one text. It imports
the vendored `base_sha256` (process/vendor/base/digest.lsrk, snapshot
007) unchanged. That function takes the whole message, so the caller
lends scratch bytes and K returns the size it needs. A short scratch
leaves the hex untouched.

[observed] K refuses a message past 4 GiB, because the wasm32 ABI
passes u32 lengths. Rust has no such limit. Artifact inputs are files
in a checkout, so an adopter can treat the refusal as unreachable and
fail loudly. A Rust caller that hashes one `Sha256::digest(bytes)`
(defects.rs, checks/file_cache.rs) needs only `base_sha256` and the same
hex.

The three K tests pass in native-o3, native-asan-ubsan and the Pilot.
Their digests come from Python's hashlib. The wasm32 replay
(shared/oracle/digest.js) matched node's own SHA-256, framed as tree.rs
frames it, on 42,479 calls in dev and in release (20,000 rounds). These
included 7,404 refused spans and counts, 2,471 calls a precondition
stopped with no edit, 5,844 short scratches left untouched, 11,511
content keys and 16,716 absent inputs. Part lengths sit on the
SHA-256 block and padding edges (55, 56, 63, 64, 111, 112 and others).
Eight limit cases build messages of 0xfffffffe to 0x100000001 bytes
from overlapping spans of one 1 MiB text. Up to 0xffffffff the size is
asked for; one byte past it is refused.

kmutate seeded all 284 possible faults: 262 were refused, none timed
out and 22 survived. Ten survivors were gaps in the first replay. It
never lent a hex buffer under 64 bytes and never reached the 4 GiB
limit. The replay now does both, and each of the ten is refused on
retest, one mutant at a time. The other twelve are equivalent:

* seven weaken preconditions of two private helpers that every caller
  already meets;
* two change a guard that the next conjunct already implies;
* one is the failure branch of `base_sha256`, which cannot run with a
  32-byte destination;
* one assigns an equal value;
* one zeroes a byte that the next loop overwrites.

Each reason is in shared/mutation-survivors.tsv.

No group has adopted it yet. The change for tree.rs and its callers is
in LEAD-NOTES.md under Inventory. The units.rs row stays partial even
after that, because `artifacts::identify` also runs `git ls-files` and
resolves workspaces.

## Combined run at 853f7d5c4 (compiler 3214567e)

The full `bash check.sh` passed: exit 0 in 59 m 33 s, run from a
snapshot of 853f7d5c4 with LOOP_FIXTURE_DIR on the root volume. It is
the first complete pass since compiler 91ed8193 (evidence c06747c97).
Every `laser test` reader required exit 0, `ok`, no entry errors and
every entry complete (Update 7).

* Schedule: native and wasm32 each had 77 Lean approvals and 40
  residual sites, unchanged. Stock passed 13 of 13. The replay passed
  79 tests in each of native-o3, native-asan-ubsan and the Pilot, with
  782 distinct inputs. There were 1,954 wasm32 calls and 1,000,000
  generated inputs for each of six entries. The checks refused 25
  named mutations.
* Shared: 45 K tests in three arms across six modules (9, 10, 9, 7, 7
  and 3). The wasm32 replays made 762,825 calls in dev and in release.
  All six sweep ledgers are explained.
* Process (its own lane's check, run unchanged): 13 of 13 stock and
  adapter cases, 72 replay tests, 27 named mutations and 278 wasm32
  comparisons.
* Units: 20 adapter cases and the registry case passed. The 50
  bypasses each make the contract fail. The new `load`, `owner` and
  `requirements` bypasses also fail the unmodified reader tests and
  the followup test. Units native and wasm32 had 3,149 approvals and
  3,049 residual sites each (853 and 903 on 91ed8193).
* Joined: native and wasm32 had 4,197 approvals and 3,970 residual
  sites each (1,914 and 1,778 at c06747c97). `laser test combined.lsrk`
  passed in three arms. The records, scheduler (978), unit (4,897) and
  process (278) replays passed, as did the 30 unit table replays
  against loop.wasm. The services library had 2,064 approvals and
  1,551 residual sites, and its probe passed five traversals with
  1,100 aliases. The native adapter passed 28 cases and two contracts,
  and both its bypasses failed.

No Lean count fell. Each count that changed rose with the K added
since 91ed8193.

Three recipe faults had to be fixed before this pass (BLOCKERS.md,
"The combined check on 9ce4b0bb98"). All three were in the lead's
recipes, and none was a compiler fault.

## Joined build mode and the six-group run at 4024997e9

`bash check.sh build` builds every landed group's K as one graph, for
native and wasm32 with Lean, plus the process services archives. It
runs no test and no Rust. At 7b32edf6d it joined schedule, process,
inventory, policy, storage and units: 6,579 approvals and 6,224
residual sites on each target. It took 38 s from a clean archive with
cold caches, and 22 to 37 s warm.

The full check on 4024997e9 exited 1 after 90 m 33 s. Everything the
lead owns passed:

* schedule: 13/13 stock and 77 replay tests in three arms;
* the shared check, plus the inventory, storage and units group checks;
* the joined native and wasm32 builds (6,579/6,224), `laser test
  combined.lsrk` in three arms, and the scheduler (978), unit (4,897)
  and process (286) replays;
* the native adapter, with 28 cases.

Two group checks failed in their own files. Process's lib test does
not compile (E0503 in oracle/holder_cases.rs, 2 errors). Policy's
sweep stamp records the hash of one Laser executable. The fleet binary
has the same git and source identity but different bytes:
`AssertionError: ('core', ['LASER'])`. LEAD-NOTES.md gives each lane
the exact change. The committed evidence.json is still the passing
853f7d5c4 run.

The first attempt at 06:49 failed the stock hourly case on disk: the
root volume had fallen to 9.4 GiB. The fixtures moved to the shared
volume (BLOCKERS.md).

### Worker settings (the processor query seam)

The processor query seam (SEAMS.tsv: schedule_tests.rs, 453 lines,
waits on dispatch's hourly.rs) is published as shared/hourly_workers.lsrk.
It covers `deadlines::setting` for EXACT_HOURLY_WORKERS,
EXACT_HOURLY_TEST_THREADS and RUST_TEST_THREADS, `hourly::worker_count`
and the order in which the Rust closures run. The host reads each
variable. K answers, asks for the processor count only when every
variable before it is absent, or writes the refusal text.

[observed] The Rust parse is `usize::from_str`: an optional `+`, ASCII
digits only, overflow refused. The variable must be above 0. A refusal
of EXACT_HOURLY_WORKERS comes before anything about threads. A failed
processor query matters only when no variable before it is set. K reads
the count once; the Rust may read it twice.

Three K tests pass in native-o3, native-asan-ubsan and the Pilot. The
wasm32 replay (shared/oracle/workers.js) matched a model of the Rust on
41,899 calls in dev and in release (20,000 rounds). These included
1,255 refused inputs, 1,899 calls a precondition stopped with no edit,
1,715 asks for the processor count, 10,642 refusal texts, 1,812 short
message loans left untouched and 4,576 answers.

The sweep followed the fleet rule: `kmutate --fast 'bash shared/check.sh
quick workers'` (the dev wasm32 replay alone, about 1 s), the whole
`fault` run only for faults the fast stage accepts, 40 faults and two
jobs. It seeded 40 of 255 possible faults, and the fast stage refused
all 40 in 11 s; none survived. A fault reproduced by hand (`d>5` to
`d>6` in the overflow test) fails the self-test. The ledger's stamp
(shared/oracle/hourly_workers-kmutate.json) holds the compiler identity
and the hashes of the module, its tests, its replay and types.lsrk.
The shared check verifies the stamp instead of rerunning the sweep. The
earlier five sweeps predate the rule and have no stamp.

No row is freed yet. The test that waits on this seam is one of eight
in schedule_tests.rs, and dispatch must route worker_count through it
(LEAD-NOTES, Dispatch).

### Shell steps (the shlex seam)

game_scope.rs and table_checks.rs (units), evidence.rs and artifacts.rs
(artifacts) and gate.rs read command lines through shlex 2.0.1 and
`evidence::steps`. The seam is published as shared/shell_steps.lsrk:
`lo_shlex_split` and `lo_steps`. Both write word spans into one text
buffer. `lo_steps` writes a step list of headers and spans.

[observed] Points where the K must match shlex exactly:

* `#` starts a comment only before a word.
* Inside double quotes a backslash keeps itself, except before `$`,
  `` ` ``, `"`, `\` or a newline.
* A backslash before a newline drops both characters.
* A quoted empty string is a word.
* An open quote or a final backslash makes `split` return None.
  `Shlex` has already yielded the words before it, which is why units.rs
  sees those words.

`steps` first replaces every `&&` with ` && `, even inside quotes. It
splits only at separator words, so `true;` is one word. `env` is
stripped only as the first word. `sh -c` must be exactly three words.
The inner steps take the outer separator and put the outer assignments
first. An empty line is one empty step.

The K form replaces the Rust recursion with an explicit stack of levels
in a caller-lent `work` slice. WORKAROUNDS 26 notes that recursion fails
the Lean gate. Each level holds its parent's base, the word it replaces,
its inherited assignments and its words. The `&&` spacing is a
four-phase reader, so the line is never copied twice. Authoring friction:

* `lo_steps` failed the Lean cutpoint check while its one `while` loop
  shared the function with counted copy loops (WORKAROUNDS 49). Moving
  the counted loops into four helpers fixed it.
* A function without a result must say `-> unit`.
* `x&MASK!=0` and `a|b<<8` need parentheses (LSR0010).

Evidence:

* Four K tests pass in three arms.
* The wasm32 replay (shared/oracle/steps.js) matched its model on
  40,008 calls in dev and in release:
  * 3,602 refusals;
  * 6,144 short-buffer answers, each checked to come exactly when what
    the call would write exceeds a buffer;
  * 1,730 lines with nested `sh -c` scripts, up to six inherited
    assignments deep;
  * four stops at the size limits, with nothing written.
* The model itself is not taken on trust. In the whole check,
  oracle/steps_ref.py copies `Step`, `assignment`, `SEPARATORS` and
  `steps` unchanged out of the pinned evidence.rs. It links them with
  rustc against the locked shlex source from the Cargo registry. The
  model must equal the Rust on all 20,000 replay lines: split, the
  `Shlex` words and the steps.
* The sweep (40 faults, two jobs, fast stage = the dev replay) refused
  39. The first sweep left two survivors. One relaxed `text.len<2^30`
  in `lo_steps`. A stop test at exactly 2^30 now refuses it, using a
  slice header longer than the memory behind it, since a stop happens
  before any access. The other, `at>list.len` to `at>=list.len`, is
  equivalent (mutation-survivors.tsv).

No row moves yet. The units rows still need Scope acquisition and
receipt callbacks. Artifacts and gate need to adopt the import.

### Typed JSON reading (the read_json seam)

`read_json` (lib.rs) is `serde_json::from_slice::<T>` for five record
types: Holder, Receipt, Qualification, CheckReport, and the declarations
map. They come from lease.rs, gate.rs, receipt.rs, checks.rs and
checks/declared.rs. It is published as shared/json_read.lsrk. The
caller passes `lo_json_read` a schema of u64 descriptors. The function
returns the value as cells, or serde_json's error text. The base
snapshot's pull parser (007, vendored unchanged) supplies the syntax,
its errors and the numbers. This module adds what the derive and
serde_json's typed entry points decide. The base JSON notes
(base/JSON.md) say to replay the actual types in the consuming lane,
and this module does that.

[observed] Points where a typed read differs from reading a Value,
each checked against the serde_json 1.0.157 source and the reference:

* **Unknown fields.** They go through IgnoredAny (`ignore_value`), with
  no recursion limit. Its errors differ from the Value parser's: after
  `{"a":1,` a `}` is "key must be a string", not "trailing comma".
  `base_skip_field` refuses without a code. A separate skip
  (`lo_json_skip`), written from de.rs and read.rs, therefore runs only
  to name the error and its position.
* **Error positions.**
  * A type error at `[` or `{` points at the token. At a scalar it
    points after it, since peek_invalid_type consumes the scalar.
  * A duplicate field points past the whitespace after its key, and
    past a closing brace (end_map runs before fix_position).
  * A missing field points after `}`; an array-form length error
    after `]`.
* **end_seq.** Once a tuple or array-form struct has all its
  elements, `,]` is "trailing comma". Anything else, including a valid
  next element, is "trailing characters". The K checks these bytes
  itself, before the pull parser would read that element.
* **Messages.**
  * A float prints as serde_json writes it (`1000.0`, `-0.0`), which is
    `base_display(json: true)`.
  * Strings use Rust's `str` Debug escaping. For rustc 1.100.1 that is
    914 ranges of non-ASCII scalars written `\u{..}` (unprintable or
    grapheme-extending), kept in the module as a 7,312-byte table.
* **Defaults.** An absent `Option` field reads as None only in the
  object form. In the array form, every element needs
  `#[serde(default)]`.

Shape of the K: one `while` loop in `lo_json_read` drives
`lo_json_step`, one pull event per call. Frames live in a caller-lent
`work` slice. Each frame holds its type, mode, Option wraps and the slot
that takes its cell, and its pending cells sit above it. A map's pairs
are merge-sorted by key bytes at its close and keep the last of equal
keys. Messages are written in two passes: size, then write. Authoring
friction:

* K returns no slices (WORKAROUNDS 51, LSR1002). Name lookups,
  key comparisons and message pieces cut their views inline from a
  checked span (`lo_json_within`).
* A byte literal cannot be indexed (`b"0123…"[d]`). Hex digits are
  computed.
* A view bound with `var` cannot be rebound (LSR1013).
* A contract may not read a checked index (LSR0107). The bound moved
  into the body.
* An unused import is an error (LSR0202). The joined build therefore
  calls each entry of an unread shared module through a pass-through
  export, instead of only importing it.
* `out` is reserved.

Evidence:

* Four K tests pass in three arms: the object form with a nested
  unknown field, the array form, nine messages, Debug escapes, and
  short storage.
* oracle/json_ref.py copies the five types unchanged from the pinned
  tree, with their derives and attributes. It links them against the
  serde and serde_json the tree locks (its Cargo.lock, offline). It
  derives the schemas from the same parse and stops on any attribute
  or type it does not model.
* The wasm32 replay (shared/oracle/json.js) generates 20,000 documents
  over the schemas. Dev and release both match serde_json line by line,
  as canonical values or error text: 7,481 accepted and 12,519 refused.
  138 refusals print a string with Debug escapes. 770 short-storage
  answers each named a slice with a need above its length; each retry
  reached the same answer.
* The quick and fault stages compare a SHA-256 of K's answers with
  serde_json's (oracle/json-answers.sha256), so a sweep needs no Rust
  build. The whole check rebuilds the reference and the schemas and
  holds both files to it.
* The joined build includes the module with all sixteen groups (12,651
  approved and 10,790 residual Lean sites after the 10:35 merge).

Not modelled: enums, `flatten`, `alias`, `deny_unknown_fields`, default
functions and `cfg` fields. `hourly::Record` needs flatten and enums,
and only tests read it. No timing yet: the rows that call `read_json`
have not moved, so there is no integrated path to time against Rust.
