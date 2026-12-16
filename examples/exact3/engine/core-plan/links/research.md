# Link study

The first sections record the development sequence through 7225ae7b0.
The compiler update 7 section supersedes the earlier measurements.
The current runs are in evidence.json and baseline.json.

The first slice imports CpSourceLinks from the lead file. On the first
85 source chains the public Rust probes observe reads_page and has_schedule
only. Eight tests passed all three arms. Both mutations changed a return
and failed replay. Member, account and dispatch fields still need direct
observations. The descriptor is copied by value and no allocation survives.

The expanded harness reads both Contract literals from columns_tests.rs,
compiles and decodes each, boots the test loader and observes all nine
property sets. A custom Turn recorder observes the typed writes of the
original publish body in scratch. Three groups failed in all three
arms. A wrapped empty option was mistaken for a clear. K now unwraps
one layer only, including a nested populated option. All 730 rows then
passed in 108 tests, including the same checks in Node on Wasm32.
The extra private tests exercise malformed sets, selection and loan
capacity, call ordering and error exits.

The named workload is carried_kind on 4,096 seeded ordinals in 512
passes. Report median K/Rust elapsed time over nine alternating process
pairs after one warmup. baseline.json holds raw nanoseconds, checksums
and peak RSS from wait4. The first median ratio was 0.191. The dense
K byte lookup differs from the portable Rust catalogue's binary search.
This isolates the selected implementation and its ABI. There is no
evidence here for an integrated win or for replacing shipping Rust.

## Integration and ownership

The grouped build uses the declaration order in join.txt. Native imports
let links and columns use the frozen records without copying individual
types. A joined file still lets the portable replay and the Rust adapter
use one source of truth. The K region walk borrows parallel plan columns.
It visits at most the node count. In the adapter the core interval's
last order is private, so K directs a walk over contains replies. K
preserves the original lower mask when only the shape changes.

cp_links_shape requests the unread, literal, lookup, prepare and closed
value checks as needed. The first negative result can prevent later
calls. Two bitsets encode completed operations and their positive
answers. cp_links_scan similarly requests windows before bindings and
ranges and dispatches dynamic text input only for a non-column rule.
The inputs to these steps remain synchronous private continuations.
The caller discards the cursor after a terminal answer. No loan or
scratch allocation survives a K call. The immutable catalogue and
descriptors require no reclamation. A malformed set fails before any
result is published. The adapter's temporary vectors for Set::encode
and structural comparisons are an unmeasured cost.

## Dependencies

* vendor/base/004 contains the unchanged text, number and field files.
  Native consumers import the scalar and slice functions. The standalone
  join takes the UTF-8 reader and whitespace predicate from text.
  vendor/base/005/libm supplies the original integral code and license.
  Its truncation decides whether a finite row count is integral, and
  its round implements nearest with ties away from zero. All 66 distinct
  probes per operation also matched this machine's Rust platform math.
  Input and output comparisons use bits including both zeros.
* catalogue.lsrk temporarily supplies the pinned portable names, offsets,
  kinds and name membership. The catalogue group's landed K implements
  only host and viewport queries. No table is regenerated for a K build.
  The committed tables apply to this portable catalogue. Other feature
  selections need their own checked data.
* The turn's store, value conversion and formatter are dependencies of
  ColumnLink. The adapter lends them from the real core and exact-num.
  The adapters also borrow the original catalogue support, list, theme,
  panel, guard, layout, template and style APIs. The K implementations
  of these groups do not yet present a linked session with this ABI.
  No alternate Rust algorithm replaces a missing K primitive.
* cp_links_held uses whole-value numeric and bit comparisons over a
  preorder representation. Combining the alternatives per element would
  incorrectly accept a list with both a differing signed zero and an
  identical NaN. A private test exercises that pair. The bridge still
  constructs the shape and number streams and performs Any downcasts.
  The K selector for plan handle ownership does not provide Rust Arc
  or Rc storage. Rust const expressions cannot call the FFI at runtime.

## What the probes establish

public.rs links unmodified exact-core-plan and records public results.
The additional scratch-only test module reaches private fields without
changing production definitions. The two Contract cases use the real
compiler, decoder and dynamic test loader. Publication captures the
pinned publish body with a recording Turn receiver to inspect its
second writes, including store refusal. Binding cases project the
original callback body into a test helper. Those two projections are
weaker than the full boot path. The adapter checks actual commits
through the original tests. Rust remains responsible for assembling
the template, field payloads, applying ordered commands and propagating
faults from external owners. Stock and adapted test failures count
against the gate even when identical.

The first wide run failed to link because lld 21 could not read the
SDK's arm64e.x1 targets. The native test environment removes just the
linker override on Darwin. The first integration build then reported
E0308, incompatible function lifetimes in the template dispatch. Calling
each target in its own match arm fixed it. The isolated adapter run
passed both original column cases and the three related state cases.
The ten-group build still needs the provider declarations in NOTES.md.

## Admission order and applied ownership

