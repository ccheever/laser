# Render core port study

**Type:** Research

**Status:** Draft

**Systems:** Exact3, Language, Compiler, Interop

**Author:** Codex

**Date:** 2026-12-15

**Related:** LLP 0042, LLP 0041, LLP 0040.001.000

## Experimental rule

[inferred] Keep shipping Rust. Compare optimized equivalent Rust, shipping
Rust and release K on identical input and output. Collect 21 rotated pairs
after warmup with a duplicate Rust control. Compare paired time ratios and
a deterministic bootstrap interval on the median. A range crossing parity
does not establish adoption. Rerun integrated paths after profiling.

## Builder defaults

[observed] The first slice uses the actual scheduled_pass_builder_example
expression from tests/suite.rs and both constructors, with seeded raw color
words, optional clears and reads of lengths 0 through 5. The Rust oracle
links the stock crate. The caller owns the static strings and matrix data.
K owns the new pass and the two edits. Test output includes every word of
the value layout. The first suite does not inspect private post data through
the Rust public interface. No full test file is covered by this slice.

[inferred] Measure construction, clear and reads at the section boundary,
with a checksum over the returned fields. Record type sizes and allocations
alongside raw times. This leaves frame validation, dispatch, allocation and
GPU command ownership to the integrated measurement.

## Dependencies and reviews

[observed] The vendor tree is a byte copy of provider K sources selected at
471fed02. No local dependency function was needed for the builder slice.
A native consumer imports RcScheduledPass from types.lsrk without a join.
The replay test and record-valued calls between modules still need a join.

[observed] Astra 6.3, Fable and Neon seats remain open. The lane brief
forbids reviewers, agents and remote execution. Assessments here are
author-only. No compiler modifications or shipping changes.

[observed] [Initial samples](oracle/schedule/defaults.csv) on Apple arm64,
250,000 passes per arm, 21 rounds after three warmups. K made three ABI
calls per pass. The shipping inline API and equivalent compact Rust builder
produced equal checksums. K was 691.2% slower than shipping Rust (95%
percentile bootstrap range +649.4% to +717.2%) and 215.4% slower than
compact Rust (+208.9% to +218.0%). The duplicate shipping control moved
−1.55% (−9.20% to +0.09%). The inline Rust row was 224 bytes. K and
the equivalent Rust row were 116 bytes each, excluding the lookup tables
for referenced names and matrices. No heap operations in timed loops.
The rows have different representation costs and optimization visibility.
A section baseline cannot predict integrated time.

[inferred] Keep the value operations for composition in K. Profile one
crossing per batch in a later integrated optimization pass. No syntax
change for the builder itself follows from a slow exported call.

## Schedule

[observed] The remaining builders, target and camera selectors, step
refusals, overflow-safe tile bounds and projection now live in K.
The joined 24 functions passed Lean at 20/20 sites. All 311 vectors
matched in three native test arms and on Wasm. One extra admission test
checks fabricated tags and short output storage. All 28 individual edits
failed an output test. The private harness imports the pinned schedule.rs
by path. Its Pass and PipelineId carriers expose the fields needed to
reach private methods. The refusal sink records E0258 and the offending
dimensions. The actual assertion messages for step selection determine
the two distinct rejection codes. The screen denominator mirrors
view.rs ORTHOGRAPHIC_DEPTH while the values group is pending.

[observed] [Screen samples](oracle/schedule/projection.csv) use the same
250,000 finite, positive inputs in each arm, 64 output bytes per call and
no allocation. The Rust comparison imports the shipping private function.
The second Rust arm writes bit patterns into a caller slice. K was −24.08%
relative to shipping (bootstrap interval −24.43% to −0.25%) and −26.50%
relative to the slice arm (−26.80% to −17.91%). Control −0.02%
(−0.09% to +4.59%). No adoption decision follows from this short run
or a shared host. Refusals are compared outside timing.

[inferred] Static methods translate cleanly to explicit K edits. Integer
tags and matrix indices retain the caller's borrow without copying
matrices. Field lists in a 31-field constructor are unwieldy. Keep the
checked constructor local. The existing shared layout importer suffices
for native consumers. Prefer the existing record-signature proposal in
LLP 0040.001.000 to a new language extension for this example.

## Depth fitting

[observed] The declaration table has 13 words. A fit borrows at most
68 camera words and 1,345 tile words. K publishes the count last and
owns admission, placement and failure order. The original vector may grow
dynamically. This trial uses a fixed 5,652-byte maximum for cameras and
tiles in a frame loan, even with no tiles. The declaration costs 52 more
bytes plus external names. The change moves allocation to bounded frame
storage. No successful mutation or refusal requires heap work within K.

[observed] 189 declarations, 78 ordered updates and a final comparison
of all 64 published tiles passed on all three arms and Wasm. Rejected
declarations keep sentinel memory. Invalid targets precede capacity and
capacity precedes rectangle validation. A short loan can be retried.
Private tests exercise short storage and invalid caller tags separately.
Lean approved 75/75 sites after explicit stride bounds. Reproducers of
the initial residuals are in the lane BLOCKERS.md.

[observed] The c1d03708 merge updated the providers. Refreshed game/core,
gpu/manifest and gpu/device byte copies. No runtime calls to a provider are
needed by either module. The scratch check can build only K with its build
argument and an empty RUST_TREE.

## Integrated workload and measurement rule

[inferred] Compare 1,000 steady hostless frames per sample with a depth
camera, four atlas tiles, a linear pass and a screen pass. Use the original
renderer and the adapter build with the same optimized Rust toolchain,
overflow checks and codegen units. Compare the encoded first and next
ten frames by digest and length and the sum of command and byte counts in
the timed loop. Rotate Rust, adapter and duplicate Rust processes for
three warmups and 21 samples. Collect child peak RSS with wait4. Include
startup in RSS only. The five depth fits do no vertex work, so these
measurements cannot predict full-game throughput or GPU time.

[inferred] For the fit-only measurement run 20,000 frames with one camera
and eight tiles into newly initialized storage. Use equivalent Rust with
the same bounds, word copies and fixed capacity, the K ABI, the original
Rust Vec and a second stock run. The measured loops include initialization
and drop. Compare the last two sections with the same paired bootstrap
rule as the first. Keep all regressions.

[observed] In the [first frame pairs](oracle/schedule/baseline/frame.csv)
the integrated adapter cost +36.0% versus shipping (+28.1% to +39.5%).
The duplicate stock control moved +10.1% (−0.8% to +18.7%). The first
runs overlapped the adapter test job. Median peak resident bytes are
reported with the follow-up. The [fit](oracle/schedule/baseline/fit.csv)
cost +138.4% versus shipping (+118.5% to +183.1%) and +0.20% versus
matched Rust (−0.62% to +1.68%). Stock allocated a Vec for eight
88-byte tiles, with two camera rows of 136 bytes together. Preclearing
5,652 bytes for every frame is a candidate cost even at low occupancy.
The matched fixed-buffer comparison does not establish parity.
The [builder](oracle/schedule/baseline/builder.csv) and
[screen](oracle/schedule/baseline/screen.csv) repeats keep the same
directions, with the screen interval now spanning zero. Retain Rust.

## Separate integration pass

[observed] The [repeat](oracle/schedule/repeat/frame.csv) followed test
completion. Its median paired frame delta was +32.16% (95% bootstrap
interval +25.53% to +47.36%). The duplicate control was −0.31%
(−6.74% to +2.12%). All three median process peaks were 3,522,560 bytes.
The [builder](oracle/schedule/repeat/builder.csv) cost +705.10% versus
shipping and +210.77% versus compact Rust. The [projection](oracle/schedule/repeat/screen.csv)
cost −24.16% and −26.69%. The [fit](oracle/schedule/repeat/fit.csv)
cost +136.50% and +0.48%. The latter interval spanned −2.18% to +5.13%.

[observed] The [profile](oracle/schedule/calls.csv) counts entries in
the generated bindings, separately from timed binaries. For 1,011
frames including warmup and encoding it found 65,716 calls. There
was one registration call and 65 per frame. Four tile chains with
six calls each and one camera chain with four account for 28. Target
extent alone accounted for eleven more. The counter does
not measure time spent in each function.

[observed] I tried inline hints on the fourteen frequently used Rust
conversions and builder wrappers. The [frame delta](oracle/schedule/inline/frame.csv)
was +35.84% (+24.81% to +43.00%). Control +4.04% (−10.23% to
+10.36%). I removed the hints. The [screen result](oracle/schedule/inline/screen.csv)
swung to +1.55% versus shipping, even though the conversion hints only
affected the frame build. Single short runs on this host are weak
evidence for a win.

[observed] rc_fitted_pass now composes the original K builders locally.
The scratch phases adapter forwards grouped arguments. The caller still
chooses names, order, clear policy and fault injection. A plain camera
or tiled pass takes one crossing. The [new profile](oracle/schedule/composed-calls.csv)
found 42,463 calls, one at registration and 42 per frame. It includes
5,055 entries to the new operation. All twelve extra Rust chains use
the same private schedule source at the pin. They compare every field,
including a non-clearing tile, a clearing tile and raw rectangle values
whose validation belongs to a later operation. No additional allocation,
shared declaration or validation shortcut is needed.

[inferred] The compact builder comparison fuses writes into a single
non-inlined Rust call. The shipping builder permits the optimizer to
eliminate intermediate values. Each K edit in that microbenchmark
still crosses the ABI. The fixed-buffer Rust fit intentionally uses
non-inlined functions. The Vec comparison includes growth and drop.
Both are useful costs. Neither isolates instruction throughput. For
the integrated workload the stock implementation is also the equivalent
Rust renderer. Both use the same public producer, fitting inputs and
frame workload. An independently optimized renderer using the compact
ABI for the entire scene does not exist. Capture it when the remaining
owners join. Do not extrapolate this hostless case to GPU rendering.

## Interfaces and proof cost

[observed] At dc92ac9 the native units import the same RcTile and other
plain integer declarations. Passing rc_validate_tile_rect across files
uses scalar arguments. An imported function with an RcTile argument
still gives LSR0203. Joins for the ABI, tests and Wasm use one schema
and the ordered bodies with the local imports resolved. The trial uses
no external helper implementation. RC_SCREEN_DEPTH now supplies both the schedule and the values group. All 57 vendor files were compared byte for byte with
the four providers after merging 4c2a6677. No provider K code enters
the measured section.

[inferred] The small [stride proof proposal](stride-bounds.rfc.md)
would eliminate redundant upper-bound branches. A compiler change
should first pass the stated negative cases. The existing record
imports proposal covers the other limitation. Keep both documents
local to this study under the lane's write fence. Neither change is a
condition of the experiment.

## Final correctness and ownership check

[observed] The [recorded run](evidence.json) verified 28 functions
with 81/81 sites approved and zero residuals. The nine tests agreed on
native release, sanitizer with forced checks and Pilot. All nine ran in
Node on Wasm. The oracle compared 27 default constructions, 76 pass
chains, 136 tile checks, 84 projections, 189 declarations and 78 ordered
fit operations. A separate comparison checks all 64 final tile rows.
Each of 54 seeded changes caused an output test failure. Short loans,
invalid tags, unchanged sentinels and retry behavior are checked in K.
The replay checks the branch result and visible state. It does not
prove that every unexpected caller representation is impossible.

