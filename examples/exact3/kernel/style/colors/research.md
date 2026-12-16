# Color checks

[observed] The first provider build linked the existing SVG
and color declarations together. The first wide helper omitted
a return type, which gave `expected a function name and return type`.
Returning the end index then required an explicit binding at
the second call. The first CSS writer build reported LSR0105
twice, `argument c of num_byte: expected u32, found u8`.
Keeping the ASCII codes as u32 fixed the two writes.

[observed] The initial seeded comparison with 0x336587 matched
Rust on 307,448 accepted legacy inputs, 323,723 hex, 100,693
wide, 141,632 written and 138,535 profiled out of one million
inputs each. The first 1,120 reference examples matched in the
Rust overlay and the K replay. Three additional limit probes
brought that focused replay to 50 tests. All passed on native
O3, ASan with UBSan, Pilot and Node Wasm.

[observed] The first wide sweep missed a hex digit 9 in a legacy
half and a mixed pair with an unrounded legacy half and a modern
half. Both inputs were added. The first reclaim sweep survived
only at equality in three comparisons. The marks sweep rejected
all twelve candidate changes.

[observed] The pressure run now holds all slots, inserts through
capacity, attempts two additional inserts, reuses an existing
color, drops the marks and tries the same refused value again.
The captured old slot has generation zero even when the current
id has generation one. The new id cannot be found in the capture.
The 1,201 fixed examples passed the 55-test native and Wasm replay.

[observed] Replaying the earlier surviving changes against the
expanded suite caused two test failures for digit 9 and one for
the mixed pair. The initial profile sweep refused 38 changes.
It exposed a missing case for an empty declaration name. With
that name present, an invalid color token must fail before source
selection. Removing the count check failed one test in the
expanded control. The extra iteration after the last declaration
is equivalent. See mutation-survivors.tsv for all four arguments.

[observed] The table sweep refused 40 of 40 changes. The legacy
conversion sweep refused twelve of twelve. In all, six sweeps
refused 177 of 184 mutations initially, with three additional
refusals on the expanded replay and four equivalent changes.
The extra profile guard raised the focused replay to 56 tests
on native O3, ASan with UBSan, Pilot and Wasm.

[observed] In an independent adapter replay all 1,201 rows
matched. The pressure example returned id 6,142 and 1,031
live entries after the first sweep. At 4,096 entries it counted
two refusals, reminted the held value and reached 1,023 live
entries after publishing an empty mark and admitting the new
one. The profile table contained 1,024 values and allowed a
hit on slot zero at capacity. Bypassing each of the sixteen
color bindings separately changed the output or stopped the
example. The direct control also visited the diagnostic binding.

[observed] The source-only build and the full build matched
byte for byte on the joined K library source, 556,824-byte native
archive and 604,853-byte production Wasm module. The test-only
empty-name probe has also passed separately on all four arms.

[observed] The standalone check passed 546 joined tests on
native O3, forced ASan with UBSan, Pilot and Node Wasm.
All 13,904 fixed vectors and 34 million generated inputs
matched. The 31 group faults and 101 skipped adapter calls
were refused. Stock and integrated builds each passed 153 style
and 30 dependent SVG tests. Both production targets reported
3,261 approved and 1,295 residual sites. This run used the
55-test color replay. The root check has the empty-name probe.

## Color group baseline

**Type:** Research
**Status:** Draft
**Systems:** Exact3, Language, Interop
**Author:** Codex
**Date:** 2026-12-15

[observed] The inherited implementation passed the 56 focused tests
under all three arms and matched the 1,201 stock vectors and five
million generated inputs on the lane compiler. In [the initial
measurement](initial-baseline.json), nine pairs of 100,000 calls gave
a median increase of 46.35% in elapsed time. The repeated Rust control
ranged from -80.73% to +19.99%. These measurements include Rust Arc
conversion and the public parse and lookup boundary. They cannot
establish algorithmic parity. Keep shipping Rust.

[inferred] The parallel port experiment in LLP 0042 and the fixed-width
rules in LLP 0041.004 favor indexed slots and borrowed buffers here.
The loan ends before an availability callback or mutex release. Exact
CSS bytes must decide a hit. A hash by itself cannot prove equality.
The group brief excludes independent review. Astra 6.3, Fable and
Neon seats are open. This is the author's assessment only.

## Profile and wide registry experiment