cp_links_admission first asks admission to filter carried keys, then
scans for an authored column. It requests deferred panels only if the
scan succeeded. A tab link charges that count before removing the
missing entry, then charges unwrapped panels under a different key.
The low word is the next operation, the high word its count. A malformed
reply requests no more work. The Rust code passes the requests to the
existing Admission maps. The plan adapter also dispatches through K on
every IntoPlan call. Copy, allocation, retain and final release still
use the Rust types required by the trait.

One integration run failed with `error: linking with cc failed: exit
status: 1`. The archive exported _laser_cp_column but the link lacked
the library. The cached build script outputs had only the original
schema directives. Both copies shared the package identity and the
target directory. The adapter now builds in its own target directory
under the run's scratch root.

## Mutation audit

An early sweep allowed a float TabIndex to imply focus. A forged set
now distinguishes that type from an integer. The same change is a
permanent gate. The next sweep of that source refused 37 of 40 and
left three equivalent endpoint comparisons. Adding panel requests
changed the sample. The final sample refused all 40 in columns, all
40 in links, all 40 in regions and 39 in catalogue. No timeout. The
only survivor in the final sample tests for an empty property name.
The earlier endpoint notes are in the ledger at 7225ae7b0.

The final paired run on the shared machine used 2,097,152 queries per
arm. Median elapsed times were 3,456,166 ns for K and 27,818,459 ns
for Rust. Median of the paired ratios was 0.192. Each process had a
median 2,032 KiB peak RSS and checksum 101753344. Both implementations
are linked into the measurement executable. This is process memory,
not a measure of heap retained by the lookup. The spread in raw times
is large.

## Initial differential run

The unmodified public probe and the additional private harvest
reproduced all 814 rows. The K suite passed 128 tests in the optimized,
sanitized and Pilot arms, then 128 on Wasm32 under Node. All 36
targeted mutations failed their tests. The joined library built without
a Rust tree. Lean approved 301 sites and left 174 residuals there,
and approved 3,299 with 182 residuals on the full suite. The standalone
native imports yielded 41 approvals with no residuals for links and
266 with 179 residuals for columns. The larger combined build is
an independent check described in NOTES.md.

## Rust workspace

The isolated target emitted both native search and static link
directives. The linked unit executable exports the K functions for
plan acquisition, shape, held, carried kind, column, publication,
admission and state. A focused run selected five column tests and
passed all five. A separate smoke test linked the adapted rlib against
a PlanBuilder plan and exercised all six IntoPlan paths. The borrowed
PlanRef retained the pointer, moving that handle left two holds, and
dropping it returned the count to one. An Rc loan held no extra
reference after conversion. Moving the last Rc retired that reference
and produced a separate plan. This exercise checks the boundary only.

A file comparison found no change in the 32 dependent files. The
only changed files under engine/core-plan in the adapted workspace
were build.rs, src/lib.rs and the three assigned source modules.
The generated src/cp_port.rs was the only addition. Both column tests
ran unchanged. Both ledgers start with 83 apps, 103 plans and 16
fixtures. They are byte-identical. The stored portable census begins
with 81 apps and 101 plans. Two additional plan paths are frame and
web-fixture/routes/appearance. The original failure is

```
test app_and_declared_fixture_plans ... FAILED
census differs at line 1; inspect EXACT_CORE_PLAN_CENSUS_OUTPUT before updating the ledger
error: test failed, to rerun pass `-p exact-core-plan --test census`
```

This prevents an integrated pass. The fixture and its expected
ledger are outside the group and unchanged.

The final gate exited 1. Both runs of exact-core-plan passed 457
tests and failed only the census. Both runs of exact-core-cost
passed 35, ignored 17 and failed zero. The name and outcome multisets
agree for both packages. The gate records each exit status and the
census digests in evidence.json. No row advances to rung 3.

## Steering audit

The silent-findings report lists seven false alarms and no confirmed
defect for core-plan. On the installed compiler the joined standalone
source checked with zero diagnostics. All f32 literals used in arithmetic
are bound to typed locals. There are no i64 slices or exported arena
loans. The largest production local array in the numeric dependency
has 120 u32 elements. Guarded slice needles now execute correctly.
A duplicate-name check runs on each standalone join. The lead's
new recipe already includes the number reader. Removing the duplicate
providers from our manifest leaves one unmodified base_float projection.
The harness checks that projection against the archived reader.

The fresh Rust harvest retained every prior row and added 63 rows.
Five text pairs and same-length near misses in property keys and state
words detect a comparer that silently accepts arbitrary bytes. New
range inputs straddle rounding and clamp boundaries. Arithmetic NaNs
are compared by class. The held operation takes cache payload bits as
inputs, so it still distinguishes different NaN payloads.

The region port now emits field tags and payloads. A forwarded property
carries its borrowed table index. For border width or style it emits
the binding ordinal and the style ordinal with the written bit. The
adapter no longer calls Field::border or Lower::field. Thirty-two Rust
cases check both written states and the two sides of the entire border
range. A separate descriptor edit preserves caller-supplied tree,
interval, renderer, descriptions and kept entries across row changes.

## Column completion protocol