[observed] The original Cargo suites passed 500 render-core tests and
236 game-2d tests through the two replaced files, with eight and two
ignored respectively. The selected post suite case exercised effect
steps. All four lit_scheduled cases ran unchanged through the runtime
adapter. Rust still owns frame ordering, view lifetimes and scene
execution. The source-file claim is limited to the schedule and
depth_fit bodies. None of the other 51 sources or 74 test and fixture
files receive credit from these runs. A missing compile-time binding
for user-defined Rust const expressions limits adoption.

[inferred] The bounded loan makes publication and retirement visible.
It also increases per-frame reserved capacity when few tiles are fit.
Keep ownership in K. For the full join, consider reusing frame storage
and resetting presence bits and count only. Prove stale rows invisible
on refusal, cancellation and producer changes before timing that option.

## Decision after composition

[observed] The final samples below use the composed adapter. Each cell
gives the median of within-round time deltas in percent and the 95%
percentile bootstrap range from 10,000 resamples. Negative is faster.
The section rounds rotate four arms. Frames rotate three processes.
They run on a shared arm64 Mac with the pins in evidence.json.

| Raw samples | K vs shipping | K vs equivalent | Duplicate shipping vs shipping |
|---|---:|---:|---:|
| [250,000 builders](oracle/schedule/composed/builder.csv) | +705.68 [702.32, 709.09] | +211.01 [209.80, 211.86] | +0.02 [−0.12, 0.27] |
| [250,000 projections](oracle/schedule/composed/screen.csv) | −10.51 [−24.01, 0.06] | −26.50 [−26.82, −11.01] | −0.16 [−3.67, −0.03] |
| [20,000 fits](oracle/schedule/composed/fit.csv) | +194.43 [177.36, 207.41] | −0.31 [−1.40, 0.19] | −0.27 [−0.72, 0.00] |
| [1,000 hostless frames](oracle/schedule/composed/frame.csv) | +25.15 [19.92, 32.51] | Same stock workload | −1.17 [−3.84, 0.90] |

[observed] Median sample times for the frame were 1,364,458 ns stock
and 1,702,292 ns integrated. Median process peaks were 3,522,560 bytes
in all three arms. RSS includes the runtime and allocator and cannot
distinguish small changes in scratch use. The eleven encodes produced
41,247 bytes and digest 17904556783322249201. The timed loop checksum
was 2,382,000 in every arm. A digest and command counts give weaker
evidence than full byte equality across all 1,000 frames.

[inferred] Keep the composition in the experimental adapter. Its
measured call count fell by 23 per frame. The independent timing runs
have overlapping intervals, so they cannot attribute a speedup to
composition. Builders, fits and the integrated path regress versus
shipping. The projection interval crosses zero. The close matched fit
result also crosses zero. No adoption or parity claim follows. Retain
shipping Rust and repeat the full measurement when the other eleven
owners have joined.

## Shared import experiment after dispatch

[observed] At dc92ac9 the generated native consumer in oracle/imports.py
imports the complete types.lsrk unchanged. It constructs each record
with distinct field values, echoes it through a locally defined exported
function and checks every result field. The native release Lean build and
98/98 three-arm tests passed for all 484 fields. The test exercises a
local function with an imported type. A cross-file function that itself
takes or returns a record still triggers LSR0203. Explicit native64 and
Wasm targets require standalone sources. See BLOCKERS.md for reproducers.

[inferred] Use the frozen declaration directly for native record imports
and scalar or slice calls. Keep the ordered join for record arguments,
record results and both explicit targets. The root check compiles a
single schema and production bodies in manifest order. Group checks run
in disposable copies to leave each group's evidence under its writer.

## Whole frame with storage

[observed] The 378c10b8 production join includes the list, mirror and
the first pose units. The frame harness has no moving instances and no
draw-list edits. Its K binding profile (oracle/schedule/with-storage-profile.csv)
recorded 7,077 drains and 7,077 acknowledgements in setup plus 1,011
frames, with zero uploads. Skip borrowing an empty prefix when the K
descriptor publishes zero dirty entries. Nonempty drains still require
K acknowledgement after the callback returns.

[observed] oracle/schedule/with-storage-base and after-drain retain
raw samples and the builder, screen and fit reruns. Before the change
the frame estimate was +29.14% [−35.56%, +78.48%] with the duplicate
Rust arm at +31.72% [−24.54%, +82.59%]. After the change, +14.72%
[+12.37%, +19.53%] and control +4.39% [−1.15%, +9.27%]. Median peak
RSS was 3,522,560 bytes for shipping and 3,604,480 for the integrated
run. All checksums and command bytes matched.

[inferred] Baseline noise precludes attributing a specific percentage
improvement to the change. The post-change regression still rules out
adoption. The storage group study measures actual list edits separately.

## Pose provider at e1c90be60

[observed] The provider's vector, mix, scalar, shader helpers and
generated definitions supply all 27 functions reached from the
two pose math calls. The vendor files remain byte copies. The join
uses the transitive closure so the unrelated shader parser and its
data dependency stay out. All selected names resolve under 378c10b8.
No stand-in is used. Record-bearing and nested floating-point values
remain local to the joined source. The designated Rust toolchain
is 1.100.1. The oracle compares all ten words after admission and
interpolation, including signed zero, negative quaternion signs and
differences which would overflow ordinary interpolation.

## Mutation audit at 378c10b8

[observed] The coordinator's kmutate sampled 40 changes in each of
17 implementation files. Each command rebuilt the changed K with
--release --lean for WebAssembly and ran the checked-in vector replay
through Node. The 680 results in oracle/kmutate.tsv include compile
refusals. Of these, 612 were refused and 68 survived. Each remaining
change has an explanation in mutation-survivors.tsv. The private
0xfffffffe dirty limit is equivalent at the publication boundary
only. An extra word in uncommitted scratch is never consumed.
The handwritten mutations require an actual failed test and are
counted separately.

[observed] Additional checks now cover a two-element heap, nested
intervals, a single changed pose buffer, partial strides, malformed
edit plans, allocation conversion, stale slots, a full directory,
a zero-length write at the logical end, and the last camera. The
maximum valid directory needs an eight MiB loan. The extra check runs
directly through the generated Wasm export in storage/oracle/wasm.js.
The first combined run after changing mirror fill failed because the
new_cells mutation still referenced the removed loop variable i.
Its replacement now uses cursor and must fail by replay.

## Joined tree and owner measurements