[observed] Registry storage uses the unchanged shared color declarations.
The focused build needs shared/color and the shadow provider as well as
the existing providers. The first ungrouped mode attempt failed with
LSR1003 on the second slice in a grouped edit. Each edit needs its own
mode. Both production targets passed Lean with 1,182 approved and 541
residual sites. The new overlay matched all 1,201 stock rows, including
those that force reuse after release. Check the published evidence for
the final suite and mutation counts.

[observed] The first expanded Wasm test build failed. Clang reported
`stack frame size (575184) exceeds limit (65536) in 'laser_test_ks_wide_pressure' [-Werror,-Wframe-larger-than]`.
It is the 4,096-slot test allocation. Keep the pressure fixture in the
group test and build that replay with a 1 MiB stack. The production
Wasm module needs no stack override.

[inferred] The rolling registry must keep old ABI views until their last
capture is gone. Compaction therefore moves only K byte runs. The adapter
drops its slot reference for each erased index, leaving earlier captures
intact. Direct comparisons of color words preserve the original first
writer even when a later spelling canonicalizes to the same CSS.
The two strong-reference caches duplicate the K payloads. Include that
cost in integrated timings. Keep K unchanged for the host primitives.
The existing arena loan work in LLP 0041.007 is relevant to test
storage. No new language change is proposed in this experiment.

## Snapshot follow-up

[observed] The first holder sweep rejected 39 of 40 changes. A test
passed a full zero mark when registering an empty holder. The real
adapter supplies no mark in that event. An empty input catches an
unconditional read. The revised sweep rejected 40 of 40. The profile
sweep initially rejected 25 of 40. Invalid UTF-8, stable named
ordinals, an over-capacity header, exact lengths and an occupied last
row raised this to 39 of 40. The remaining arity guard is exercised
separately with zero and five channels and a one-word header.

[observed] Addressing every StyleId by the written mask would skip
a projected default. The new snapshot test uses a zero-flags default
and a later two-element range. Its first attempt deliberately extends
that range by one. No bit may become visible until a successful retry.
The shared snapshot and shadow helper are K integration probes. The
Rust adapter supplies the Rust row projections and does not claim to
replace generic dispatch over those payloads.

## Runtime evidence

[observed] In the first successful expanded check, 69 tests passed
on optimized native, forced checks under ASan and UBSan, Pilot and
Wasm. All 48 targeted faults failed. The unchanged style and SVG tests
passed 153 and 30 on both sides. All 23 binding bypasses changed the
answer or stopped the example. The standalone registry sweep rejected
29 of 40 mutations initially, then 40 with the complete pressure test
and small-backing probes. It uses two explicit refusals, a protected
batch and an unmarked slot outside that batch. Its new identifier is
5594 and it returns 1498 retired indices.

[observed] The test literal extractor found 93 unique authored colors,
90 absent from the inherited case list. The stock oracle retained
all 1,201 old rows including multiplicity and returned 450 more.
It checks the original strings, nested color functions and hex and
named tokens within longer literals. The integration suites exercise
dynamically constructed values and the recursive-input regression.
The extractor is a lexical supplement and cannot recover every string
that Rust creates at runtime.

[inferred] Replacing the key comparison with a digest alone would be
unsound. A one-bucket test exercises collision followed by a hit on the
older key. The free-list and byte-order walks have different order
constraints, ascending slot retirement and forward-only byte compaction.
A mark is a slot bit, while a diagnostic key and capture include all
sixteen ID bits. Keep these three identity rules distinct.

## Mutation record

[observed] The [per-unit runs](oracle/sweeps.tsv) on compiler 3214567e
seeded 332 changes and rejected 327. None timed out. The five surviving
changes have [equivalence arguments](mutation-survivors.tsv), including
the rejected out-of-range settle edit. The final arity test closed the
last profile registry gap. A full-width snapshot, mismatched columns,
missing row and invalid handle closed the other four marks gaps.

[observed] The [raw sweep](oracle/mutation-traces.tsv) combines the last
run of each unit. Holder and registry probes were isolated by K call
dependencies. The wide sweep used the earlier 1,201-row corpus before
the literal expansion. Parser and profile source sweeps used the expanded
corpus. The direct sweeps of mark and table operations select their
relevant inputs from the shared replay. No previous sweep count is used
as a substitute for a fresh check.sh run. The integrated audit also
requires the stock and overlay stderr lines to agree byte for byte
apart from line terminators.