The Rust store and formatter belong to core and exact-num. A six-slot
CpColumnLink selects those external services and the K handlers. The
adapter converts the immutable descriptors to the public pointer types.
A checked CpLower carries ordinal and kind through the priority chain.
cp_links_begin_write names the exact outer or child loan and operand.
cp_links_after_write either propagates a core fault, finishes with the
store result, or emits a terminal second write. No staged state belongs
to the group. The same 122 publication rows check both the standalone
write data and the full begin/completion protocol. A forged completion
or bad child cannot publish an output prefix. The host adapter converts
tags, lends values and applies one requested operation at a time.

## Links after steering

The current comparison consumes one borrowed pair at a time.
cp_links_compare walks the structure with an explicit cursor stack.
The host makes the requested child available and retains its parents.
The implementation does not allocate a byte serialization for either
tree. The two failure bits for numeric and bitwise equality span all
frames. A capacity refusal can be retried with the same pair. The
older cp_links_held entry remains available for existing preorder
streams. Router dispatch now requests its first check and consumes
the optional location result in K.

cp_links_lease manages one exclusively lent plan slot. The last release
retires its generation and identifies the transition that frees the
plan. An exhausted slot never wraps. The Rust ABI still exposes its
own Arc/Rc counts. A caller can clone an Arc without entering either
this group or CpSession. K cannot observe that hold through a command
stream. Until all holders use the same handle contract, the adapter
retains the public reference type and the group claims partial credit
for links.rs. Lines 8 through 52 form this boundary, 45/548 or 8.2%.

The constant adapter queries the K library for 640 source rows and
all 4,480 single-operation transitions. Each resulting row must be
in the original set. This handles the Rust const call sites without
restating the with_page and with_members logic. The adapted SourceLinks
has a private u16 selector, so this is a source interface test, not a
binary layout test. The same emitter binds the constant column and
region function pointers. These are compile-time projections. They do
not establish runtime execution of const functions. The ordinary
scan, write, field, comparison and route decisions enter K at runtime.

The first adapter emitter hit Python 3.9's "TypeError: zip() takes no
keyword arguments". An explicit length assertion before zip now works
on the system Python. The focused adapted column tests passed 5/5.


## Generated inputs and adapter calls

The seed 0x16c0de drives both decimal composition and property keys.
Each batch mounts 256 nodes in a real core turn. The public flags
and state callbacks supply the reference after publication. Core
encodes each carried set, then the driver tries the same bytes with
a truncated tail and with reserved kind tags. Rust takes a string
for a view box, so invalid UTF-8 is a separate wire refusal. The
private parser body is copied byte for byte into the test executable.
No Rust-derived text is used by the production K build.

The surface check formerly arrived as a combined host flag. K now
checks the original surface bytes and the image feature independently.
The regressions cover a proper prefix, a suffix and an equal-length
case mismatch as well as a terminal surface and a feature-only match.

The adapter audit wraps the dynamic entry bodies in the scratch tree.
For each exercised entry a first attempt returns early with no ABI
event. This must fail the same postcondition used on the real call.
The generated binding marks its symbol only after return from the
foreign call. Nested checks isolate their own events and propagate
them to their caller. Each process reports the distinct entries it
checked. The guard cannot prove the return value was consumed, so the
tests still compare answers and the replay still mutates K. Pure tag
conversions and compile-time tables have no such runtime claim.

## Integration diagnostics after steering

At 57ddbe47c the combined graph failed with `duplicate Lean function 198`.
Dropping the repeated bytecode selected, display radix and display layout
fragments in scratch passed all seven checks. The lead subsequently fixed
those selections. At 9a723f226 the parent stopped before verification with

```
ValueError: SC_NONE defined in both sites/vendor/schema/selected.lsrk and native/vendor/join0.lsrk
```

Both files also supply the identical sc_flag. The scratch diagnostic
keeps native's definitions and skips just lines 1–4 of the sites fragment.

The first guard build reported E0308, "expected Result<Box<dyn Any>,
String>, found Result<Box<Forest>, _>". The call guard puts the body in
a closure. An explicit conversion to Box<dyn Any> restores the intended
coercion. All five focused adapted column tests then passed.

An earlier two-thread dependent run on the adapted tree failed at
engine/core-cost/tests/column_edits.rs:306 with

```
an_equal_leaf_receipt_keeps_the_next_tail_edit_local
tail receipt after a size-preserving text edit: 48066529 instructions, untouched 6670395
```

The stock suite passed 35 tests, the adapted suite 34, both with
17 ignored. engine/cost/src/counter.rs samples proc_pid_rusage for
the entire process, including concurrently executing tests. The same
adapted binary passed that case three times in isolation. The check
now uses one test thread for both cost suites. No test, threshold,
package feature or input changed.

After removing the schema duplicate in scratch, the 9a723f226
recipe reported LSR0102 for base_read_decimal, base_padded and
PLAN_CODE_LAYOUT, LSR0107 for an unsupported call target and
LSR0105 for 9218868437227405312 outside u32. The lead changed the
projection between merges. Its latest note assigns fields and number
to links. The group manifest now includes those complete snapshot
files. The standalone driver extracts the reader and base_float
from that same snapshot. I compared all five generated inputs (the
full build and the four mutation groups) with the running audit.
Every byte matched. The common graph still needs the two providers
named in NOTES.md for display.