[observed] See [the storage results](storage/research.md#indexed-poses-and-full-walks)
for independent list, mirror, slot and settlement workloads. The
[joined frame](oracle/schedule/with-index-frame/frame.csv) regressed
44.34% against shipping with a 95% paired interval of +17.94% to
+47.39%. The duplicate Rust control shifted by +1.55% with interval
−11.92% to +15.50%. Median peak RSS was 3,522,560 bytes for both
Rust arms and 3,571,712 for K. The frame has no live owner churn.
The [builder](oracle/schedule/with-index-frame/builder.csv),
[projection](oracle/schedule/with-index-frame/screen.csv) and
[fit](oracle/schedule/with-index-frame/fit.csv) runs preserve all
21 pairs as well. Keep shipping Rust.

[inferred] Passing descriptors by value and editing the backing by
loan preserves the provider's layout. The index provider is the only
source of residual checks. A checked six-word node view would make
the offsets explicit and let the verifier reuse one bounds proof.
The existing stride proposal covers checked offsets. Requiring every
adapter to hand-code the same split creates an additional opportunity
to lose a guard on the second word. No compiler change was made.


[observed] The index audit first left a short-loan mutation in place.
The callee also refused the short loan, but changed the old payload
id and comparisons on the return path. The revised test requires the
header to be unchanged apart from code 12. The rerun rejected both
edits. Four surviving checks at index.lsrk line 64 follow successful
removal of a full six-word node. Two at walk.lsrk line 31 follow a
guard requiring the chunk and predecessor width to be zero together.
No generated change to owners.lsrk survived.

## Full sparse ownership and scoped routing

[observed] The final join on 95645d51d contains the sparse directory
transaction and view-key routing. The [frame pairs](oracle/schedule/routing-frame/frame.csv)
show a +28.50% median time change against shipping with 95% interval
+15.80% to +30.95%. The repeated Rust control moved −5.68% [−12.12,
−1.25]. Median peak RSS was 3,522,560 bytes for shipping and the
control, 3,538,944 for the adapter. The raw builder, screen and fit
samples are in the same directory. [Storage measurements](storage/research.md#page-ownership-and-boundary-call-profile)
include matched and shipping Rust, profile and reruns. Keep shipping
Rust for this experiment.

[observed] Native unchanged record imports supported all 98 exported
read-only SlabViews and editable record slices. The harness copied
every field and rejected 196 empty loans. Both the native and joined
Wasm probes proved 392/392 sites. A helper import with a SlabView
argument failed LSR0203. A Slice[u32] control compiled. The limitation
and remedies are in BLOCKERS.md. The [derived length proposal](tail-length.rfc.md)
addresses the repeated bounds tests in sparse storage.

[observed] The updated generated audit covers 680 changes across 17
files. It rejected 612 with 68 equivalent survivors. The sparse tests
now require refusal before mutation with a short loan and preservation
of surviving instance pages. Deleting an absent page while another
page is present has its own vector. The routing survivor assigns the
same length when the two lengths are equal.

## Supplemental native readbacks

[observed] The [six additional tests](oracle/adapter/readbacks.json)
used the same archive as the [routing overlay](oracle/adapter/routing-integration.json).
The four-event sprite and tile check visited 28,561 paths, or
114,244 events. Both counted GPU paths ran on Metal. The unmodified
Rust and overlay runs emitted identical target frames and counted
frames for the ordinary and seeded exporter, plus 2D packets at
zero and 16,384 particle slots. All 64,236 bytes matched. These
are additional integration checks. The ledger gives no new file
credit for these cases and the default ignored counts remain unchanged.

[observed] The update to WORKAROUNDS through R8 was checked against the
production join. It contains no Unicode lookup and no platform C math
calls. The active game-math dependency uses the correctly rounded IEEE
binary32 square root instruction, matching the Rust game-math sqrt
entry. The unused manifest copy of base 001 text flagged by ADOPT-005
is outside the joined subset. Revisit it before enabling a text consumer.


## Shared record array ABI

[observed] The exact 13,317-byte standalone Wasm probe built by the
combined check also ran in Node. It copied all 484 fields of 98
records. Empty input and output were independently refused for each
record. The script checked the destination guards and compared the
field bytes with their source. Padding has no contract. The independent
rebuild and replay generated identical Wasm bytes. See
[results and hashes](oracle/record-loans.json) and
[the probe](oracle/record-loans.js). This validates the exported
record rows on this layout. It does not unblock imported K functions
with SlabView arguments or a callback that expects owned Rust keys.


## Camera and value integration

The [values study](values/research.md) records the camera baseline,
footprint and adapter limits. The shared provider now supplies gm_tan,
gm_q_rotate and the scalar helpers directly. The UTF-8 decoder comes
from base 005. Reuse gd_refusal and gd_argument for receipts. The
generated binding overhead continues to matter for one point per call.

## Shader selection and assembly

See the [keys study](keys/research.md) for the decoder corpus and the
three-arm timing. A faster precomputed assembly path than the shipping
builder still trails allocation-matched Rust. The provider implementations
of SHA-256 and FNV-1a are used unchanged.

## Spatial geometry and cells

[Spatial results](spatial/research.md) include both Rust baselines,
the halo needed for clip cancellation, cost of retaining a cell and
a proposed fixed-extent borrow experiment. The observer and backing
store remain on the Rust side of the seam.

## Asset transfers

[Asset results](assets/research.md) compare both index widths with
shipping and specialized Rust and record the memory costs of promotion
and layer replay. Keep the specialized Rust gap in the integrated
profile plan.

## Records and clipping

[The records comparison](records/research.md) includes a distinct-key
flat Rust baseline, the original tree, and independent probes for the
counted-work and generational release laws.

## Producer and registration

producer/research.md compares both Rust mip implementations, the
cost of the level array and the unsigned conversion proposal.
The splice generator compares one million valid Rust strings,
including controls, repeated closers and non-ASCII scalars.
The original API takes a String, so invalid UTF-8 is outside its
domain. Callback and retained-resource ownership remain open.

## Device commands

device/research.md records the distinct-span regression, heap and
stack costs, extra declaration cases and the proposed compaction
loan. Keep the host device as the executor. The GPU maps still
need a common K owner with the frame producer.

## Shelf arrival

arrival/research.md compares the ordered carrier to KeySet and an
optimized Rust batch. Both memory use and the large regression
against a sorted batch need a separate optimization pass. The
owner comparison and callback boundary are in BLOCKERS.md.

## Seat, notification and marked-page decisions

sync/research.md compares direct callbacks with packed ranges.
The overlay uses the unchanged mesh/model.lsrk provider for the
limit test that refuses before any render-core entry. Only its
gmsh_limit definition is linked. The original limit error is
raised with the returned arguments. Cargo uses a fresh integration
target to avoid a path-dependency artifact predating the receipt
adapter. Bypass witnesses are mandatory for both affected entries.

## Pass integration

[The pass study](passes/research.md) records signed indexing,
depth sorting, raster and post findings. The key microbenchmark
excludes marshaling and sorting. Both comparisons regress.
Retain Rust until the order owner and its producer and device
dependencies can be measured as a unit.

## Frame preparation

[The frame study](frame/research.md) covers the two schedule
representations, scratch memory, bounds proofs and the comparison
which reverses when Rust receives the same precomputed flags.


## Profile of all thirteen groups

[observed] The [instrumented run](oracle/calls-all.csv) counted
182,126 calls to 59 of 284 exported rc_ functions while setting up
and rendering 1,011 frames. The release renderer asked the K fault
query 55,646 times. Scope packing followed with 16,184 calls, then
target extent with 11,121. These are call counts, not CPU samples.
The workload fits a depth camera and four shadow tiles, draws to
a linear target and presents a screen pass, with no vertex work.
It exercises neither active development faults nor busy producers.

[inferred] The pinned renderer gates fault reads with a compile-time
configuration. An optimized Rust build sees the disabled switch and
can eliminate the entire expression. Passing that constant across an
opaque function call can hide it from the optimizer. Test the effect
of moving just the compile-time gate back to the caller. Keep both
the original K path and an out-of-line Rust control on the same
inputs. The trial applies to the benchmark only. Development and
seeded checks retain their K calls.

## Full frame timing and gate experiment

[observed] The [joined frame](oracle/integrated/frame.csv) took
47.30% longer than shipping Rust (paired median over 21 rotating
triples after three warmups, bootstrap 95% interval +46.51 to
+51.60%). Each arm timed 1,000 steady frames. Median sample times
were 1,249,250 ns for Rust and 1,765,209 ns for the adapter. The
duplicate Rust control moved −1.35% [−10.47, +1.30]. Median
process peak RSS was 3,506,176 bytes for shipping, 3,604,480 for
the adapter, and 3,522,560 for the control. The matching encoded
length was 41,247 bytes. The two checksums were 17904556783322249201
and 2,382,000. These checks cover the first eleven encoded frames
and the steady command and byte counts. They do not measure pixel
generation, geometry throughput or the cost of a full K renderer.

[observed] A [separate experiment](oracle/integrated/delivery.csv)
kept the other K calls unchanged. A separately compiled Rust entry
used the same two mask words, tag and enabled bit. The alternative
K call site used the original compile-time gate before calling K,
so the disabled delivery query disappears. Both alternatives agreed
with the K entry on 33,280 decisions. The timing run rotated five
processes through five warmups and 25 measured rounds. Every output
matched the same frame digest, byte count and checksum.

| Arm | Reference | Median time change | 95% interval |
|---|---|---:|---:|
| Original adapter | Shipping | +51.06% | +40.05 to +60.88% |
| Gated adapter | Shipping | +47.30% | +39.35 to +55.06% |
| Gated adapter | Original adapter | −2.02% | −6.99 to +1.29% |
| Original adapter | Rust query in the adapter | +1.23% | −1.50 to +3.66% |
| Gated adapter | Rust query in the adapter | −0.06% | −5.51 to +3.93% |
| Second shipping process | Shipping | −4.56% | −12.11 to +6.14% |

Median peaks in bytes were 3,522,560 shipping, 3,604,480 original,
3,588,096 gated, 3,571,712 with the Rust query and 3,522,560 for
the duplicate control. RSS includes startup. Measurements on this
shared host include scheduler noise. Intervals are percentile
bootstraps of the paired time ratios from 10,000 resamples with seed
401. The frequent fault query did not explain most of the frame loss.
Leave the experiment in the benchmark harness. The default overlay
still calls K. Equivalent Rust for this experiment differs only at
the fault query. A compact Rust replica of the entire joined renderer
does not exist, so that larger comparison remains unresolved.

### Repeated section comparisons

[observed] The same command reran the following section tests. The
first two comparisons use the K section and optimized Rust. The
last compares each storage adapter with shipping Rust. Values show
the median percentage change in elapsed time with paired bootstrap
95% intervals. Lower is better. Each link contains raw triples or
larger rotations with the control. Layout sizes remain as reported
in the earlier sections and the [storage study](storage/research.md).

| Workload | K vs shipping | K vs equivalent | Integrated vs shipping |
|---|---:|---:|---:|
| [Builder](oracle/integrated/defaults.csv) | +699.92 [663.95, 709.33] | +210.98 [208.87, 214.24] | — |
| [Projection](oracle/integrated/projection.csv) | −2.75 [−5.56, 0.84] | −12.98 [−17.07, −10.44] | — |
| [Fit](oracle/integrated/fit.csv) | +110.92 [57.25, 191.08] | +0.59 [−0.72, 5.31] | — |
| [Mirror](oracle/integrated/mirror.csv) | +232.25 [232.00, 233.27] | +846.21 [845.75, 848.14] | +259.63 [259.24, 262.23] |
| [Order](oracle/integrated/order.csv) | −17.19 [−20.95, −14.53] | +59.23 [56.26, 62.08] | −16.08 [−20.72, −14.72] |
| [Fragmented](oracle/integrated/fragmented.csv) | −57.99 [−62.40, −52.96] | +55.62 [24.77, 70.48] | −60.26 [−64.36, −54.81] |
| [Settlement](oracle/integrated/settlement.csv) | +74.44 [69.83, 76.82] | +78.45 [77.24, 79.92] | +199.93 [192.50, 206.33] |
| [Owners](oracle/integrated/owners.csv) | +16.09 [9.23, 22.08] | −6.51 [−9.05, −4.48] | +18.49 [7.73, 21.80] |

[inferred] Order and fragmented pages improve on the current
implementation, while the equivalent Rust kernels are faster. The
opposite ranking for owner updates reinforces the need to compare
both. The schedule, mirror, settlement and full frame results rule
out adopting the port. No independent review was possible in this
lane.

## What the final trace can establish

[observed] A panic-expected test called rc_layout before raising the
expected diagnostic. The same happened for rc_refusal_name. Returning
an error before the call could also panic. Counting those two runs as
successful fault detections would therefore overstate the evidence.
The [direct probe](oracle/adapter/direct.rs) checks all ten expected
names by length and contents before refusing each early return in a
fresh process. These two comparisons cover the name encoders. The
public refusal enum, sink callback and panic delivery remain Rust.

[observed] The combined frame build and the refreshed provider build
produced the same K source and static archive. The six supplemental
packets from the latter build matched the Rust packets and the prior
[recorded hashes](oracle/adapter/readbacks.json). This checks the
device outputs for the selected cases. It does not transfer ownership
of the host queues, borrowed handles or callback lifetimes.

## Update 6 registration

[observed] The old header design described name and declaration
offsets. Changing it would break a consumer that imports the
original types file. A separate 16-byte row now carries identity,
slot and five selectors, and a four-byte state controls the writer.
The row is retained inside the existing slot. The Rust adapter
lends the record to K and has no independent mutable flags. Each
accepted producer publishes its request after key validation.
One request affects the writer for all subsequent frames. Shader
splicing and selection depend only on the individual registration.

[observed] Cross-file edits avoided the scalar expansion needed for
the previous bridge. Making every public helper an export when
flattening a graph failed on an arena loan. The actual sibling
test checks the loan in its intended scope. See BLOCKERS.md. A
selector mutation initially survived because valid calls cannot
exercise a precondition failure. shared/edges.js calls the Wasm
entry from the host and checks status and every borrowed byte on
either side of the boundary. It caught all five changes that
weakened the bounds. The shared sample now refuses all 54 changes.

[observed] The first Rust integration produced E0425 and E0609 on a
slot variable in renderer/world.rs, E0308 on the frame colour format
and E0433 on the binding alias in renderer.rs. Qualifying the call,
preserving the slot expression and naming the output buffer separately
fixed these. Reusing a scratch rlib name after a binding edit caused
E0463 for exact_game_core. Rebuilding its data dependency fixed the
trial. The full driver uses a separate target and binding identity.
The original four displayed tick tests passed. Five independent wrong
results reached the expected shader or byte diagnostic. No change to
a test program was needed.

### Cost of the shared writer at 335a4d45

[observed] The [writer experiment](oracle/integrated/seam6/uniform.csv)
feeds the same 336 bytes, tick and phase to the pinned Registrar
callback, K and an optimized Rust slice implementation. The two Rust
implementations use the actual pinned tail expression. Each arm
writes 131,072 times to an opaque sink per round. The checksum and
final bytes matched across three warmups and 21 measured triples,
rotating first position. Percentages below use the median of the
paired changes, with percentile intervals from 10,000 bootstrap
draws. Times include the generated binding where K is called.

| Cost change | Median | 95% interval |
|---|---:|---:|
| Writer vs shipping Rust | +76.95% | +57.78 to +94.89% |
| Writer vs checked Rust slice | +69.51% | +50.33 to +87.42% |
| [Ordinary frame](oracle/integrated/seam6/frame.csv) vs shipping | +59.54% | +21.09 to +192.07% |
| [Time requested](oracle/integrated/seam6/timed.csv) vs shipping | +74.17% | −37.12 to +150.59% |

The complete frame exercises the same hostless rendering path
as the earlier study. Only the second configuration registers for
displayed time. Both use the same original producer and renderer
API on the shipping and integrated builds. The duplicate shipping
process varied by +7.12% [−5.11, +50.67] and −17.54% [−70.61,
+30.51]. The host was busy. The interval on the second configuration
does not resolve parity. There is no independent optimized Rust
rewrite of the entire renderer. The section's slice control isolates
only the encoding work. The earlier stand-alone sample is retained
in oracle/integrated/uniform.csv.

K stores a 16-byte registration header with identity, index and five
flags. In the original those values occupy a u64, u32, four bools
and an optional 8-byte static reference. The K session writer occupies
four bytes in place of an eight-byte hook. Aggregate slot padding
can absorb the difference. Each timed writer uses the same 352-byte
stack buffer. Median process peak RSS for the ordinary frame was
3,637,248 bytes for the join and 3,522,560 for shipping. With time
requested the measurements were 3,637,248 and 3,555,328 bytes.

[observed] A separate [call census](oracle/integrated/seam6/profile.csv)
found 189,211 calls to 64 of 290 rc_ entries including 7,077 calls
to the writer in 1,011 ordinary frames. Fault queries accounted for
55,646 calls. The run counts calls without assigning durations.
The plain writer now also copies the prefix. A useful optimization
experiment would lend the destination command bytes to a single
K encoder, conditional on the device owner's publication contract.
Keep the per-call length checks and the exact refusal and output
tests. Keep shipping Rust. This lane permits no reviewers. Astra
6.3, Fable and Neon remain open.

## Producer subscriptions at 335a4d45

[observed] The previous deadline vector and two optional pointers
are gone. A registration owns a 16-byte numeric link. The list roots
occupy 16 bytes where the Rust Vec header occupied 24 plus 16 per
subscriber. The two original per-slot hooks occupied 16 bytes.
A known predicate selected by name handles inclusive tick comparison.
A stored subscription selects the action. A dynamic producer can
observe calls, so a batch that evaluates every deadline first would
violate short circuiting. The adapter returns to the host only to
obtain the requested producer's answer.

The [dispatch benchmark](oracle/integrated/hook_section.csv) rotates
the original vector algorithm with a dynamic callback, the joined
K walk and a Rust implementation of the same links. Each sample
performs 65,536 queries with sixteen producers and eight subscribers.
The matched digest covers both misses and inclusive hits. K took
211.66% longer than the vector (+210.19 to +212.80%) and 79.51%
longer than the Rust links (+78.98 to +81.23%). This projects the
dispatch work into a small dynamic producer. The complete call also
involves seat, presentation and frame state. Investigate whether
the next callback can run in K without observing additional producers.
The 40 sampled source changes all failed. A first edge test used a
raw data address for a Wasm slice. Passing a pointer to the two-word
descriptor fixed the harness.

## Producer Store at 335a4d45

[observed] K now chooses the least free record and the trimmed prefix,
using the existing free-run implementation. A lease retains generation
and length in eight bytes, the same as the Rust pair. Its scope user
map is still external. Never truncate the generation vector with the
visible mirror. On exhaustion the lease and runs stay unchanged.

The [metadata benchmark](oracle/integrated/lease_section.csv) times
131,072 loans and releases over 256 rows. Each comparison checks the
same issued generations and final states. K took 184.08% longer than
the original tuple operations (+180.12 to +186.18%) and 181.31%
longer than checked Rust record edits (+179.95 to +185.78%). These
are projections of the operations, excluding the allocator, bytes and
user maps on all three arms. Three binding crossings per round trip
make a single loan and release a poor performance unit. Group leasing
and free-run edits in one call once user references are also available.
Of 30 sampled edits, 29 failed. Changing the extent comparison to
strict inequality changes no returned value at equality.

## Slot lookup at 335a4d45

[observed] The dense producer order is independent of look order.
Insertion shifts a sorted numeric prefix during registration. A
lookup takes at most 32 halvings. A producer callback still owns
its payload and its moved Owner values. The shared table occupies
24 bytes, plus a 24-byte host Vec header and 16 bytes per reserved
row. The original Rust KeyMap header alone occupies 112 bytes.
Capacity and node storage matter. Header sizes alone establish no
total memory advantage.

The [lookup benchmark](oracle/integrated/slot_section.csv) uses
131,072 queries, half hits and half misses, over 64 routes, with
setup outside the interval. K was 69.59% slower than the actual
shipping KeyMap (+40.65 to +70.90%) and 237.76% slower than
optimized Rust binary search on the same numeric layout (+198.85
to +253.11%). Compare a batched lookup against the same two controls
before changing representations. The simple duplicate check during
registration is linear. This workload tests query cost only.

The first sample refused 35 mutations, timed out once and retained
four altered invariants. With a bounded search the next sample
refused 38 changes without a timeout. Both surviving edits change
proof annotations only. The original and both mutants produced
the same Wasm SHA256, eb5762ceb2913f51a4336b28361a21466037196ddf9a8052ea18e2cfa3812910.
Both retain the original runtime predicates. Neither strict
invariant should be adopted because the cursor starts at the
upper bound.

The local integration merge at 549c1a092f changed two game/data
files and the mesh provider. This build uses their unchanged copies.
The new private reader field and vertex routines are outside the
renderer entry paths. No other crate's ownership type was replaced.

## Device generation at 3214567e

[observed] The epoch and three Rust u32 fields each take twelve bytes.
A restore can lower current but cannot lower newest. Format refusal
precedes the generation test. Neither path edits the epoch.
The [epoch comparison](oracle/integrated/epoch_section.csv) projects
131,072 attempts onto those fields, with mixed admissible formats,
old generations and plain restores. K took 92.27% longer than the
Rust field policy (+92.11 to +93.59%) and 93.81% longer than the same
Rust record policy (+89.75 to +96.08%). These measurements exclude
actual device work and refusal formatting. The sampled changes failed
in 21 of 22 cases. Assigning an equal newest generation again leaves
all fields and the return value unchanged. Investigate folding restore
and target admission into one transaction once the borrowed resource
list has a device contract.

The first combined attempt began on 335a4d45. The compiler installation
changed during the storage check. The run stopped before integration
and received no credit. The repeated epoch build uses the new compiler
and updated core and math copies after the merge of e8e8008207.
The earlier epoch microbenchmark had returned +98.50% vs the field
policy and +97.27% vs the record policy. Its layout was unchanged.
The epoch mutation sweep dates from 335a4d45. The source and tests
did not change. The shared code samples for registration, callbacks,
payloads, route lookup and displayed time also ran on 335a4d45.

### Update 7 compiler and harness checks

The local array failure reported for slot rows on 335a4d45 now has a
working example in shared/slot_test.lsrk. A fixed array of four
imported RcSlotRoute rows can be lent to both bind and find.
The earlier sibling, host Wasm and direct native tests remain. The
40 edits to slots.lsrk were replayed on 3214567e with the extra
test. The sites and outcomes match the previous ledger exactly.
The two invariants still account for both survivors. The other
shared source tests and vectors did not change.

Each native command already selected one test entry. All positive
and directed native runs in the new combined driver require a
version 2 JSON report with exactly the requested path, all three
arms, completed entry, nonempty tests, no fuel exhaustion and no
invalidated or unrun cases. Negative runs additionally require a
failed test_rc_ case. A separate one-case false test returned exit
status 1 and a complete entry with a failed case, as expected.
The test timeout is one hour per native executable on the shared
machine. The keys differential gained a Lean approval on each
target, from 226 to 227 of 359. The combined count increased from
1,825 to 1,826 of 2,330. No per-group approval count fell.

The first full benchmark attempt stopped when the component derive
could not read CARGO_PKG_NAME. The harness now supplies the same
package name as Cargo for both compilations of the original scene.
The failed invocation earned no integrated performance result.

### Integrated release measurements on 3214567e

The [paired runs](oracle/integrated/seam10/) used byte-identical
joined source and static library to the final check. Each sample
rotates shipping Rust, the uninstrumented K adapter and a second
shipping process. Reported changes are paired median elapsed time
relative to the first Rust process. Intervals are the 2.5th and
97.5th percentiles of 10,000 bootstrap medians over 21 triples
after three warmups. The [repeat](oracle/integrated/seam10/repeat/)
invoked the same binaries again with oracle/repeat.py. Positive
numbers are slower. Peak resident sizes are process medians from
the first run, in bytes.

| Workload | K change [95% interval] | Repeat [95% interval] | Peak Rust | Peak K |
|---|---:|---:|---:|---:|
| Ordinary frame | +15.57% [−13.80, +38.46] | +43.11% [+30.11, +61.60] | 3,522,560 | 3,588,096 |
| Displayed time | +54.90% [+36.90, +71.10] | +75.10% [+17.18, +149.11] | 3,555,328 | 3,588,096 |
| Deadline and frame | +48.92% [+27.23, +84.11] | +52.53% [+32.42, +207.18] | 3,522,560 | 3,637,248 |
| Payload sync | −23.56% [−42.08, −7.96] | −19.31% [−35.29, +11.14] | 4,587,520 | 4,620,288 |
| Device generations | +24.47% [+3.88, +42.22] | +15.46% [+9.68, +107.28] | 2,686,976 | 2,686,976 |

The first three include a fit, four tiles and a screen pass, with
1,000 timed frames and output checks on the first eleven. The third
also asserts one deadline callback per frame including setup.
The payload workload uses the unit fixture's game and component
declarations, 64 fresh renderers, 128 holes separated by live
allocations, 385 leases per scene and a final coalesced allocation.
It verifies placement and producer synchronization. It does not
compare GPU packets. The device workload exercises 2,048 accepted
changes interleaved with older restores and refused reuse. It checks
the target format and total diagnostic lengths. The original tests
and readbacks cover different correctness properties.

[observed] Payload sync is the only workload with a favorable paired
median in both rounds. The second interval includes a regression.
The first duplicate Rust frame varied by −21.56% [−41.44, +0.71]
on this busy machine. Rebuilds and all three frame configurations
remain unresolved or slower. Keep shipping Rust.

The same build reran the section comparisons. Each Rust control
implements the same section on the same inputs. Linkage and inlining
differ. Production method fragments are projections except for the
original time callback and the actual KeyMap. The integrated
reference is the unmodified shipping crate. The second shipping
process is a noise control. There is no claim of an independently
optimized full renderer with the new representations.

| Section | K vs original [95%] | K vs equivalent optimized Rust [95%] |
|---|---:|---:|
| Uniform | +54.94% [+51.49, +57.74] | +49.72% [+49.63, +49.96] |
| Deadline walk | +211.48% [+209.79, +218.38] | +81.96% [+79.50, +108.43] |
| Payload metadata | +172.67% [+172.49, +173.72] | +169.07% [+168.26, +169.83] |
| Slot lookup | +70.57% [+68.29, +72.25] | +198.25% [+195.75, +200.68] |
| Epoch | +91.54% [+84.61, +92.63] | +90.63% [+88.77, +91.60] |

The earlier compile-time fault gate experiment also ran on this
join. The gated alternative vs the existing K arm measured −2.99%
[−9.16, +9.68]. Retain the existing path. Before adopting, profile
a dense producer workload separately and try combining the lease,
allocator and mirror writes in a single borrowed transaction.

### Calls in the ordinary frame

[observed] The [separate profile](oracle/integrated/seam10/profile.csv)
recorded 189,214 calls to 68 of 307 binding entries in setup and
1,011 frames. The most frequent were rc_fault_active (55,646),
rc_scope_pack (16,184) and rc_pass_target_extent (11,121). The
displayed-time selector ran 7,077 times. Device initialization
ran once. That scene never retargeted or restored the device and
never allocated a payload. Use the separate device and payload
workloads for those paths. Call counts alone do not measure cost.

[inferred] A frame-level batch of scope and extent checks is worth
testing against the same positive and negative witnesses. Keep the
seeded fault path and the order of refusals. The separate fault gate
comparison above does not justify adding a special production build.
For registration, a [short read of the editable table](readonly.rfc.md)
could remove a second search implementation. The proposal has no
bearing on persistent owner lifetimes.

## Instance references and frame publication

[observed] New tests exercise the real provider's compacting arena.
An early release guard checked the token and the provider repeated
the lookup. One edit to the unreachable failure return survived.
Checking only absence in the caller, then trying to release a stale
claim in the test, removed the redundant lookup. The revised suite
rejected 40 of 40 edits. Prefix accounting refused 39 of 39 and seat
publication refused 40 of 40. The three Wasm builds approved 16/51,
0/6 and 1/2 sites respectively. A capacity check against a mutable
record still leaves checked arithmetic in the writer.

[inferred] Keep the K claim local to its pool. Compare capacity and
failure paths against the real caller before claiming a performance
result. The contracts do not yet replace an integrated renderer path.
No use of an instance token can remove the need for a live pool.

### Declarations, geometry and passes

[observed] A sample append with a zero offset or a zero count
could not distinguish addition from subtraction. The test now
includes multiple writes and a wrapped endpoint. Widening the sum
also removed a redundant capacity guard. A reverse-only insertion
sequence let the reach search ignore its early stop. The revised
tests use both orders and equal starts with different counts.
The comparator now compares two packed unsigned keys. Counted
shifts need no explicit loop invariant. An empty plan starting at
the end of the array exercises equality in the prefix guard.
All 120 revised edits failed in Wasm. The three sibling builds
approved 11/16, 12/26, 11/20 sites. No Rust implementation
is displaced by this standalone publication.

## Multisampling, array storage and pixel state

[observed] The five consumer interfaces passed 5 additional cases
on each arm and refused 120 sampled mutations. Releasing by a texture's
index would match an old acquisition after a device replacement.
The stale-token case keeps the index and changes only the high word.
The compact prefix moves the retired pair to its first unused row
so the caller can destroy the view before the texture. A layer row
uses the stride of one producer borrow. An array with nine layers
of 160 bytes rejects a 1,440-byte borrow. A pixel grid that fails
the fit leaves its old row intact.

[inferred] These modules provide inputs to group work. Timing them
as a substitute for a renderer would omit the owner's storage and
the cost of publishing changes. No adoption or speed claim follows
until the consumers run the integrated comparisons. Astra 6.3,
Fable and Neon remain open under the lane restriction.

## Zero-base instance fallback on 3214567e

[observed] The simulation target enables the fallback by default.
A rebuild keeps the opt-in and drops resources. At each frame start
rc_zero_begin retires the live prefix, including on a transition to
disabled. A first-occurrence pass picks unique nonzero spans before
the order bytes are borrowed. Each range has its own 256-byte-aligned
start. K chooses whether to keep or replace the power-of-two buffer.
The tests compare the five bindings in order with both pose rotations.
The host owns typed handles and the backing allocations. It flattens
an input span to 12 bytes. A live K group occupies 40 bytes compared
with 24 for Rust's lookup entry. Rust also stages offsets separately
during preparation. K retains them with the group. The K header takes
24 bytes in addition to the host vector. The span and data vectors
are temporary. Each append including its padding is one u32 loan.

The [lookup samples](oracle/integrated/seam13/zero_section.csv)
exercise 131,072 queries in a 64-entry table with hits and misses.
K was 57.09% slower than the extracted Rust lookup (95% interval
−16.47% to +143.13%) and 47.13% slower than optimized Rust over
the K layout (+12.49% to +83.71%). The first interval crosses zero.
The first run of the integrated scene failed in stock Rust with
`the view has no camera`. The benchmark now installs the same
orthographic camera on both sides. The producer emits two bands.
The timed comparison checks the initial packet digest, draw spans,
frame bytes and checksum. A timing sample never substitutes for the
original device readbacks.

[observed] The [integrated run](oracle/integrated/seam13/) rotated
shipping Rust, the uninstrumented adapter and a second Rust process
in 21 triples after three warmups. Intervals bound the middle 95%
of 10,000 bootstrapped paired medians. Positive changes mean slower.
[Repeats](oracle/integrated/seam13/repeat/) used the same executables.
Peak RSS is the median in bytes for the first comparison.

| Scene | K change [95% interval] | Repeat [95% interval] | Rust RSS | K RSS |
|---|---:|---:|---:|---:|
| Ordinary frame | +48.17% [−13.40, +79.33] | +22.61% [+1.17, +86.46] | 3,522,560 | 3,620,864 |
| Displayed time | +47.18% [+31.32, +74.34] | +87.95% [+11.25, +180.73] | 3,555,328 | 3,604,480 |
| Deadline | +52.76% [+42.47, +62.98] | +52.37% [+0.66, +66.79] | 3,538,944 | 3,637,248 |
| Payload | −19.95% [−35.75, +4.39] | −23.88% [−53.74, −7.87] | 4,521,984 | 4,702,208 |
| Device | +27.21% [+16.53, +37.89] | +38.84% [+32.33, +385.34] | 2,686,976 | 2,719,744 |
| Zero base | +53.54% [+9.86, +139.81] | +31.97% [+12.29, +67.91] | 3,686,400 | 3,719,168 |

The second Rust process on zero base showed −0.17% [−24.76, +18.19].
The ordinary [profile](oracle/integrated/seam13/profile.csv) saw
190,226 boundary calls across 70 of 315 entry points, including
one initialization and 1,011 preparations with no scratch group.
It cannot tell us what an enabled draw costs.

[inferred] Keep Rust. The adapter invokes a frame transition even
with no fallback and no retained groups. Profile that empty path,
then measure a batched lookup with a view-local index against both
controls. Preserve stale-token checks and first-use order. The
[split loan proposal](device/research.md#rfc-candidate-for-disjoint-subranges)
also applies to in-place span compaction. Review seats for Astra 6.3,
Fable and Neon remain open under the lane restriction.

## Instance and row interfaces

[observed] The instance store treats one call as one use. A fresh slot
must survive a second acquire, and releasing the last use has to report
the untagged index before any reuse. The range tests vary each identity
field independently. The cursor accepts a zero serial and a maximum
serial, preserving the output on a lifetime miss. A pending view move
and a world move do not consume one another. The five new tests in
[shared/contracts](shared/contracts/) exercised each rule on native
and Wasm. Both modules rejected their 40 sampled edits.

[inferred] Counted map rows and explicit transfer of the previous
cursor make lifetime boundaries visible. The constructor rejection
shows the cost of writing named fields in declaration order. A
language change allowing arbitrary field order would need to specify
evaluation order for edits. No new production timing follows from a
declaration or a standalone test. The ledger remains experimental.

## Provider handoff at aa4e82d684

[observed] Imports are sibling-relative. The GPU consumer also needs
the upstream wrapper generator to exercise the declared surface.
A flat directory of all providers risks collisions on records and
test filenames. The [shared snapshot](shared/vendor/sources.json)
retains the package paths and pins each file. The producer test inputs
are unchanged. Each test entry is compiled and run separately.

[inferred] Give the renderer one live owner pool and borrow its
simulation read through each producer phase. Remapping a claim to a
per-call number would lose generation identity when the pool reuses a
slot. Issue handles in a device transaction and test abort after partial
command writes before migrating the whole frame. No file or benchmark
claim follows from the upstream imports.

## Clipped emission on 3214567e

[observed] The command sink first lends the availability of the requested
variant and each optional binding. K orders the commands and decides
when to restore the core group. It advances the clip and draw cursors
and requests rectangle lookup only on the clips needing one.
The unchanged Rust emitter ran against recording handles in 256
cases. Traces include the command order, scissor callbacks, final
clip, draw counts and zero-base lookups. No command or callback was
dropped from the comparison.

The [loop comparison](oracle/integrated/seam14/emit_section.csv)
visits 4,096 batches with 64 spans and zero to 64 clips. Every
seventh ignores clipping. Clip 3 has no rectangle. The three arms
share the same command sink and final state digest. Relative to
optimized pinned Rust the paired K median was +239.64% (95% interval
+211.60% to +417.53%). Relative to Rust implementing the same cursor
it was +234.33% (+216.96% to +472.97%). K and the equivalent control
each use a 40-byte cursor. Current clip and draw count sum to ten
bytes in the pinned version, excluding its iterators and padding.
These are value sizes, not stack high-water measurements.

[observed] The [integrated samples](oracle/integrated/seam14/) use
the previous section's 21 rotated triples and 10,000 paired bootstrap
medians after three warmups. The second run reused the executables.
Percentages are increases over shipping Rust. RSS columns are median
peak bytes for the initial comparison.

| Scene | Integrated change [95% interval] | Repeat [95% interval] | Rust RSS | K RSS |
|---|---:|---:|---:|---:|
| frame | +45.95% [+33.12, +58.16] | +83.74% [+58.42, +91.43] | 3,522,560 | 3,620,864 |
| timed | +52.03% [+30.21, +100.46] | +46.38% [+25.67, +58.28] | 3,538,944 | 3,653,632 |
| deadline | +32.60% [+14.32, +72.68] | +46.55% [+30.98, +73.62] | 3,522,560 | 3,620,864 |
| payload | -26.48% [-38.22, -17.06] | -26.80% [-37.23, -13.56] | 4,685,824 | 4,669,440 |
| device | +31.25% [+14.88, +37.44] | +34.48% [+28.79, +46.76] | 2,686,976 | 2,719,744 |
| zero | +34.28% [+1.93, +56.56] | +41.46% [+27.31, +51.33] | 3,686,400 | 3,751,936 |

The [ordinary frame profile](oracle/integrated/seam14/profile.csv)
reached 70 of 322 functions in 190,226 calls over setup and 1,011
frames. This scene made zero emitter calls. It provides a control
for timing drift, not an estimate of emitter cost. The fallback
scene issues draws. The section test isolates the clipped loop.
Concurrent machine load and the second Rust process's variance
limit conclusions about small differences. Keep shipping Rust.

[inferred] The repeated calls per span are a plausible cost to test.
Have K fill a bounded command buffer and stop at each unresolved
scissor or full buffer. Resume at the same span after the callback.
A bulk test needs to check visible callback order and branch on
zero capacity without consuming the next command.

### RFC candidate for resumable command writes

Allow a borrowed output prefix and consumed input count to be
returned together with a typed stop reason. A caller may consume
only the initialized prefix. Prove that resumption cannot repeat a
successful write or skip a failed one. Compare with the same protocol
expressed using today's records before proposing new syntax. The
ABI call count, generated copies and residual guards all matter.
Astra 6.3, Fable and Neon remain unavailable under the lane rules.

## View buffers and multisampling on 3214567e

[observed] A declaration uses up to 30 u64 words, three per binding.
The per-view prefix holds 13 words per row, including ten inline
buffer tokens. RcViewSweep returns each retired row to the issuer
before overwriting it, then chooses the surviving or new row.
A payload change rebuilds the group while preserving the buffers.
The pinned pose reader supplied 40 traces, varying one byte at a time
across nine reads. The renderer must reuse admitted endpoints when
the two encoded keys have not changed. The 3D lighting case with
64 lights and one mover admits one endpoint and none at the next
phase. Losing this cache would change work even with identical pixels.

The [pose comparison](oracle/integrated/seam16/cache_section.csv)
does 65,536 paired reads and demands 8,193 admissions. The K path
retains 80 key bytes and an optional pair. With synthetic 44-byte
poses the reader takes 172 bytes in K and the same-layout control,
176 bytes in pinned Rust. The K path took 126.54% longer than
pinned Rust (+126.23% to +127.32%) and 138.91% longer than the Rust
control (+137.22% to +139.08%). Both comparisons use optimized Rust.
The control and K both encode the two full keys on every call.

[observed] The sample cache keys each size by two u32 dimensions and
each owner by view. Six AVL words per allocated node keep generation
tokens independent of moves during deletion. Returning the detached
payload slot to the free node preserves references to the other rows.
A held acquisition takes 24 bytes compared with Rust's 20. A target
takes 24 bytes. These figures exclude the vector and tree backing.
The 128 traces of the pinned release compare both the destruction
sequence and the retained order across sizes, depth and leak seeds.

The [retirement comparison](oracle/integrated/seam16/msaa_section.csv)
cycles 16,384 times over six acquisitions and three sizes or the whole
view. Each arm constructs the row and folds the retained and destroyed
tokens. The K compaction path took 12.63% less time than the pinned
partition (−13.33% to −12.13%) and 68.19% more time than optimized
Rust compacting the same layout (+62.66% to +68.48%). The latter
control separates the data structure change from the boundary cost.

The [integrated samples](oracle/integrated/seam16/) use 21 rotated
triples after three warmups. The repeats use the same binaries.
The intervals are the middle 95% of 10,000 resampled paired medians.
Percentages measure changes from shipping Rust. Peak RSS is in bytes
for the first comparison. The buffer scene alternates views and checks
direct and retained pairs for equality. The MSAA scene uses the same
two bands as the fallback with four samples enabled. Both verify
packet digests before measuring 1,000 frames.

| Scene | Integrated change [95% interval] | Repeat [95% interval] | Rust RSS | K RSS |
|---|---:|---:|---:|---:|
| frame | +19.30% [-30.65, +62.24] | +50.07% [+12.84, +89.78] | 3,538,944 | 3,620,864 |
| timed | +40.64% [-14.09, +84.38] | +68.06% [+46.86, +74.48] | 3,538,944 | 3,670,016 |
| deadline | +57.27% [+10.24, +366.48] | +28.76% [+15.74, +57.15] | 3,538,944 | 3,620,864 |
| payload | -42.07% [-54.29, -5.73] | -33.06% [-58.44, +4.17] | 4,653,056 | 4,505,600 |
| device | +32.49% [+8.76, +43.40] | +31.40% [+29.24, +61.56] | 2,686,976 | 2,719,744 |
| zero | +35.83% [+8.01, +185.28] | +39.01% [+10.32, +109.36] | 3,686,400 | 3,768,320 |
| buffers | +37.02% [+5.27, +96.62] | +33.58% [+14.20, +63.85] | 3,325,952 | 3,407,872 |
| msaa | +32.62% [-10.32, +43.01] | +35.38% [+18.35, +50.20] | 3,653,632 | 3,768,320 |

The [ordinary frame profile](oracle/integrated/seam16/profile.csv)
counts 190,226 calls across 70 of 353 entry points. It covers neither
the retained reader nor multisample retirement. Frame medians vary
substantially on this shared host. The repeat intervals for both new
workloads exclude parity. Keep shipping Rust.

### RFC candidate for selected rows in two borrowed tables

[inferred] A release touches a compact acquisition prefix and a bucket
in a separate table. Express a checked split of the held row and its
destination under a single owner. Make the selected size row a second
independent loan. Return an initialized prefix of destruction tokens,
plus a resume position on exhaustion. Require the same first failure,
token order, visit counts and stale-generation behavior before timing.
Compare with a handwritten pair of explicit slices in K and Rust.
Test whether one call per view reduces the overhead before adding new
syntax. A separate profile should drive both active paths. No review
was convened under the lane restriction. Astra 6.3, Fable and Neon
remain open.

## Frame and order handoff

The renderer takes the blended draw callback for a single draw and
must restore that same id. A second take is refused. A wrapped
revision can affect orders in every view, so check expiry across
the retained set before lowering high watermarks. The tests cover
equal revisions, a lower revision, a missing slot and a foreign
producer id. The order comparator accepts provider owner order
separately from interned owner identity. A slot move preserves the
comparison key. None of these standalone tests earns integration
credit before the consumers switch over.

### Read-only record prefix proposal

Support the checked read-only prefix of a record slice, including
zero length. Preserve the original owner and end the derived loan
before a mutable edit. Reject an oversized prefix before accessing
any element. Compare with the explicit used count in observer.lsrk
and a Rust slice on equal lengths and the same unsuccessful requests.

## Target, issuer and generation handoff

These contracts give the frame and sync consumers the same loan
semantics without copying the device tables. A texture's generation
participates in view reuse, even if the surface id and extent match.
The key registry compares the selected producer's name before words.
The word table can be shared across selections and must stay borrowed
until comparison ends. Pose growth uses the selected logical bank and
publishes the new length only after allocation succeeds.

The first rotation test rejected 39 of 40 sampled changes. It checked
a valid physical generation zero after reallocation but tested generation
one only with invalid ids. A successful generation-one reallocation
using a new directory makes the upper bound observable. All 40 failed
on repeat. No new production coverage is claimed by this handoff.

## Geometry membership and order loans

A view can draw the same world geometry in multiple passes. The
merge accepts one sorted distinct row per view so the view acquires
one membership. The view set exists only while at least two views
hold that geometry, except under the keep seed. The tests cover
both merge directions, one empty side at termination, stable rows
and forced rebuilds. A scoped pose or payload count refuses both
underflow and overflow before publication.

Order loan tests use a partially filled directory, a recycled id
and the highest physical id accepted by the mirror. The next
logical prefix must be one wider than a u32, even when all the
stored prefix keys fit in a u32. Sync replay tests include a
removed look that is added again. The producer sees the removed
key before replay. Erasing every removed key unconditionally at
the end would lose the later addition.

## Named targets on 3214567e

Each view owns an ordered row of static names and a separate resource
index for sampling inputs. K orders names by UTF-8 bytes. The Rust bridge
lends the bytes of the selected entry and returns the typed payload or
the insertion point. A group survives only while all its sampled view
handles match in order. At retirement K selects whether to release
shared depth, private depth and each group. Replacing an image of the
same extent must still invalidate bindings to its old view.

The [isolated comparison](oracle/integrated/seam17/name_section.csv)
uses 64 views with eight names per view, plus an absent view and name.
Each arm performs 131,072 lookups after populating its tables. The
shipping control uses KeyMap and OrderedMap. The second Rust control
walks the same AVL links and binary search range as K. Over 21 paired
rounds K took 24.22% less time than shipping Rust (bootstrap 95%
interval −29.42% to −14.43%) and 8.48% more than the equivalent
control (+1.19% to +15.13%). The view header grew from 112 to 120
bytes. Each name table header fell from 112 to 24 bytes. The probe
takes eight bytes. These counts exclude backing allocations.

The integrated scene uses the original Invert producer. It checks
128 encoded frames across 64 views and refuses any new bind group on
the second visit. It then times 1,000 frames. These are paired changes
relative to shipping Rust. RSS is the median number of bytes for each
process on the first run. The repeat reuses the two executables.

| Scene | Integrated change [95% interval] | Repeat [95% interval] | Rust RSS | K RSS |
|---|---:|---:|---:|---:|
| frame | +55.39% [+25.84, +71.17] | +34.42% [+19.72, +67.87] | 3,538,944 | 3,653,632 |
| timed | +53.65% [+37.23, +70.41] | +65.79% [+29.79, +95.56] | 3,588,096 | 3,686,400 |
| deadline | +83.44% [+63.16, +100.79] | +53.69% [+44.04, +70.95] | 3,538,944 | 3,653,632 |
| payload | -29.03% [-38.27, -12.89] | -35.86% [-45.77, -3.32] | 4,915,200 | 4,866,048 |
| device | +34.71% [+22.16, +47.94] | +43.92% [+23.63, +53.07] | 2,686,976 | 2,719,744 |
| zero | +25.61% [+20.90, +32.88] | +30.24% [+22.69, +47.21] | 3,670,016 | 3,735,552 |
| buffers | +33.88% [+18.61, +39.92] | +31.74% [+29.28, +36.11] | 3,342,336 | 3,375,104 |
| msaa | +26.26% [+22.55, +46.89] | +30.25% [+11.59, +49.49] | 3,670,016 | 3,751,936 |
| named | +19.53% [-6.39, +22.70] | +40.21% [+1.41, +55.34] | 4,014,080 | 4,096,000 |

The integrated comparison against shipping Rust includes every earlier
change. Neither the lookup result nor the interval crossing zero on the
first integrated run supports adoption. The separate [profile](oracle/integrated/seam17/profile.csv)
counts 234,728 entries across 77 of 363 functions on the ordinary frame
scene with setup. Finding a view took 8,090 entries. Probing a name
and advancing the search together took 30,339 more. The scene never
reaches the sampling equality check. Future work should measure the
named workload separately before attributing its regression to lookup.

### RFC candidate for borrowed name lookup

A borrowed table of byte spans could let one call search every candidate
without a host round trip per comparison. Validate lengths against one
immutable byte owner and bind the row result to the lifetime of that
owner. Compare against Rust on identical contiguous storage. Account
for packing time and retained name bytes, particularly for one-entry
views, before proposing a compiler change. Keep the existing lifetime
and refusal checks. The lane excludes external review. Astra 6.3,
Fable and Neon remain open.

## Partial writes and callback ownership

The row budget is saturating because an oversized first block
may consume more than the frame's allowance. Account for all
accepted bytes and retain the partial row cursor. Exhausting a
counter must leave both the cursor and the accounting unchanged.
The last clip's generation occupies word 379. Word 384 remains
the aggregate reference count, outside all 64 rectangle records.

A shelf can be shared by two producers and one producer can wait
on two shelves. Coalescing uses both ids within one scope. Moving
a callback on a duplicate would leak or release a live claim.
Cancellation preserves order and clears the old tail. The tests
check both wildcard directions, capacity retry and suppression of
a duplicate even at capacity.

## Producer transition checks

The change read keeps duplicate rows in declaration order. A lost
view outranks the world restart, which outranks a local history.
Handoff of payload rows charges the full count times stride in u64
and empties the two registration handles. A producer can register
only an observer. That transfer charges zero bytes.

Sparse step writes exercise an offset table with dirty backing
storage. A hole must return default requirements. Variant search
returns the first match even if the id is zero or the largest u32.
Dirty rows coalesce across changes while each settle bank owns its
own bit. Draining one bank cannot drop the other's notification.

## Immutable image and pipeline loans

Registration distinguishes a one-level mip chain from an ordinary
texture. The former validates level sizes. The latter retains the
original bytes without checking for a tightly packed chain. The
loan test keeps this distinction and checks that a stale byte owner
cannot create a resource. Alternate pipeline tables are lazily cloned
and never share mutable ids with other variants.

## Draw order and membership

The clip split tests cut a run of 64s at an input span boundary,
then return to zero. Emitting the unchanged span list when all
slots are zero avoids expanding unclipped spans. The moved queue
tests insert in provider order, which need not follow interned id
order. A bound edit does not enter the sync queue for a spatial
observer. Counted membership preserves survivor order across a
removal. Draw ties ignore physical allocation and compare the
full part width, even when only bit 16 differs.

## Registration boundaries and inspection

The shelf loan carries session and epoch but no device lifetime
capabilities. A rejected shader key leaves publisher state untouched.
Tests cover stale owners, a second post producer, registration
after sync and simultaneous frame validation failures.

An outstanding callback must keep a stable shelf identity alive.
The last release clears its id. A snapshot can contain multiple
records for an owner. The wait-time seed selects the first.
Report placement preserves edge coordinates and signed zero. Using
width and height as extents would shift the right and bottom edges.

## Selection and installation

Comparing the serialized little-endian bytes would order 256
before 255. The selection tests cover this case, equal prefixes
of different lengths and equal keys with different text digests.
A missing pixel key or a short result vector leaves the destination
unchanged. Multiple registrations may use a single table entry.
The slot count therefore describes the resolved vector.

## Reuse across consumers

A contiguous request for one element still activates run allocation.
Only a successful conversion transfers ownership. A dirty chunk
keeps its last representative, including absence. Filling the dirty
queue must stop a new insertion without preventing an edit to an
already queued chunk.

The pass plan tests enumerate all 16 combinations of prior presence,
nonempty batch input, forced rebuild and reuse eligibility. A failed
read restores the previous presentation id and invalidates the serial.
The same loan cannot be committed a second time.

## Wire boundaries and range lookups

A text argument has three callback ranges even if its bytes
are empty. The cursor distinguishes an empty final range from
the end sentinel. The abort slot test accepts the last three
bytes at offset 1021, rejects the next byte and checks all five
bytes visible after overflow. The ordinary refusal sink is
fallible and can fail before this limit.

Counted range iteration advances past a zero count. A stale
position or a position equal to the end would otherwise move
the cursor backwards or into an adjacent batch. The pixel view
tests separate insertion from replacing a previously valid grid.

## Public imports and baked builds

A runtime boolean cannot remove evaluation of an argument at
the call site. Separate constructors let a generated baked caller
omit the expression. No K procedure can remove an argument already
evaluated in Rust. Keeping the existing Rust macro preserves that
guarantee for downstream packages. Checked snippets must agree
with the shape's declaration order. The interchange tests cover
a nonzero field offset, a short record and a mismatched name.

## Pipeline and image preparation on 3214567e

K keeps the pending layout and shader tokens, variant selection,
sample and descriptor decisions, mip cursor, presentation identity,
depth owner and buffer growth policy. A producer lends each dense
row by itself. The host retains the backing allocations, type-specific
GPU handles, descriptors and callback entry points. Per-producer
request words drive creation and upload order. Pending entries
are consumed only on the corresponding draw. Hints are read-only.

### Controls and memory

The [lazy workload](oracle/integrated/seam19/lazy_section.csv)
uses 512 blocks of 256 queries into 65 pending rows. The first
query consumes slot 32. The rest must miss even though 64 other
entries are still waiting. Shipping Rust runs the pinned method.
Equivalent Rust takes the matching tagged row from a dense vector.
All three arms check the recorded commands and outstanding count.
Both row layouts use 24 bytes per cell, or 1,560 bytes before
vector overhead. K stores two further u64 counters. The equivalent
arm shares that 16-byte table. All three arms use a recording sink
and start the clock after allocating the row storage.

The [image workload](oracle/integrated/seam19/allocation_section.csv)
records ten levels for each of 16,384 image chains. The width
varies from 512 through 638 and the height from 1 through 5. Each
arm reuses a 240-byte sink. The K and matched Rust cursors each
take 24 bytes. The pinned loop has an eight-byte span and three
u32 scalars before padding. This comparison isolates the level
walk. It excludes texture allocation and submission.

The controls compile with rustc -O, one codegen unit and overflow
checks. The K arm includes entry guards. The generated bridge and
row loans remain part of its cost. Three warmups precede 21 rotated
triplets. The intervals below resample paired ratios. No section
time estimates a whole frame by itself.

| Operation | Shipping median ns | Equivalent median ns | K median ns | K vs shipping [95% interval] | K vs equivalent [95% interval] |
|---|---:|---:|---:|---:|---:|
| Lazy queries | 177,375 | 171,083 | 675,958 | +258.79% [+231.94, +280.64] | +267.43% [+224.80, +285.72] |
| Level walk | 981,875 | 1,005,958 | 1,170,916 | +21.41% [+16.21, +25.51] | +21.10% [+16.67, +22.88] |

The paired ratios differ from ratios of column medians. The
repeated miss path crosses the foreign interface twice per query
while the Rust controls can inline both operations. That makes
the boundary an optimization candidate. The measurements alone
cannot separate the boundary cost from row access or guard checks.

### Integrated controls

The waiting producer has 64 unused entries. Both renderers encode
the same hints twice before timing, leaving the unused entries
pending during repeated frames. The allocation scene registers
a ten-level chain on the two-band producer. It rotates four
surfaces, supplies a fresh texture on each frame and rebuilds
every eighth frame over 512 frames. The first 16 and last eight
frames are encoded. Each checked rebuild must issue exactly nine
non-base mip writes. Process RSS includes the rest of the renderer.
It cannot isolate heap cost per pipeline.

| Scene | Integrated change [95% interval] | Repeat [95% interval] | Rust RSS | K RSS |
|---|---:|---:|---:|---:|
| frame | +26.06% [+9.00, +90.15] | +61.33% [+36.19, +80.05] | 3,522,560 | 3,653,632 |
| timed | +10.48% [-26.54, +54.69] | +64.28% [+42.20, +83.59] | 3,555,328 | 3,653,632 |
| deadline | +61.95% [+26.75, +104.72] | +57.43% [+42.66, +73.09] | 3,555,328 | 3,653,632 |
| payload | -31.53% [-59.03, +5.98] | -33.25% [-40.59, -23.08] | 4,784,128 | 4,603,904 |
| device | +46.02% [+32.87, +64.04] | +44.30% [+24.13, +63.83] | 2,670,592 | 2,703,360 |
| zero | +30.60% [-18.92, +37.26] | +51.77% [+27.81, +57.43] | 3,670,016 | 3,751,936 |
| buffers | +38.98% [+30.86, +75.29] | +54.84% [+24.88, +60.49] | 3,325,952 | 3,407,872 |
| msaa | +44.68% [+25.51, +83.68] | +55.81% [+41.36, +63.11] | 3,686,400 | 3,817,472 |
| named | +36.83% [+16.97, +60.68] | +19.64% [-4.17, +30.94] | 4,046,848 | 4,128,768 |
| lazy | +34.13% [+22.96, +67.48] | +38.38% [+9.95, +53.17] | 3,768,320 | 3,850,240 |
| allocation | +26.44% [+16.85, +43.17] | +22.28% [+6.30, +49.75] | 3,915,776 | 4,030,464 |

### Separate optimization trial

The [release comparison](oracle/integrated/seam19/delivery.csv)
rechecked 33,280 fault decisions. It then measured 25 rotated
rounds, comparing a release gate at the call site against making
the normal K query, an equivalent Rust query and shipping Rust.
The gate still executes K whenever the seed is enabled. It reduced
time by 13.37% against the integrated arm [−20.22, −1.39] but
remained 57.29% slower than shipping [+33.36, +63.21]. Against the
Rust query in the otherwise identical adapter the change was
−0.35% [−15.86, +12.73]. The second shipping control differed by
+6.21% [−4.87, +16.87]. Median peak RSS was 3,670,016 bytes gated,
3,653,632 with either ungated query and 3,538,944 for the first
shipping control. The baseline remains ungated. An advantage over
one slower arm under load cannot establish adoption parity.

### Call profile and follow-up

The [profile](oracle/integrated/seam19/profile.csv) counts 251,938
calls to 94 of the 390 instrumented functions during setup and
1,011 frames. It measures frequency, not time. There are 55,646
fault queries, 15,172 name probes, 15,167 name comparisons and
8,090 name index lookups. The resource path makes 3,033 mirror
decisions and 2,022 layout calls. This scene does not exercise
pending pipeline consumption. Its result cannot establish a lazy
pipeline speedup.

### RFC candidate for a checked row window

Permit a bounded mutable window on an existing record slice. Check
the start and length before forming the loan and keep the allocation
and layout identity of the parent. Reject overlap, escape and
mutation of the parent while the window is live. Test the final
empty range, a caller-provided end beyond the allocation and a
window into the middle of the pending vector. Compare a two-row
lookup against separate row calls in K and a Rust slice split on
the same layout. A useful result saves host transitions and checks
without lengthening the lifetime of the pending handles.

In a separate optimization trial, batch invariant fault and layout
queries per frame and compare identical K and Rust layouts under
the same model seeds. Keep the negative tests and report the
additional temporary bytes. Preserve shipping Rust until the
integrated and isolated gaps close. The lane excludes outside
review. Astra 6.3, Fable and Neon remain open.

## Values and keys in the device build on 3214567e

The keys and values handoffs keep their own evidence archives.
The aggregate uses the same pinned join and group drivers that
the keys sweep hashed. The aggregate first checks a disposable
copy of the four-column inventory against all ledgers and the
Rust files. Only line units change in this copy. The production
build reads the original K. Device-only test dependencies stay
in the separate [device driver](oracle/device_group.py). The
shared import check compares all three base units with snapshot
007, including the two formatters that the values lane vendors.

K now chooses the producer for a hint request and the order of
the two passes. Reading a pending cell leaves it available to
another hint or to the next draw. K decides which overrides
survive device loss. A new registration uses the target default.
Both upper and lower GPU debug words use the same fault lookup as
the renderer. The Rust bridge still lends storage for typed device
handles, resolves callbacks, materializes descriptors and submits
the commands.

### Isolated measurements

The [hint walk](oracle/integrated/handoffs/hint_section.csv)
uses four producers with 65 cells each. Cell 32 has already
been drawn. Each arm makes 4,096 requests including 1,024 misses
and alternates the preferred entry. The original method and the
equivalent Rust control share the K arm's ordered output format.
All runs checked counts and an order-sensitive digest. Descriptor
generation and submission are outside this measurement.

The pinned optional tuple and both tagged cells each take 24 bytes.
A single table uses 6,240 bytes of row storage. A full result
uses another 1,024 bytes of occupied output cells before capacity
rounding. The host benchmark constructs both representations before
the timer. These byte counts are per representation.

After three warmups the runner rotated three optimized arms for
21 rounds. Percentages are medians of paired ratios. Intervals
are 95% paired bootstrap estimates. The controls retain overflow
checks. The K times include its generated entry checks.

| Work | Shipping ns | Equivalent ns | K ns | K vs shipping | K vs equivalent |
|---|---:|---:|---:|---:|---:|
| Hint walk | 1,732,375 | 1,745,709 | 2,065,167 | +18.20% [+9.33, +19.35] | +17.96% [+6.83, +19.42] |
| Repeated lazy lookup | 140,083 | 145,083 | 538,750 | +284.47% [+270.60, +284.90] | +271.88% [+270.53, +272.96] |
| Level walk | 936,167 | 933,167 | 1,154,042 | +23.15% [+22.97, +23.38] | +23.67% [+23.53, +23.75] |

### Integrated measurements

The [first run](oracle/integrated/handoffs) and
[repeat](oracle/integrated/handoffs/repeat) used the same binaries.
Each has 21 measured rounds after three warmups. The third arm
runs shipping Rust again to measure noise. Integrated hint timing
includes 1,024 real requests and 256 misses. The test encodes
the first and last eight results and checks the pending hints
again after timing. All three arms must agree on counts, hashes
and packet lengths. Median process peak RSS is in bytes from the
first run. It includes unrelated renderer state.

| Scene | K vs shipping | Repeat | Rust RSS | K RSS |
|---|---:|---:|---:|---:|
| frame | +50.33% [+25.26, +88.89] | +45.75% [+27.81, +62.56] | 3,522,560 | 3,653,632 |
| device | +39.41% [+25.45, +54.59] | +44.31% [+30.57, +82.93] | 2,686,976 | 2,768,896 |
| lazy | +32.72% [+24.25, +63.63] | +36.72% [+11.31, +53.89] | 3,751,936 | 3,850,240 |
| allocation | +29.65% [-6.87, +62.82] | -1.29% [-46.13, +58.30] | 3,915,776 | 4,079,616 |
| hints | +42.69% [+19.55, +58.42] | +27.53% [-15.20, +53.65] | 3,932,160 | 4,046,848 |

The [instrumented profile](oracle/integrated/handoffs/profile.csv)
recorded 262,056 calls to 96 of 410 instrumented entries in setup
and 1,011 frames. Fault selection accounted for 65,762 calls.
A separate [release experiment](oracle/integrated/handoffs/delivery.csv)
checked 33,280 tag, mask and mode combinations before measuring
25 rounds. Gating the renderer call changed the integrated time
by −11.66% [−15.41, +16.36]. The gated arm still took 41.36%
longer than shipping Rust [+26.76, +68.89]. Replacing the fault
lookup alone with equivalent Rust in the same integration gave
a difference below 0.01% [−9.42, +16.98]. None of these controls
isolates the entire renderer boundary. A full equivalent Rust
port of all the joined representations is still missing.

### RFC candidate for a checked batch of immutable loans

A hint currently rechecks the same pending entries once per pass.
Allow a generated entry to take a readonly byte buffer, validated
ranges for the entry names and one scratch output for ordered indices.
Reject an overlapping output or a stale allocation before writing.
Preserve both the original ordering of ties and the empty result
for a producer miss. Compare one call per row against the existing
two passes and against equivalent Rust over identical row and range
layouts. Charge name packing, scratch growth, empty rows and misses
to each arm. A batch that needs new persistent name copies could
increase both latency and memory.

Keep shipping Rust. The isolated comparisons and the full frame
regressions preclude adoption. The intervals for allocation and the
repeat hint run also leave parity unresolved. The lane excludes
outside review. Astra 6.3, Fable and Neon remain unfilled.

## Independent provider recheck at 31a620780c

All 28 files match the integration revision byte for byte. The
new field offset logic carries the missing-width sentinel forward.
The stable sort now reports a failed fill or destination operation
before publishing success. The handoff also includes the expanded
handle and shader-key tests. The [provider run](shared/providers.json)
passed 35 tests on each of native O3, ASan with UBSan, Pilot and
Wasm. These providers stay outside the renderer measurements until
the corresponding consumers take ownership of the loans.

## Shared row imports on 3214567e

The ABI copy test only imported declarations. To measure the actual
module boundary, oracle/loans.py now builds three modules. The outer
entry calls an imported function per type with one read slice and one
mutable slice. Both import the same frozen declaration. The unchanged
native and Wasm clients accepted 98 copies and checked 484 fields and
196 short calls on each target. Lean approved all 392 sites. These
functions need no concatenation. Keep the tests separate from the
production join. No performance or coverage claim changes.

## Registration loans and shader installation

The earlier shared table tested ids. keys/prepared.lsrk publishes a
canonical byte prefix and a suffix in registration order. The new
[session](shared/contracts/key_sessions.lsrk) reuses that validator
and keeps exactly one resident copy. The slot and pixel keys are
loans on that copy. The prefix is T bytes and N slots add 32N bytes.
The immutable prepared image and the destination coexist during
installation. With exact capacity the two buffers use 2(T + 32N)
bytes. The live GPU and Rust producer storage have not switched.
Keep the published state and the existing Rust comparison.

The tests install two keys and one optional pixel key, then a shorter
table without that key. Eleven classes of malformed and stale calls
include a foreign renderer whose own prepared stamp matches its route
table. The output must retain the entire old installation on refusal.
The initial mutation sweep missed a span beginning exactly at the
end of the store and a lookup in spare capacity one slot after the
last producer. The second sweep refused all 40 changes in the fast
stage. Rerun with `python3 oracle/key_contract.py "$NEW_WORK"` after
changing these K files or vectors. The normal check compares the
receipt, including the staged key codec, against the current sources.
A stale-vector control failed as expected. No shared declarations
changed. This handoff does not change production performance claims.

## Shader module command stream

The shader publication experiment uses the actual joined archive
and Wasm. It links the GPU provider's typed command writer, shader
key and handle table unchanged. K allocates the handle, selects
source or baked commands, stages a command of up to 48 bytes,
checks the destination and inserts the handle before publishing.
A text copy does not count as a buffer upload. Cancellation drops
the command and byte prefixes and the pending rows. Consumed
indices stay consumed. The Rust host still supplies the other
commands in the live renderer. This experiment does not replace it.

### Correctness and ownership

[The driver](device/stream/check.py) builds exact-gpu-device from
the pinned GPU workspace with Cargo locked and offline. Its Rust
client uses the real Frame encoder and live encoder. Each of 120
cases constructs a fresh table at generation 91 and index 17. They
cross five command counts including zero, four base text lengths,
three key modes and two encodings. Both linked targets matched
1,146,408 bytes across 1,776 commands. The native client also
compares committed handle rows with an independent Rust model.
The smaller 72 packets replay under the three-arm K test runner and
Wasm. Four more tests cover short loans, refusals without edits,
zero capacity, pre-finish commit, forced text, cancellation and
publication. [The receipt](device/stream/results.json) gives the
two Lean counts. There is no extra rung claim.

The first mutation pass missed two changes to capacity checks
and one change to an unreachable cancellation failure. The first
comparison for command capacity was redundant since every command
is nonempty. Replace both arithmetic conditions with widened bounds,
exercise true zero capacity and use the provider's cancellation
result directly. Subsequent passes before and after the copy change
rejected 39 of 40 faults. The [survivor](mutation-survivors.tsv)
skips the error return from a fresh open encoder with exactly
48 available bytes and no command longer than 48. Keep the check
for future provider changes. Neither spelling can reach the branch
today. The sweep uses one job and stops at the first refusal.

### Comparison and separate profile

[Raw observations](device/stream/comparison.json) include both
implementations of the K copy. Apply [the initial patch](device/stream/initial.patch)
to module.lsrk in scratch to reconstruct the slower source. Each
measurement handles 64 modules and finishes a frame. Thirty paired
rounds follow three warmups. The six execution orders rotate.
Each sample averages 350 frames or 50 for the largest payload.
Intervals resample paired percentage changes 5,000 times and take
the central 95 percent of medians. They do not describe other machines.

| Workload | Initial K ns | Revised K ns | Matched Rust ns | Rust device ns | K vs matched, 95% | K vs device, 95% |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Baked keys, recording | 7,856 | 6,707 | 3,093 | 4,124 | +107.42% [+37.63, +108.10] | +57.37% [+52.59, +122.09] |
| Source, 4 KiB, live | 106,604 | 14,626 | 11,600 | 14,862 | +25.48% [+24.01, +26.44] | −1.63% [−2.79, −0.92] |
| Mixed, recording | 19,726 | 17,483 | 12,802 | 16,443 | +21.90% [+8.14, +22.13] | +4.95% [+3.36, +25.09] |

The first four times are medians of each arm. The paired median
need not equal the ratio of these medians. The K and matched Rust
arms reuse fixed backing buffers and a staged handle table. Rust
can inline the matched operation. K crosses the generated ABI for
each producer. The device control constructs the corresponding Rust
commands and fresh vectors and calls the shipping wire encoder. It
omits the handle transaction. It measures encoding, not a full game
or submission. This distinction matters for both memory and timing.

| Workload | K and matched storage B | Rust device storage B | Output B |
| --- | ---: | ---: | ---: |
| Baked | 7,696 | 12,360 | 3,104 |
| Source | 529,164 | 796,454 | 263,838 |
| Mixed | 27,818 | 37,877 | 13,165 |

These are retained capacities including container headers and output.
They exclude inputs, temporary allocations, allocator metadata, code
and stacks. They are not a peak RSS measurement. The local command
uses up to another 48 bytes of stack storage before compiler reuse.

A separate profile times issue, encoding and commit. For the live
case their initial medians were 109,500, 6,375 and 42 ns. Copying
through a bounded suffix reduced them to 8,708, 6,166 and 42 ns.
The final program passed the same packets. See [the offset copy
proposal](offset-copy.rfc.md). The measured cost still exceeds
matched optimized Rust on every primary case. Keep Rust. Integrated
measurements of the shipping renderer remain separate.

Astra 6.3, Fable and Neon remain unfilled review seats. The lane
brief prohibits reviewers and remote commands. No substitute
review or external model was used.

### Shader commands from the renderer's own tests

The six existing stock captures contain ten frames. The two particle
measurements each include three length prefixes, accounting for
24 bytes of their combined 64,236 bytes. The frame data total
64,212 bytes. In four frames the first four commands occupy 152
bytes before a source shader. The arena is empty at that point.
The replay borrows the original text, stages the command in that
position and supplies the other command bodies from Rust. The K
frame encoder then emits all ten frames in both modes on both
targets. The first attempt with a short command loan and the second
with a short arena preserve all lent storage. The next call using
the exact input sizes succeeds.

These fixtures exercise the real nonzero command cursor. None has
a nonzero source offset or a baked key. The synthetic cases remain
necessary for those conditions. The [packet receipt](device/stream/recorded.json)
ties this trial to the saved input hashes and the expanded archive.

### Installation and device loss

A fifth ownership test links the shared session and the GPU command
publisher as siblings. The caller prepares a canonical table with
a pixel-clear row and one slot answer. After installation the test
zeros the entire preparation buffer, emits both keys and compares
all 64 encoded key bytes against the inputs. Generation one cancels.
Generation two uses the same installation with fresh handles and
commits both creations. Neither operation needs source arena space.
All three native arms and Wasm passed. This is a new composition
test. It changes neither sampled K body nor the fixed sweep inputs.

### Fresh GPU captures on the expanded join

The separate GPU run used the 105-unit overlay and the unchanged
Rust tests on both sides. Two stock and four overlay render-core
cases and two 2D cases per arm passed. The six captures matched
the fixture hashes byte for byte. The [new readback record](oracle/adapter/readbacks.json)
uses the same archive as [the packet check](device/stream/results.json).
The recorded-frame test ran again against the newly emitted Rust
packets. The ten frames, four shader commands and eight refusal
checks per target matched the earlier run. The applications still
submit their commands through the original device.