## Earlier nine-unit replay, 2026-12-16

[observed] The original run at 3783e27624 recorded 1,651 fixed rows,
five million generated inputs, 90 tests per K arm and 90 Wasm tests.
All 50 targeted source mutations and all 23 binding bypasses failed.
Both the stock and the color-only overlay passed 153 style and 30
exact-svg-file tests. Each focused production target had 1,199 approved
and 572 residual sites. With RUST_TREE pointing to an absent directory,
`./check.sh build` produced the same joined group source, native archive
and 308,380-byte production Wasm module as the differential build.

[observed] Running the lead's oracle/check.py production join and
declaration check at 8c1a19e8cc gave source SHA-256
`0a23f049288e040bc1928dbebfc46b0c6f89b2b63370c650d22f3d64b0d604e5`.
Lean verification of that join on native64 and wasm32 reported 1,532
functions, 8,516 approved and 4,044 residual sites on each target.
This is a compile and verification result for the join. Integration
counts here belong to the five-file Rust overlay only.

[observed] In that earlier paired run, median elapsed
times per 100,000 calls were 24.57 ms stock, 35.70 ms through the K
adapter and 31.29 ms control. Median peak process RSS in the same order
was 3,047,424, 3,063,808 and 3,080,192 bytes. The median of the nine
paired changes was +39.78% (range -12.34% to +119.88%). Repeated stock
gave +19.64% (range -9.32% to +91.50%). The intervals here are the
observed extremes, without a statistical guarantee.

[inferred] Keep shipping Rust. The warm repeated hits measure the public
path including the ABI, CSS conversion and Arc cache. They do not isolate
the hash chains or measure the worst-case sweep, allocator peaks under
pressure, lock contention or aggregate payloads beyond the portable
slice limit. A later integrated profile should measure those separately
and test retaining one ABI view without duplicate text. No independent
review or adoption is claimed.

## Repository gate

[observed] Two runs of `npm run check` passed the budgets, 22 of 22
caps tests and issue formatting, then ended with

```
LLP references and metadata: spawnSync python3 ETIMEDOUT
Gate exceeded its 60-second budget.

2 check(s) failed in 60.01s.
```

The independent `python3 -B ref-check` run returned
`ref-check: ok — 337 LLP docs, 2475 refs in 74422 files, 0 errors, 0 unchecked`.
The aggregate time gate remains failed.

## Update 7 and wide reclamation

[observed] Before changing the overlay, pin 3214567e again produced
1,199 approvals and 572 residual checks on both targets. All 90 tests
ran on optimized native, sanitized native, Pilot and Node Wasm. The
five million generated parser comparisons, 1,651 fixed rows, 153 style
and 30 SVG tests on each build, 23 skipped bindings and 50 deliberate
faults passed.

[observed] A numeric KsWideSlot slice now carries the live strong
reference handles. K tells the caller when to install and release them
and computes backing requirements, count queries and diagnostic bytes.
Reconstructing an Arc on each read would break pointer equality. The
stock and integrated pressure example checks pointer equality across
capture and retirement and counts exactly the remaining references.
Two focused tests, 4,096 generated inputs per parser and all fixed rows
passed. The host still has to keep one actual foreign reference per
live handle and deliver thread death. This costs an additional typed
index over the packed registry. Check that cost in the integrated run
before drawing any conclusion about performance.

## Captured wide values

[observed] A sorted KsCaptured slice maps all sixteen key bits to the
original capture order. K now rejects duplicate and stale keys before
retention, selects the Arc to retain, searches the immutable index,
selects callback arguments and packs both fallback halves. A read no
longer rebuilds a Vec of keys. The generic input iterator and opaque
platform predicate remain host calls. The Rust side retains the public
Arc roots and delegates their Rust Debug representation. Two focused
tests and the reduced 4,096-input parser comparison plus 1,651 stock
rows passed. Insertion still costs a linear move in reverse order.
The 4,096-slot ceiling bounds a live table but does not bound the
number of generations an iterator can observe.

## Visitors and settlement

[observed] The Rust LazyLock of selected property IDs is gone. A
single K scan now emits the mask and the indices for a property walk,
including defaults. Packed optional colors are validated and visited
as a unit. Settle reads the K slot under the table lock without
constructing a temporary Arc. Both focused tests passed, including
a schema spanning two mask words and a malformed last item that must
leave the mark unchanged. The reduced grammar run and all 1,651 Rust
replays agreed. The tradeoff is a repeated schema scan and temporary
projections of private Rust composites. Those allocations and the
open generic visitor dispatch remain a cost and a coverage gap.