The adjusted common build used the unchanged lead builder against
those source choices in scratch. The type probe had 181 approvals and
zero residuals and the three-arm import test passed 1/1. The joined
library had 4,266 approvals and 4,269 residuals. Both owners and the
whole-archive native link succeeded. This diagnostic tests the proposed
selection only. The unmodified parent still rejects SC_NONE.

## Before the independent audit

All 877 committed rows matched a fresh harvest. Native release, forced
sanitizer checks and Pilot agreed on 147/147 tests, as did Wasm32 in
Node. The production library had 284 Lean approvals and 137 residuals.
The suite had 4,002 approvals and 151 residuals. Standalone native
imports had 64 approvals and 17 residuals for links, 284 and 182 for
columns. A separate build and complete replay without RUST_TREE passed.

The generator compared 1,048,576 cases per entry. Of the view boxes
305,305 parsed successfully, and 385,437 keys were removed. Refusals
included 1,048,576 truncated sets and 1,032,192 reserved kind tags.
All 1,112,064 scalar whitespace classifications matched Rust. All
50 targeted changes were refused. The independent kmutate sample
refused 40/40 for regions, 40/40 for links, 38/40 for columns and
39/40 for catalogue with no timeouts. The three equivalences in
mutation-survivors.tsv cover an empty property suffix, an inert
has_rule term and a zero deferred count.

Each of nine paired processes agreed on checksum 101753344 over
2,097,152 carried_kind queries. Median K and Rust times were
3,033,917 ns and 15,855,458 ns, with median process peaks of 2,032
KiB each. The median paired time ratio was 0.191 on this shared host.

The final stock and adapted runs each passed 457 core-plan tests of
458. The sole failure in both was app_and_declared_fixture_plans.
The stock and adapted ledgers matched byte for byte, including the
83 apps, 103 plans and 16 fixtures. Their SHA-256 starts 7158f7fd.
Each exact-core-cost run passed 35 tests with 17 ignored. Each
package's complete per-test outcome multiset matched. Runtime guards
refused an early return at 28 distinct entries in core-plan and 25
in core-cost. A separate scratch executable checked the six IntoPlan
conversions including pointer identity and retain counts. The extra
conversion run used the focused build and earns no file credit.

Both trunc and round agreed between libm and platform Rust on 68/68
inputs per function. A clean archive also built and replayed all
147 tests without a Rust tree or preset target and cache directories.
The check still exits 1 for the original census failure. No integrated
rung is claimed.

## Independent audit on 91ed8193

I merged the lead's tree through 513a16a27. With our changes the
unmodified parent joined check passed all ten steps in scratch. The
joint library had 5,838 Lean approvals and 5,694 residual checks.
The frozen schema, both owner libraries and the native link passed.
The aggregate ledger lists each of our four paths once. This resolves
the earlier parent conflicts. The standalone and joint builds use the
published 006 base. The vendor preflight verified all 16 files.

The error in the old catalogue test was sampling only 13 diagnostics.
I reproduced the surviving spelling change for imageSource. All 332
names plus three invalid ordinals now have committed diagnostic rows.
The native generator compares kind and diagnostic bytes independently
for all 65,536 ordinals. M14 now fails even in a catalogue-only replay.
I also reproduced the wide arity refusal with logical frames before
widening the cursor. The new regression exercises the final two child
indices of a list and a record without allocating their contents.

I replaced the four dynamic production byte comparisons with the shared
base_compare and gave the test oracle a separate byte loop. This keeps
the expectation independent. I also moved the shape callback guard
outside the body and required the additional publication and admission
calls. See [the response](AUDIT-RESPONSE.md) for the fault controls.

The new sample refused 40/40 mutations each for links, regions and
columns and 39/40 for catalogue. No sample timed out. The empty suffix
after prop. cannot name a carried property. The second review's ten
changes all failed the corresponding group replays. These are separate
from the default gate and from the kmutate sample.

Nine alternating process pairs agreed on checksum 101753344 for
2,097,152 carried_kind queries per process. Median elapsed times were
2,994,500 ns in K and 18,160,083 ns in Rust. The median paired ratio
was 0.148, with quartiles 0.121 and 0.189. Both median peak resident
sizes were 2,032 KiB. These results measure only this lookup on the
shared macOS arm64 host.

The separate std ownership probe passed on stock and adapted Cargo
artifacts. The adapted trace recorded acquire and all six IntoPlan
implementations. Arc::clone retained the original allocation across
a PlanRef::make_mut split. A weak pointer still upgraded after the
session's handle was dropped. It stopped upgrading after the external
clone was dropped. The K session has no event to observe that last
drop. K's exclusive slot leases cannot substitute for the public
shared alias. The shared protocol would also have to include engine
holders and the timers code outside this group's files.

The unmodified stock and adapted exact-core-plan suites both passed
457/458. Their full outcome multisets and census files matched. The
ledger SHA-256 starts 7158f7fd. Both sides included 83 apps and 103
plans against the expected 81 and 101, with 16 fixtures on each side.
The test app_and_declared_fixture_plans still fails at census.rs:344.
The adapted tests exercised 29 guarded entries including binding.

Stock and adapted exact-core-cost each passed all 35 active tests,
with 17 ignored. The test outcomes matched. Both ran serially to
isolate the process-wide counters. The adapted suite exercised 26
guarded entries including the binding callback.

Restoring the original Rust callback in a private copy caused 142
failures with 142 skipped-call panics. The clean overlay was restored.
Only build.rs, lib.rs, the three source modules and the generated
cp_port.rs differ from the stock crate. The original tests and the
entire dependent crate are unchanged.

All 1,199 rows matched the fresh Rust harvest. Native release, the
sanitizer build, Pilot and Node Wasm32 passed 188/188 each. Rust
agreed on all 1,112,064 Unicode scalar whitespace classifications.
The four generated streams each ran 1,048,576 cases with the same
acceptance and refusal totals as the pre-audit run. Both trunc and
round agreed on 68/68 libm and platform results. All 52 permanent
mutations were rejected. Production Lean approved 293 sites and kept
140 checks. The suite had 4,351 approvals and 154 residual checks.
The standalone links and columns libraries had 126/58 and 298/195
approved/residual sites. A clean archive built and replayed without
a Rust tree. The full check exits 1 on the original census.

## Compiler update 7

Before editing the group I exported e8e8008207 and reran the full
check on 3214567e with rustc 1.100.1. The results are preserved in
b60d119289. All 16 vendored files matched snapshot 007 byte for byte.
The 1,199-row harvest and 188 tests passed, as did the Wasm replay
and 52 permanent mutation controls. Stock and adapted core-plan each
passed 457 of 458, with identical census bytes. Each cost run passed
35 and ignored 17. The seeded callback bypass failed 142 tests. The
pre-edit run exited 1 for the census.

The new compiler kept the production library at 293 approved and 140
residual sites. It kept the suite at 4,351 and 154. Standalone links
improved from 126/58 to 127/57 and columns from 298/195 to 299/194.
No unchanged build lost approvals. Update 7 test reports now supply the
file, status and individual outcomes. The checker rejects missing or
incomplete entries and requires a named failing test for each seeded
change. One joined suite is explicitly selected on each invocation.

### Changes to links.rs

The old emitter searched a Rust vector of records to resolve the
successor of each source operation. K now computes the whole table
in one call. Each selector combines a preset and seven feature bits.
The commutativity of host facts and page and the idempotence of all
seven operations permit a direct successor calculation. K constructs
the frozen CpSourceLinks record, writes the eleven fields and seven
successors into the output slice, and leaves a short slice untouched.
Rust serializes the result for const callers. No selector search
or materialized graph of pending inputs remains in the adapter.

The native oracle independently applies modifiers in descending order
to the original Rust object. It observes all 640 descriptors and all
4,480 one-operation extensions, including repeats. Every callback
identity and field matched. A portable replay checks capacity, the
successors and equivalence with direct source chains. Two extra
mutations toggle a bit instead of setting it and reject exact capacity.

The kept rows callback used to catch a generic lookup error with
Rust's ok operator. K now receives the operation at the type boundary
and returns absence for rows or a malformed trap for the other three
operations. The adapter lends the typed Forest using Rust Any and
forwards rendering to its owner. The independent Repeated function
can capture state and is supplied by the caller. Product stores the
bound edge table id in K. The membership test is in inspection.rs.

### Scope of the shared handle

The original alias is a Rust Arc or Rc. That contract is visible to
holders outside core-plan. Updates 6 and 7 support nested numeric
records and edits under a lexical loan. A copied descriptor cannot
signal an external retain, a weak upgrade or a last drop. The lead's
shared directory has admission and evaluator loans but no PlanRef
lifetime protocol. The requested interface is in NOTES.md. The direct
Arc probe fails with LSR0101 and the atomic retain probe with LSR0102.
The 45-line shared reference section still prevents a complete row.

### New comparisons

The new harvest preserves all 1,199 prior rows and adds 61. These are
27 publication cases, 18 state cases, 15 ordered held-value pairs and
one integral case. Each view-box coordinate and range operand now
sees zero, negative zero, both infinities, NaN and a subnormal. The
numeric publication probes include a subnormal for rows and both
span variants. Negative infinity completes the held and integral grids.
Input NaN bits remain data for held comparisons. Arithmetic NaN
results compare by class.

A fresh standalone export built and replayed 195 tests with no Rust
checkout supplied and empty target and compiler caches. Production
Lean approved 307 sites and kept 147 checks. Standalone links had
141/64 and columns 299/194. The suite had 4,674/169. The unmodified
parent joined check passed 27/27 on e8e8008207 with our new links
source. The joint library had 9,172 approvals and 6,698 residuals.