## Profile declarations

[observed] The search for a free TLS slot, the scope map and a separate
Rust vector of boxed file and intent pairs are gone. K populates typed
KsDeclared rows, resolves the source, checks its byte ranges, interns it
and requests publication of a new Arc only on a miss. The guard swaps
three backing buffers via the TLS API. It can still unwind or restore
a previous set out of order. Two focused tests, the reduced comparison
and all 1,651 fixed rows passed. The current reservation can include
unselected source bytes. This over-allocation is an integrated cost
to measure, especially with a large declaration set. The adapter still
has to retain the public Arc roots.

## Published registry contracts

[observed] The shared live lookup takes a slot slice and a captured
view. Renaming our word-offset lookup avoids a duplicate declaration.
The shared vacancy is u32::MAX. The host now lends that value in
unpublished rows. Shared holder, batch, keep and mark projections
identify ranges in the dense backing. The reduced comparison matched
1,651 rows, 4,096 generated inputs per parser, 4,128 linear pixels
and 576 clips.

[observed] A probe of tick at u64::MAX previously trapped in K in all
builds. Rust wrapped with overflow checks off and panicked with them
on, independently of debug assertions. The optional fourteenth state
word selects checked arithmetic. A generation flag keeps a wrapped
zero mint distinguishable from a vacant slot. The matrix copies the
pinned tick body into a native test and checks the post-call count
and stirred flag for 0, 1,023, MAX-1 and MAX under all four settings.
It also rejected a mutant forcing unchecked arithmetic. We have not
established token uniqueness through a complete 64-bit holder cycle.

## Shared capture and platform queries

[observed] The shared lookup and capture use parallel key and handle
slices in insertion order. They supersede our private sorted index.
A lookup is now linear again. It still does not allocate a vector.
Acceptance reads actual answer bytes in order. The appearance selector
and fallback consume the shared KsWideValue channel offsets. Both K
tests passed. The reduced grammar and float run passed and the overlay
matched 1,651 reference rows including retained identity after a sweep.

## Typed row visits

[observed] K now dispatches paint and fallback variants, layers and
stop spans, box and glyph shadows, filter tags and symbol palettes.
A stale slot requests the diagnostic. A live slot supplies a clip
to the published settle operation. The retained K path projects
KsStyleProps and calls the shared row projection on defaults too.

The first build failed the Lean cutpoint check on ks_visit_rows.
Splitting the list walks by owner removed the five-loop cutpoint.
The ABI takes the nested KsVisit by reference. After correcting that
loan, all 37 RowValue discriminants and malformed range cases passed.
The seven mark tests and three traversal tests passed separately,
as did the reduced generated workload and all 1,651 Rust vectors.
Rust must still project private enum fields and deliver trait calls.
The longer projection can allocate several temporary vectors per
composite. The parser benchmark does not measure this cost.

## Profile frames and paint publication

[observed] The adapter now lends one thread-local set of columns.
K chooses a free frame, appends the name and source runs, restores
the saved index and compacts both runs and rows on guard drop. The
previous handle survives out-of-order destruction. The reduced run
matched 1,651 rows and 4,096 inputs per parser. The sweep missed an
empty declaration at full row capacity. The record slice lacks a
take method (LSR0107), so the generated Rust binding passes empty
loans. Both possible comparison edits on that line now fail.

[observed] A separate K test passed the published wire parser, paint
fallback and border publication through the authored table. In these
five Rust files an ordinary parse has no wire tag or border. The
handoff is a K consumer test. It adds no Rust substitution evidence.

## Automatic batches at counter wrap

[observed] The published KsWideThread distinguishes a batch starting
at zero from an absent batch. The previous dense representation lost
that distinction at counter wrap. One more u64 per holder records
presence. The next mint leaves that zero start intact. At a sweep an
unchecked zero beginning contributes MAX after subtracting one and
cannot reduce the minimum. The table projection supplies the holder
and open batch counts under the lock. All five focused holder tests,
three lifetime tests and six registry tests passed, including the
4,096-slot pressure case. The original full check was stopped during
the build to restart with these changes.

## Current sweep inventory