The links and columns samples on 3214567e refused all 80 changes.
The catalogue and regions samples on 91ed8193 remain 79/80. No
sample timed out. The empty property suffix equivalence is unchanged.
Nine alternating process pairs agreed on checksum 101753344 for
2,097,152 carried_kind queries each. Median times were 3,047,667 ns
for K and 17,918,666 ns for Rust, with a paired median ratio of
0.154. Both median peak resident sizes were 2,032 KiB.

## Shared plan ownership

After the merge through 03cc742837 the lead published CpPlanAllocation
and six operations needed by links.rs. This section supersedes the
earlier description of the missing declaration. The group imports the
record and operations in plan_store.lsrk. A single CpLinksPlans arena
stores ownership across sessions. K allocates and reuses payload ids.
A nonzero id indexes a pinned typed Plan in the exact-plan provider.
The owner generates libplans.a with prefix cpl_. The two new tests
use ordinary imports. The native owner build stages the lead's
unchanged operations and the local owner body in a scratch unit with
one shared record import. The verifier hashes all four units, including
the source with ordinary imports. Sibling symlinks failed the unique
sibling check. A positional recycle call required a named id.

K chooses the IntoPlan transfer and applies it to the table. A moved
holder keeps its allocation, a borrowed holder adds one strong claim
and a borrowed bare Plan or foreign std Rc needs a provider copy.
Only the last strong release returns a payload id to destroy. Request
and answer for make_mut hold one exclusive loan. A second strong
owner requires a clone. With only weak observers the payload moves
to another allocation and old observers cannot revive it. The
adapter uses a std Mutex to serialize the owner and an indexed
collection of boxed exact_plan values. Its unsafe code depends on
live borrows pinning strong references, address stability of boxes
and the exclusivity granted by K before mutable access. Rust checks
that the payload type implements Send and Sync. The implementation
has no Rust reference counts for these allocations.

The first dependent build reported E0599 in core-engine/src/data.rs
at lines 1425 and 1429. The adapter lacked AsRef. Returning self
through a coercion then tripped the per-call guard with
`adapter as_ref skipped K`. Explicit dereferencing performs the K
payload lookup before the check. The first owner mutation sweep
rejected 39/40. Incrementing the in-use sentinel when reissuing a
provider id survived until we added a second recycle and reserve.
The new sweep of plan_store.lsrk refused all 40 changes without
timeouts. The five implementation files now total 199 refusals in
200 samples across the two recorded pins.

The std experiments replace the public alias in a disposable overlay.
They do not establish interchangeability with Arc<Plan>. A client
that bypasses PlanRef can still clone an Arc without notifying K.
A client that explicitly expects an Arc can also fail to compile.
The no_std Rc path remains unintegrated. The one-based K ids have
u32 capacity and the arena allocates by searching released slots.
The provider refuses exhaustion and the infallible std entry points
panic on that refusal. Exhaustion parity and large-table performance
are unproven. The typed provider, external engine callers and the
session must use one table before this 548-line row can advance.
See [the integration request](NOTES.md#for-the-lead).

A clean standalone build without Rust sources passed the 195 existing
tests and two new owner tests on optimized native, sanitizer and Pilot.
The new carried_kind baseline again uses nine pairs of 2,097,152
lookups, each with checksum 101753344. Median elapsed time was
5,987,708 ns for K and 46,532,417 ns for Rust. The median paired
ratio was 0.096. Both median peaks were 2,032 KiB. Shared host load
varied substantially between runs. These numbers apply only to the
lookup and give no timing for the shared owner.

The parent joined check on 03cc742837 passed 50/50 including the
shared PlanRef tests and their Wasm contract. Lean reported 9,661
approvals and 7,149 residuals on that library. The parent join
does not yet include CpLinksPlans. An additional macOS link with
`-Wl,-all_load` forced all objects in its seven archives plus
libplans.a into an empty executable. It linked and ran. That check
establishes that the symbols can coexist. Common runtime use still
requires the shared table wiring described in NOTES.md.

The full check ran from a scratch export of 25160698f5. The explicit
AsRef repair in c47a6846de was applied there before the adapter was
installed. The adapted build reused a separate dependency cache after
cleaning exact-core-plan, exact-core-engine and exact-core-cost in it.
All 1,260 rows matched the Rust harvest. All 197 tests across the two
suites passed on all three native test arms and Wasm. The 54 seeded
faults in the original suite still failed. The five std client cases
passed on both sides, including 16,384 generated operations compared
with Arc. The adapted client observed 23 guard names. Removing the
strong-count call failed with `adapter strong_count skipped K`.
Replacing the returned count failed with `shared count mismatch`.
Restoring the original Rust binding while keeping K scope selection
triggered 142 failing tests with 142 skipped-call diagnostics.

The package tests observed 42 guard names for core-plan and 36 for
core-cost. Both cost runs passed 35 active tests with 17 ignored.
Both plan runs passed 457/458 with the sole failure in
app_and_declared_fixture_plans at tests/census.rs:344. The two census
outputs matched byte for byte. Each had 83 apps, 103 plans and 16
fixtures against 81, 101 and 16 in the pinned ledger. The check
exited 1 and the evidence preserves that failure. All four rows
remain at rung 2.

## Audit on aa4e82d684

The reviewer found no answer mismatch. The two findings concerned
a surviving mutation and a check which returned the same exit status
for an upstream test failure and a regression. The current behavior
supersedes the earlier exit descriptions.

### String length at the end of a Set

The typed Set encoder cannot emit an oversized declaration. Treat
this as a separate ABI refusal. The Rust harness constructs eight
one-entry wires and compares payload length in usize. The decoder
already had the correct guard. Adding these rows to the replay made
the reviewed wrapping addition fail tests 5, 6 and 7 of str_length.
This includes the declarations 0xffffffff and 0xfffffffa and the
first wrapping length with a nine-byte header. The exact fits and
the last non-wrapping offset have their own tests. The reviewer
observed a bounds trap on Pilot and a wrong native status under M4.
Clean K passed 66/66 columns tests. The native generator now also
checks status and all three unchanged output words for 1,048,578
oversized declarations. The fixed samples include both reviewed
wires. Generated tails vary in length and contents.

Only the columns replay changed. The fast stage refused all 40
kmutate samples with two jobs and no timeouts. The original inputs
for catalogue and regions, links and plan_store were recovered from
8237621f6e, b995cb3e84 and 25160698f5 respectively. The recorded
hashes include the effective K tests generated for each family and
the original script versions. Changes to scripts or compiler pins
are reported even if the corresponding K file stayed the same.
See oracle/sweeps.json and the earlier catalogue equivalence.

### The comparison and the remaining ownership boundary

Returning a correct value without its K events now exercises a
separate negative control for each guarded entry. The trace loans
the actual typed answer back to an empty scope so this test cannot
retain a plan twice, write the same turn twice or depend on cloning
a result. The two implementations of clone and of drop each have
their own name. The stock and adapted comparisons are independent
of these negative controls. Nine perturbed log comparisons all
failed, including a renamed failing test with unchanged totals.

The new standalone source-1 experiment compared 65,536 histories
with Rc. It varied the number of strong and weak holders, tested
whether old observers can upgrade after make_mut, checked the
released id and recycled payloads. All passed. The program uses
std on the host. A direct Arc caller compiled against the stock
library, while the same metadata-only build against the overlay
stopped at repro/direct_arc.rs:8 with E0308. The caller provides
Arc<Plan> where the experimental table needs PlanRef. The session
and external engine paths need to adopt the same handle API. No
change in this group's K alone can intercept arbitrary Arc clones.

The comparison buffer now saturates its growth at u32::MAX words.
This removes the earlier doubling overshoot. Larger single loans
and exhaustion at that limit remain unproven on the partial row.

### Measurements and parent checks

The fresh K-only export passed 203 replay and two owner tests with
empty caches. Production Lean reported 307 approvals and 147 residual
checks. The links and columns builds had 141/64 and 299/194. The main
suite grew from 4,674 to 4,700 approvals with 169 residual checks.
The Wasm owner client had 78/12. Nine alternating pairs of 2,097,152
carried_kind queries gave checksum 101753344. Median elapsed times
were 3,737,500 ns for K and 24,477,000 ns for Rust. The median paired
ratio was 0.159. Both median RSS values were 2,048 KiB.

The separate parent joined build passed 100/110 steps. Mixed
indentation at admission/direct.lsrk:4–7 prevented the joint
verification, library and eight owner builds. The aggregate
ledger also stopped at clocks/session/live_store.lsrk. The actual
file is under session/. The links paths passed a separate check of
assignment, inventory, line counts, K paths and uniqueness across
the port. NOTES.md gives the lead the two locations.

### Full comparison on the audited pin

The clean export at 136a6d7a8e exited 0 with matches_stock true and
packages_passed false. The adapted target reused a dependency cache
after cleaning exact-core-plan, exact-core-engine and exact-core-cost
there. The tests and dependent sources were unchanged. Both runs of
core-plan passed 457/458. Only app_and_declared_fixture_plans failed.
Both censuses were identical. Both core-cost runs passed 35 tests
and ignored 17 on macOS. The reviewer had 25 and six on Linux.

All 1,268 rows matched the harvest. All 203 main and two owner
tests passed on native O3, ASan/UBSan, Pilot and Wasm32. The check
refused all 55 permanent mutations, including M4. All 51 adapter
entries rejected the return of their answer without the expected
events. Substituting the stock state body failed both original
columns tests with two skipped-call diagnostics. The Rust binding
substitution produced 142 matching diagnostics for 142 failures.
Both five-case clients passed. The skipped strong count and the
substituted count produced distinct expected failures.

## Shared region dispatch

The lead published both requested interfaces in 27adade167. I
merged the integration branch at 9103dc16d5. I tested the links implementation at 7b8da27195
against the unmodified Exact3 reference fa6a2bcc with compiler
3214567e and rustc 1.100.1. I used the shared modules verbatim.
The ordinary dispatch build resolves imports through types.lsrk,
links.lsrk and shared/region_dispatch.lsrk. The joined version gets
one copy of the records and operations. The group test compares
provider choice, invocation order and terminal errors. The public
PlanRef boundary is tested separately.

### Kept program and product loans

The host can downcast an Any loan because it knows the concrete
Forest type. It hands the resulting presence bit to K. cp_kept_target
uses the original cp_links_forest decision and the standard slots
from cp_links_kept. The adapter consumes the complete u64 answer.
It cannot silently truncate a wrong provider index. The four valid
operations preserve the original reference. A wrong type gives no
rows for operation 1 and Malformed at pc zero for 0, 2 and 3.

Product.bound_edges is a borrowed Rust slice. The active table is
slot zero. Chunks of at most 128 complete little-endian ids fit in a
fixed 256-byte conversion buffer. The buffer size places no limit
on the number of chunks. Only K can request the next one. The
native comparison uses the original inspection expression and seed
0xed6e. It exercises duplicates, empty tables, byte reversals, both
endpoints of u16, selection and link presence. Separate cases put a
match last in tables of 127, 128, 129, 256 and 257 elements or omit
the id entirely. K-only tests cover an incomplete final id, wrong
table index and out-of-range id outside the typed Rust contract.

### Repeated callback observations

The recorder runs the pinned repeated closure and the adapted
closure on the same fields and provider answers. It distinguishes
a supplied value, the explicit Option(None), a missing declaration
or missing painter, and provider faults. It records the order of
description mounts, declaration reads, paints and ordinary
publications before checking the final result. There are three
field classes, 32 masks and five choices of fault injection. Each
history is also committed as one vector for the K-only replay.
The host forwards the first failing provider's original error.

For each of target, edge and repeated, a separate probe skips the
call, then another executes K and replaces its reply. The harness
requires a nonzero exit and the corresponding mismatch diagnostic.
These controls exercise the actual adapter fragments. The package
run separately checks runtime ABI events. The scratch overlay
redirects two sites in inspection.rs and field.rs. The links group
claims neither file.

### Scope and measurements

I reran kmutate only for links.lsrk and dispatch.lsrk. The former
rejected 40 of 40 sampled edits. The latter rejected 22 of 25.
The three equivalent changes affect flex, grid and buttons in the
temporary CpProduct. cp_edge_missing reads only bound_edges. The
product never escapes the call. Each survivor is listed separately
in mutation-survivors.tsv. The older samples remain bound to their
original inputs and pins in oracle/sweeps.json.

The production Lean counts changed from 307 approved and 147
residual to 315 and 151. The standalone dispatcher recorded 145
and 67. The replay changed from 4,700 and 169 to 5,204 and 175.
A separate build from a clean export without Rust sources passed
266 replay tests and two owner tests on optimized native, sanitized
native and Pilot. Nine alternating pairs of 2,097,152 carried_kind
queries produced checksum 101753344. Median time was 3,068,083 ns
for K and 17,882,666 ns for Rust. Median peak RSS was 2,032 KiB for
each. This workload does not measure callback dispatch.

### Public alias and parent integration

The direct Arc client again compiled against stock. With the new
adapter it failed with E0308 at repro/direct_arc.rs:8. A public Arc
clone cannot return the K-backed PlanRef. The two region contracts
are sufficient for their own operations. The public std and no_std
ownership boundary remains open, so links.rs remains partial.

The parent ledger accepted 115 paths. The parent joined check
passed 114 preliminary steps, then oracle/combined.py:241 reported
CORE_OK in both vendor/engine/core/types.lsrk and
styles/vendor/core/selected.lsrk. The assembled fragments contain
eight duplicated names from the core, admission and styles sources.
Every links definition occurs once and every import resolves.
In a scratch diagnostic I checked byte equality of each repeated
definition before selecting its first copy. Lean verified that
source with 12,214 sites approved and 8,816 residual. The unmodified
parent check still fails before building the joined library or
owners. NOTES.md lists the affected providers.

### Results from the clean export of 7b8da27195

The full group comparison exited 0. All 1,748 vectors matched,
including 480 recorded histories. The native edge comparison had
86,015 missing answers among 1,048,576 generated tables. The six
dispatch controls each produced the expected mismatch. The 266
replay tests and two independent owner tests passed on native O3,
ASan/UBSan, Pilot and Wasm32. All 60 permanent mutations failed
tests. Both independent five-case client runs passed and both
holder controls failed as expected.

The adapter observed 53 distinct entries. Every early return and
every transfer of the same result without its required K events was
refused. Substituting the original Rust state function failed both
column tests. Substituting the Rust binding produced 142 failures
with 142 matching diagnostics. I checked that the restored overlay
changed no tests, core-cost or core-engine sources. Its private
target reused dependencies after cleaning the three affected
packages.

The package reports have matches_stock true and packages_passed
false. Both core-plan runs passed 457/458, failing only the census
with identical output. Both core-cost runs passed 35 tests and
ignored 17. The nine altered or incomplete log controls were
rejected. The pre-existing census failure still blocks rung 3.