[observed] The [traces](oracle/mutation-traces.tsv) contain 564 trials
over 15 units. Of these, 537 failed immediately. Seventeen more failed
after focused corrections. Ten had equivalent observable behavior,
with the [reason for each](mutation-survivors.tsv). The three weakened
preconditions in handoff were probed through the actual ABI with a
column length mismatch and a count above capacity. One mutation lets
an early tag check return without a contract error. The other two
reach identical callee requirements. The control rejected all six
invalid calls. The 68-word holder rerun rejected 40 of 40.

The nine updated sweeps covered holders, registry, table, lifetime,
captures, traversal, marks, scopes and handoff. The final holder
layout required corresponding fixture sizes in registry and lifetime.
Their unchanged K sources retain the earlier trace. The current
positive controls and pressure fixture ran with the new sizes.
The historic six are color_parse, wide, profiled, reclaim, profiles
and declarations. The old wide vector SHA-256 was
`24ea1427716aa1e18abbd13f0097cd7362780298f795f0f42effaa973556dfbe`.
The expanded corpus SHA-256 is
`c6c784fb4be0bc7837e4d1927bf0aefdb81ae4b11c97336b364f5bc9bd2ba790`.
The [receipt](oracle/receipts.json) fingerprints current inputs,
including the focused production closure, compiler, vendor files
and traces. It is an inventory. It cannot retroactively certify an
identical historical build for the older traces.

## Shared group join and measurement

[observed] At integration 6af607bf61 the shared vendor selector still
fails in groups.py with `AssertionError: storage`. The production
manifest join of 114 files through the lead's production builder
passed declaration checks. Its SHA-256 was
`6f2910fe4b479bd9b2e351252273f6b0c08f6df9b2a7d5906dfd724d5d214ad5`.
On native64 and wasm32 Lean approved 9,589 sites with 4,457 residual.
This does not exercise other groups' adapters. The build with the
Rust tree absent reproduced the group source, static archive and
Wasm module byte for byte.

[observed] In the current [nine pairs](baseline.json), stock took
25.12 ms and the integrated overlay 34.49 ms per 100,000 calls
at the median. The repeated Rust control took 24.93 ms. Median
peak process RSS was 3,080,192 bytes for both measured candidates
and 3,063,808 for the control. The median paired slowdown was
36.85%, spanning 10.79% to 69.59%. The control moved 4.12%,
spanning -15.01% to 23.69%. These ranges are sample extremes.
The shared machine was busy. Keep the Rust implementation.

## Results on the shared contracts

[observed] The [overlay replay](evidence.json) matched 1,651 fixed
rows, five million seeded parser comparisons, 1,000,032 linear pixel
conversions, 576 clips and 16,384 generated transitions. It compared
the exact diagnostic lines for a stale read and a full table. Each
of O3, ASan with UBSan, Pilot and Wasm passed 114 tests. The production
build approved 1,626 sites and retained 845 checks per target.
All 32 base files matched snapshot 007. The four overflow and debug
configurations each passed four stock tick comparisons.

The stock and overlay workspaces each passed 153 exact-kernel-style
tests and 30 exact-svg-file tests. The suites reached twelve and two
bindings respectively. Separate probes exercised all 30. Skipping
each binding or erasing its return and edits changed the comparison.
Each per-binding consumer lost sensitivity when it replaced the
observation with the stock answer. All 50 targeted faults failed.
The three legacy methods additionally have [direct replacements](direct.json)
compiled into the real adapter, each selecting Rust after a real K
call. The group driver and the new direct stage were run separately
on the same library. The public probes for the remaining 27 do not
prove a literal in-method substitution for private records.

[observed] ABI guards checked room arithmetic and unchanged refused
frames at 2^31, 2^32-2 and 2^32-1 using numeric extents. These cases
do not allocate a string of that length. The native length conversion
still rejects a field of 2^32 bytes before K can see it. General CSS
input segmentation, a segmented text store, the full token cycle,
foreign identity, host cleanup and open trait dispatch remain open.
The four partial files stay partial. The existing legacy coverage
is for the portable slice domain. There is no adoption claim.

[observed] The repository gate passed budgets, 22 caps tests and
issue formatting. It reported `LLP references and metadata: spawnSync
python3 ETIMEDOUT` and `Gate exceeded its 60-second budget.` The
standalone checker passed 337 LLP documents and 2,549 references
in 83,050 files with zero errors and zero unchecked.
