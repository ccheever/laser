# Flex arithmetic and ownership

**Type:** Research
**Status:** Draft
**Systems:** Exact3, Language, Verification, Interop
**Author:** Codex
**Date:** 2026-12-15

[observed] This lane extends the flex study in
[LLP 0040](../../../../llp/0040-exact3-port.research.md#flex-distribution)
under the crate-only fence. The branch is experimental. Independent seats for
Astra 6.3, Fable and Neon remain open under the lane's no-reviewer rule.

## Comparisons fixed before measurement

[inferred] Primary kernels are logical share prefixes including reversed
negative space, mixed packing offsets and one-credit resolution over a
line with progressive clamps. Use the same input sequence and compare
outputs, call counts and allocations on optimized builds. Include stock
Rust twice as a noise control. Rotate order after warming up, keep raw
paired times and a 95% interval for the median paired relative change.
Require a reduction beyond both 3% and the control spread and no regression
in memory or correctness on every primary workload before recommending
adoption. Exercise the integrated full factory on the measured edge table
separately. Unmeasured scenarios or noisy intervals leave parity open.

## Dependencies

[observed] At ff3c572c6 all 86 vendored K files match their upstream
bytes. See [snapshot](vendor/SNAPSHOT) and [production order](vendor/SOURCES).
The API slices cover core storage, lengths, calculation, tree operations,
text, lists, graph and scene operations, views and leaf helpers. The API
uses the table and text sources from base snapshot 002. Keep the same
base text file once. Block supplies bands, geometry and sizing. Jobs, observation,
transactions and block positioned layout are still missing. There are no
local resolver stand-ins. Flex shared.lsrk remains unchanged.

[observed] The [combined build](vendor/link.json) checks definition
collisions and compiler acceptance. The updated compiler rejects unknown
calls. Native compiled 2,149 symbols, with 5,688 of 9,709 sites approved.
Wasm compiled 2,119 with 5,557 of 9,543 approved after omitting
unit/distribution.lsrk, block/bands/tree.lsrk
and block/bands/index.lsrk. The broad Wasm attempt with the unrelated
unit allocator failed at LaserArena, matching compiler report 09. The
freestanding runtime lacks arena support. The flex group calls none of
these owners. Its own borrowed-slice code runs unmodified on both targets.
The separate block Wasm storage helpers and the two base files are
vendored for later consumers. These builds cannot establish behavior for
missing group code.

## Prefix slice

[observed] Five native tests supplied 175 distinct prefixes including
internal spaced offsets. With limits and seed 139, 981 prefixes matched on
three arms. Reversing reflection failed the first replay block. The positive
bucket precondition stays checked at both calls (5 of 7 sites approved).
K stores the residue and quotient in local scalars. Neither comparator nor
K allocates per call. Input storage is 47,088 bytes shared by all arms.
See [pairs](oracle/prefix.csv), 256 scans per arm after four warmups.

[observed] K took a median 702,437 ns per scan batch. Paired change against
Rust i128 division was −23.71% [−24.02, −22.40]. Against Rust using the same
quotient split it was +64.92% [+63.42, +65.14]. Duplicate Rust was −0.02%
[−0.55, +0.38]. Ranks 6 and 15 of 20 give a distribution-free 95.86%
median interval under independent continuous observations. Shared-host
scheduling can violate that assumption. Inlining and FFI costs differ.
Keep Rust. No new integer type is justified by this slice.

## Alignment

[observed] Instrumentation at the seven alignment entries observed 6,713
distinct inputs. The answer binary compiled the original private module
from the pin with Cargo's stock artifacts. Prefix, keyword, cross, static
and placement vectors total 8,569, of which 5,073 are Packing::before.
One early seed changing single-item SpaceBetween to return free survived
a sample limited to the first and last 256 cases. Running every affected
case rejected it in 14 blocks. Keep the whole group for each seed.

[observed] The [second comparison](oracle/alignment.csv) includes mixed
offsets on 64 scans of prepacked rows. K took 388,938 ns at the median,
+47.74% [47.03, 48.50] against shipping Rust, +19.36% [18.85, 23.69]
against the quotient control. Duplicate Rust varied −0.08% [−0.21, 0.10].
The prefix comparison was noisier (control interval −45.77% to −0.02%).
The offset inputs occupy 243,504 bytes. No kernel heap storage. The Rust
baseline decodes the packing tag in the loop, which may overstate normal
stock costs. The K call crosses the generated ABI. Keep the arithmetic
and direction masks, retain Rust in production. The current syntax suffices.

## Distribution and ownership

[observed] The [core](core/distribution.lsrk) moves CSS factor conversion,
clamping, ordered prefix addition, last-to-first binary64 division, share
rounding and every phase transition into K. Use fx_start and fx_target to
initialize private drafts. The cursor stores the next physical index.
A line boundary costs the same as a row. The release arithmetic matches
the Rust signed absolute comparison at MIN. Checked Rust can panic there.
K detects overflow in line sums and returns status 3 with the attempt
charged. The caller must discard the draft. This is an explicit extension
beyond the ordinary valid-input Rust oracle. The isolated fx_next helper
assumes CSS weights and a valid prefix, with checked subtraction.

[observed] The caller supplies storage. A row stores one violation sign
and recomputes its factor instead of retaining weight and violation
magnitude. It keeps its last through value even when frozen. The adapter
translates rows and the single refusal at the original frame call site.
No K borrow escapes the call. Unported Rust retains scratch capacity,
pays the shared budget, releases drafts and publishes the tree. No
full-frame K cancellation claim follows from a line replay.

[observed] The block schema and band helpers joined the unchanged vendor
snapshot. Distribution required no stand-in. The pinned compiler imports
FxTarget, FxResolution, FxProgress and FxShares from the frozen sibling
schema in the native distribution build. This removes a source join
and duplicates no declarations. Calls that return or edit records across
files still fail. The explicit-target builds and the test and ABI entry
points join the shared schema and both implementations in that order.
See [the schema revision](../../../../llp/0040.001.000-native-record-imports.rfc.md#schema-only-revision).
Keep raw factor words for exact transport even if public float fields
become available. Labeled constructors require declaration order.

[observed] FixedArray accepts scalar elements. The [three-arm runner](oracle/rounds.lsrk)
keeps four writable arrays and reads other fields from the vector. The
ABI borrows the contiguous line directly. The [array experiment](record-arrays.rfc.md)
describes the one additional language trial worth testing here.
Defer other changes. In particular this port needs neither a new rounding
primitive nor an i128 type.

## Differential and linked results

[observed] See [commands, counts and digests](evidence.json). The stock
and instrumented release suites each passed 67 tests. Native taps recorded
80,235 distinct test/input combinations in 57 tests. Deduplication left
79,623 unique calls and line starts. The taps record inputs only. The
answer harness links Cargo artifacts and includes the stock private
methods with a doc-comment adjustment and a read-only remainder getter.
The Wasm example executes without taps. Coverage of call frequency, test
order and solver paths outside core comes from the original linked tests.

[observed] Limits and seeded cases bring the differential set to 8,569
alignment, 70,476 scalar distribution and 2,607 line vectors, with 20,871
rows in the lines. All passed 569 test blocks under native O3, sanitizer
and Pilot, and the same vectors ran on Wasm. The line digest tracks
remaining space at every step. [Native checks](oracle/batch.rs) also
compare every cursor field and row after 319,937 individual credits,
including signs, frozen state, size and prefix. There were 32,405 splits
including relocated continuation, zero-credit polls and completion.
Short jobs cover every split. Longer jobs sample splits. The 128-row test
buffer covers the largest 70-row vector. Production accepts a borrowed
slice. Misuse tests cover rejection, discarded work and fresh retry.

[observed] A mutation dropping the raw sum overflow guard initially
escaped because a subsequent difference also overflowed. Starting at
base 2 isolates the first failure. The wrapped sum is MIN + 1, so its
distance to zero fits. See [offer tests](oracle/offers.mjs). The extended
suite rejects 15 alignment and 46 distribution mutations including
individual guards at both single-credit entry points. Lean approved
43 of 52 sites on each joined target and 28 of 30 on the native import
pair. Residual checks stay enabled. The combined adapter passed 67 release
and 68 debug flex tests including the 600-tree and Wasm fixtures. The
dependent block release suite passed 155 with 20 ignored by default.
A test calling one K kernel earns no whole-file replay credit here.

## Distribution measurements

[observed] On macOS arm64, rustc 1.100.1 with thin LTO and opt-level 3
linked generated C built with Clang O3 and contraction disabled. The
[32-row workload](oracle/bench_round.rs) solves 256 fresh lines per batch.
One row has no effective maximum. Decreasing powers of two and clamps
force 891 visits per solve. All arms check the same size and credit
checksum. Compare the original Rust step loop, a duplicate, and a
[compact Rust offer](oracle/compact.rs) using K layout, checked sums and
a non-inlined call. Inputs are prepared outside the clock. Copying each
line, starting the cursor and consuming the result are timed.

[observed] In the [initial pass](oracle/one-credit.csv), medians were
225,792 ns stock, 687,396 ns compact and 1,495,730 ns K. Paired changes
were +563.03% [562.90, 567.37] and +118.01% [115.40, 118.69] respectively.
Duplicate Rust changed −0.05% [−0.58, 0.04]. No measured kernel allocates
on the heap. Native row and cursor sizes are 56 and 80 bytes stock,
40 and 72 bytes compact and K, with 4 bytes of offer progress. The live
32-row line and cursor thus occupy 1,872 versus 1,356 bytes including
progress, excluding input templates, output buffers and call frames.

### Separate scheduling experiment

[observed] Object inspection with nm -u and otool -tv found no undefined
symbol in bench.o and a 192-byte frame at fx_run on this host. The
[second pass](oracle/samples.csv) also amortizes the external call across
64 credits when available. The production solver still precharges one
step. Stock always uses its original step loop. Times below are median ns
per batch. Relative changes and intervals use paired observations.

| Workload | Stock | Matched | K | K vs stock, % | K vs matched, % |
|---|---:|---:|---:|---:|---:|
| Prefix | 1,391,709 | 669,667 | 1,096,479 | −22.36 [−23.81, −21.30] | +64.92 [63.84, 65.22] |
| Mixed offsets | 324,875 | 312,792 | 506,104 | +57.45 [49.50, 70.38] | +61.47 [56.08, 85.36] |
| One credit | 228,396 | 820,980 | 1,496,729 | +556.33 [545.39, 558.22] | +82.60 [81.21, 87.40] |
| 64 credits | 191,313 | 371,833 | 980,875 | +410.29 [404.02, 413.49] | +164.54 [161.98, 167.34] |

[inferred] Fewer offers improve elapsed time, but they leave a large
gap. Stock passes fewer checks, stores weight and can inline. Compact
Rust edits rows in place and has no generated ABI status layer. K copies
a row out and back, checks each direct entry and recomputes weights.
The timing cannot identify an isolated compiler or ABI penalty. Inspect
row copies and duplicated guards on an integrated K owner before changing
the representation. Preserve the checked entry points and credit order.

### Integrated comparison and decision

[observed] The [first](oracle/first-edges.csv) and [repeat](oracle/edges.csv)
measurements run the whole original share_edges example with both
factories on 577 cases and one shifted row. Each process verifies both
outcomes. Only the core bodies are replaced. Process startup, parsing,
Rust allocation and both solvers are in the clock. The first interval
was −4.34% [−8.64, +6.44] against duplicate noise +0.22% [−6.26, +11.22].
The repeat medians were 19,397,250 ns stock and 19,498,271 ns linked.
The paired median change was −3.01% [−14.76, +3.58] and duplicate noise
−3.63% [−11.74, −1.06]. Median peak RSS measured with wait4 was 4,120,576
and 4,104,192 bytes. Images were 948,368 and 948,704 bytes respectively.

[inferred] Neither run separates the integrated effect from control
variation. The RSS difference is one 16 KiB page. These are whole-process
costs on a shared machine. The first two runs lacked an integrated compact Rust arm.
The follow-up below adds that control.

### Matched integrated follow-up

[observed] The [Rust control](oracle/control.rs) uses the same
adapter, row layout, checked sums, status mapping, precharge and
non-inlined single-credit calls as the K arm. It uses the quotient
and compact Rust algorithms from the kernel comparisons. Its rlib
contains record declarations only. The generated K functions and object
are absent. This control runs only under bench. The ordinary gate always
uses the K library. The original edge test supplied 577 distinct line
starts to the native input capture.

[observed] All four arms passed the original example's measurements
and its deliberately shifted case. In [20 rotating pairs](oracle/matched-edges.csv)
the stock, matched and K medians were 17,563,417, 17,868,375 and
17,673,000 ns. Median peak RSS was 4,096,000 bytes in all three arms.
Executable sizes were 948,368, 948,400 and 948,704 bytes. Paired K
change was +3.65% [−0.16, 8.69] against stock and −2.59% [−17.35, 5.20]
against matched. Duplicate stock changed +9.60% [4.49, 19.89].
The [kernel repeat](oracle/matched-kernels.csv) also measured one-credit
K at 1,332,750 ns versus 193,791 stock and 699,625 matched, or +587.83%
[585.88, 588.67] and +90.48% [90.08, 90.66]. At 64 credits K took
996,875 ns versus 193,334 and 374,104 respectively.

[inferred] Rust can optimize a native Rust call differently from the
generated FFI call. Process startup and shared-machine load mask small
effects. The matched comparison also fails to establish integrated
parity. Retain shipping Rust and repeat after full K frame integration.


## Shared schema and group builds

[observed] On dc92ac9b a [generated reader](oracle/schema.py) consumed
the unchanged sibling shared.lsrk, constructed every one of its 30
records and read 287 fields. Native release returned 3,122. The same
reader passed an imported test on optimized native, sanitizer and Pilot
without --target. A minimal record argument or edit at an imported call
gives LSR0203. Both explicit targets reject a multi-file input. Use
direct schema imports for native groups and tests that need no such
call boundary. Join the aggregate in manifest order. The driver checks
duplicate definitions and missing prefixed calls before compilation.
See [link results](vendor/link.json). The assignment probe now checks
nine groups against all 22 rows and the specified size range.

## Geometry measurement plan

[inferred] Use mixed axes and alignment, source-order promotion and reuse,
box construction and placement as geometry workloads. Compare the original
Rust operations and K with equivalent storage and dispatch where possible.
Keep the full edge example as an integrated check. Retain paired samples,
the duplicate Rust control and the same decision rule as the earlier slices.

## Geometry implementation

[observed] The core now includes axis mapping, alignment, position,
source order, box and container construction and intrinsic updates.
The frame owns backing allocation. Source order starts in four packed
u64 slots, with node generation in the high word. K selects the live
range, insertion, removal, compaction and growth demand. The host
honors a requested capacity and retries. No borrow survives a call.
The scratch API copy provides read-only words for private ratio and
percentage fields and the flat calculation entries. It changes no
resolution method. The adapter represents styles with 100 u32 words,
and metric state with 33. The Rust style table is still external.
The Rust adapter copies the flat calculation table for calls that
need it. This is a measurement and integration cost.

[observed] The first version needed local resolution and comparison
code. At e1c90be60 upstream calculation, resolution, stretch, scroll and
box sizing landed. The flex implementation now calls these directly.
The remaining [length views](core/lengths.lsrk) project four ABI words
to LaLengthValue and borrow the seven-word expression rows. They also
transfer sides, the independent inline basis and scroll style. No
external Rust math call is made by K. The native schema remains useful
in geometry.lsrk. Nested La types require the combined build.

[observed] The original 67 tests yielded 63,893 distinct observations.
A supplemental test exercises the Rust methods on seeded styles, all
writing modes and displays, calc, authored percentages, size keywords,
nonfinite inputs and source-order promotion. The first expansion contained
66,310 cases in 21 operations. The observer records both arguments
and answers at the original Rust bodies. Independent test copies run
the K adapter with the original tests. The private guards check short
buffers, malformed cursors, growth refusal, retry and compaction. The
first guard test hit a Lean cutpoint failure. Splitting sizing from the
queue and spelling out the short fixed trace preserved its assertions.

[observed] [Geometry samples](oracle/geo-samples.csv) compare release
Rust and the linked K interface. The duplicate control and interval
rule are unchanged. Cross-axis and side lookup took 80,813 ns versus
25,458 ns for 16,384 pairs, +216.71% [207.26, 270.04]. Construction
and placement took 1,102,730 ns versus 282,896 ns per 8,192 cases,
+292.88% [289.67, 328.75]. A batch of 512 queues of 32 nodes took
92,167 ns versus 31,396 ns, +209.34% [191.28, 226.03]. The container
was 160 bytes in both. The Rust queue used 40 bytes and the K adapter
used 72 including the inline array and optional Vec. Both provision
32 packed nodes for this input. K's cursor occupies 12 bytes.

[observed] In the [full linked example](oracle/geo-edges.csv) median
process time rose from 23.92 to 26.72 ms. The paired change was
+14.35% [−4.88, 43.80] with a duplicate change of −10.67% [−20.20,
−1.45]. Peak RSS medians were 4,128,768 and 4,104,192 bytes. These
include all three core replacements and the remaining Rust frame.

[inferred] Retain shipping Rust. The public operations match but only
the K side pays for a projected style, repeated row conversions and
foreign calls. A direct K caller can prepare one geometry view per
style and reuse the words through a phase. Measure that path separately.
No new language feature is justified by these measurements.


## Queue cost and integration rerun

[observed] Alternating a pop with a push at the buffer limit moved the
live suffix every time. Now K moves in place once at least half of the
buffer can be reclaimed. Otherwise it asks for a larger loan up to the
width limit. K transfers only the live keys and resets its cursor before
a retry. At the width limit any existing slack remains usable. The frame
supplies and releases the allocations. Sharing the inline and heap
representations in a Rust enum reduced the adapter from 72 to 56 bytes.
The K cursor and Rust queue remain 12 and 40 bytes respectively.

[observed] In the [second set of pairs](oracle/queue-samples.csv), the
linked queue still took 95,146 ns versus 31,896 ns per batch, +198.37%
[193.61, 293.60]. This input promotes and drains, so it does not measure
the worst case of sustained reuse. Cross-axis lookup changed +192.45%
[191.14, 196.67] and construction plus placement +312.42% [289.28,
348.14]. The [integrated example](oracle/queue-edges.csv) took 19.45 vs
17.09 ms, +15.10% [7.72, 27.86]. The duplicate changed +4.09% [−5.04,
12.87]. Median peak RSS was 4,096,000 bytes for linked and 4,145,152
for stock. The shared machine was also compiling the dependent suite.
These runs provide no evidence of parity. Keep shipping Rust.

[observed] The schema test alone could not exercise API records with
nested fields. A second [K caller](oracle/projections.lsrk) builds the
real types from the vendor schema, then checks the short-buffer paths,
TRBL order, fixed and available bases, authored percentage bits,
alignment and the frame slots. Nested assignment required a local copy
and writeback. No duplicated type declaration or host call is needed.


## Integration at e1c90be60

[observed] The new compiler pin is taken from compiler-pin. The first
line of the compiler notes still names the previous pin. The executable
hash and the selected rustc version are recorded at run time. The
coordinator's silent defect report listed no flex hit. The source audit
also found no unbound f32 literals in arithmetic here.

[observed] Mutation sampling exposed missing answers for separate invalid
maximum and gap lengths, and the ignored block dimension when the aspect
ratio constrains the inline fill. The observer now calls the original
Rust methods on these inputs as well. The new set contains all previous
66,310 geometry vectors and 20 additional ones. Private probes also check
negative shrink bases, subtraction at zero, queue loans around the u32
limit, relocation after a consumed prefix, axis contracts, short views and
the compact form of the API fields. The tests distinguish a contract trap
from a bounds trap at the side reader. The cursor capacity calculation
is separate so the test does not require a multi-gigabyte allocation.

[observed] [The independent sample](oracle/kmutate.tsv) seeds 40 faults
in each of the six implementation files, using seed 1 and kmutate's
default condition-first selection. Each copy builds with Lean, replays
the affected committed inputs on Wasm and executes the associated private
guards. Of 240 faults, 226 were refused and none timed out. The
[14 equivalent changes](mutation-survivors.tsv) include a redundant
precondition, zero sign cases, and unreachable short-buffer returns
after validating the entire view. For the repeated comparison on
distribution line 121, the changed copy used result <= 0. Subtraction
is zero only for equal operands, which never have opposite signs.
These samples complement the hand-selected semantic changes. They
cannot establish complete mutation coverage. A build rejection and a
runtime mismatch both count as a refusal in kmutate.

[observed] The full geometry replay after replacing the resolver passed
66,330 vectors in 961 blocks on native O3, the ASan and UBSan build,
Pilot and Node Wasm. Together with the earlier rows this is 147,982
vectors in 1,530 blocks. The three-module ABI passed Lean verification
on native64 and wasm32 with 673 of 903 sites approved on each target.
The tests for all 287 schema fields and the two nested API tests run
separately from the vector blocks.

## Timing after the compiler and API updates

[observed] The new [arithmetic pairs](oracle/pin378-samples.csv) and
[geometry pairs](oracle/pin378-geo-samples.csv) use the same decision
rule, four warmups and twenty measured samples. Values are median
paired changes in percent, with the same rank intervals. Positive
values mean K took longer. Geometry uses the shipping implementation
for the same operations. It has no matched compact control.

| Workload | K versus shipping | K versus matched |
|---|---:|---:|
| Prefix | −22.56 [−23.46, 11.05] | +63.73 [63.56, 64.80] |
| Packing before | +52.90 [52.04, 55.67] | +56.90 [54.74, 57.16] |
| One credit | +566.72 [560.05, 596.51] | +90.62 [89.43, 90.98] |
| 64 credits | +366.55 [366.01, 367.82] | +170.38 [169.82, 170.86] |
| Cross alignment and sides | +203.14 [139.42, 814.97] | — |
| Construct and place | +344.04 [341.92, 347.38] | — |
| Source order | +212.19 [208.17, 243.75] | — |

[observed] The [arithmetic-only example](oracle/pin378-edges.csv)
changed −23.46% [−37.12, 3.14] against shipping and +1.93% [−25.09,
29.06] against matched Rust. The [three-module example](oracle/pin378-geo-edges.csv)
took 41.07 ms versus 40.46 ms. The paired change was +2.38% [−13.68,
24.20]. The duplicate changed −8.66% [−36.30, 17.32]. Median peak RSS
was 4,071,424 bytes for K and 4,104,192 for stock. Row and queue
storage costs are unchanged. These measurements ran on a busy shared
machine during verification. Control variability and the wide intervals
leave integrated parity unresolved.

[inferred] Keep shipping Rust. The new compiler addresses unknown calls,
the system archiver and some Lean cutpoints. It does not remove the
record call boundary, scratch conversion, repeated calculation-table
copies or arena limitation on Wasm. The next integrated profiling pass
should separately measure data projection, length resolution and calls
per credit once the frame and item owners are present. This experiment
proposes no new syntax or safety exception.


## Integral functions and the ff3c572c6 merge

[observed] The revised porting rules specify rust-lang/libm 0.2.16 for
floating-point library functions. PhaseShares::next uses round from the
platform or libm, depending on exact_core_no_std. Use the unchanged
[integral module](vendor/base/libm/integral.lsrk) and its license. Keep
the same product and final saturating cast. Production converts the
limited share directly to i64. The Rust test model also calls trunc.

[observed] The answer harness now compiles both Rust paths from the
same files, enabling exact_core_no_std on the second pass. It checks
all answer bytes. An additional [oracle](oracle/integral.rs) records
the round and trunc result bits before any integer conversion. It
collects distinct products from the share inputs and adds adjacent
values around zero, halves, the integral precision limit and the largest
finite value of each sign. On macOS arm64 the two platform histograms
each have 46,492 at zero ULP and zero differences. K matched the pinned
crate on all 92,984 outputs in 182 blocks on each of three arms and
on Wasm. These vectors supplement the other 147,982 flex cases.

[observed] Importing base_round as a scalar function failed both
allocation proofs. Keeping the exact integral source in the arithmetic
module and importing only shared.lsrk passes, with 40 of 43 sites
approved. The joined arithmetic pair approved 56 of 65 on each target.
The three-module ABI approved 686 of 916. No contract was removed.

### Rerun with base_round

[observed] With the shared math source, all checksums still match.
The [arithmetic samples](oracle/libm-samples.csv) and
[geometry samples](oracle/libm-geo-samples.csv) use the same paired
protocol. The following are percent changes with rank intervals.

| Workload | K versus shipping | K versus matched |
|---|---:|---:|
| Prefix | −23.81 [−26.36, −21.70] | +64.33 [63.72, 64.92] |
| Packing before | +58.46 [51.09, 59.23] | +65.27 [54.50, 65.58] |
| One credit | +602.43 [588.27, 611.58] | +103.14 [102.85, 105.42] |
| 64 credits | +413.82 [413.01, 468.78] | +195.92 [192.79, 196.15] |
| Cross alignment and sides | +216.91 [216.34, 217.34] | — |
| Construct and place | +348.00 [346.55, 390.30] | — |
| Source order | +263.08 [201.57, 734.52] | — |

[observed] The [arithmetic example](oracle/libm-edges.csv) changed
−3.64% [−13.01, 4.78] versus shipping, −10.85% [−23.14, 6.73] versus
matched. Median peak RSS was 4,112,384 bytes for stock and 4,096,000
for both alternatives. The [three-module example](oracle/libm-geo-edges.csv)
changed −1.39% [−28.66, 36.76] versus stock with the duplicate at
+2.68% [−21.42, 35.70]. Median peak RSS was 4,046,848 bytes versus
4,128,768 stock. The one-credit median was 1.599 ms in K, 0.787 ms
in matched Rust and 0.230 ms in stock Rust. The 32-row line still
uses 1,356 bytes versus 1,872 stock. No integrated speedup can be
inferred. Even the direction of the paired change is unresolved. The
single-credit regression rules out adoption.

## Item and dependency refresh at 95645d51d

[observed] Item now uses the core metric constructor, API baselines,
lengths and gutters. The [item study](item/research.md) records paired
results and memory. The [adapter](item/oracle/adapter) joins the K
library at run time. A merged dependency snapshot supplies 102 exact
copies, including API observation, job and transaction fragments and
additional block geometry. The upstream graph and job ports still
have partial rows. This group only borrows API-owned tree and arena
fields. No local implementation of a missing solver enters item.

[observed] A first grid fixture set overflow-x to Hidden. Style
normalization turned overflow-y into Auto, rejecting natural height
before its track checks. Setting both axes and directly observing
row_track_independent exposes those branches. A mutation allowing
depth 13 trapped while asking for the next unrecorded node. The gate
counts both a wrong return and a Wasm trap as runtime rejection. It
requires successful compilation of every explicit negative control.

## Shared lengths and base snapshot 005

[observed] The merge of 57ddbe47c brings a new API lengths snapshot.
Its manifest now needs five libm sources from 005. They match base
byte for byte. The former lengths/core_power copy is gone. The invalid
calc index case now has the distinct LA_LENGTHS_BAD_ID result. The
private geometry guard requires that diagnostic and the seeded fault
changes it back to LU_NAN_INPUT. A count of 119 vendored K sources
includes the new API jobs, observations, transactions, block intrinsic
and empty geometry helpers. The API text group still lists base 002.
Flex uses no Unicode case mapping.

## Fast admission

[observed] The [group study](fast/research.md) includes the same driver
with stock and K dependencies. The matched comparison overlaps parity.
Shipping Rust wins on the diagnostic workload and on share_edges. The
cursor is the shared layout API implementation. There is no local tree
stand-in in this group. The public static names are checked against K.

## Measuring child contributions

[observed] The [measurement experiment](measure/research.md) compares
the frame under the real Rust API. It spends less time than the original
frame linked with K item and geometry operations. The shipping stack
still wins overall. The frame uses a packed view of the API column
predicate. It checks the display range, replacement flag and raw presence
of count or width. This is the projection of
la_box_style_establishes_columns needed by this driver. The job's BoxChildren cursor remains
an API service. The adapter does not implement a second traversal.

[observed] Compiler update 3 accepts the full native and Wasm production
joins with 124 shared sources. The API supplied projection, boundary,
observation and two more transaction modules. They are copied unchanged.
The full check rebuilds the groups with the pin from the environment.

## Compiler 2f0700f0 paired reruns

[observed] These are ratios of elapsed nanoseconds from the same
round. Values show the median and the middle ten of 20 rounds.
The control repeats shipping Rust. The matched denominator uses
the comparison implementation for the workload described above.
A dash means only the shipping comparator applies. Peak RSS values
are process medians in bytes in shipping and linked order.

| Workload and raw pairs | K / shipping | K / matched | Control / shipping | Peak RSS |
|---|---|---|---|---|
| [edges](oracle/pin2f0700f0-edges.csv) | 0.847 (0.677–1.056) | 0.747 (0.606–0.961) | 0.830 (0.696–1.082) | 4,120,576 / 4,096,000 |
| [geo_edge](oracle/pin2f0700f0-geo-edges.csv) | 1.205 (1.094–1.308) | — | 1.040 (0.966–1.102) | 4,128,768 / 4,087,808 |
| [construct_place](oracle/pin2f0700f0-geo-samples.csv) | 4.447 (4.431–4.810) | — | 0.997 (0.990–0.999) | — |
| [cross](oracle/pin2f0700f0-geo-samples.csv) | 2.552 (2.332–2.972) | — | 1.001 (0.996–1.446) | — |
| [source_order](oracle/pin2f0700f0-geo-samples.csv) | 3.471 (3.442–3.762) | — | 1.005 (0.991–1.012) | — |
| [before](oracle/pin2f0700f0-samples.csv) | 1.547 (1.546–1.549) | 1.566 (1.564–1.568) | 1.001 (1.000–1.004) | — |
| [freeze](oracle/pin2f0700f0-samples.csv) | 6.945 (6.829–8.808) | 2.046 (2.016–2.235) | 0.997 (0.988–1.001) | — |
| [freeze64](oracle/pin2f0700f0-samples.csv) | 5.414 (5.077–11.897) | 2.953 (2.894–5.189) | 0.999 (0.993–1.001) | — |
| [prefix](oracle/pin2f0700f0-samples.csv) | 0.772 (0.757–0.786) | 1.638 (1.637–1.645) | 1.000 (0.998–1.000) | — |
| [item_edge](item/oracle/pin2f0700f0-item-edges.csv) | 1.533 (1.077–1.784) | — | 0.944 (0.638–1.204) | 4,112,384 / 4,136,960 |
| [item](item/oracle/pin2f0700f0-item-samples.csv) | 12.182 (12.011–12.231) | 2.694 (2.171–2.775) | 0.995 (0.989–0.999) | — |
| [fast_edge](fast/oracle/pin2f0700f0-fast-edges.csv) | 1.394 (1.069–1.883) | — | 0.912 (0.774–1.174) | 4,112,384 / 4,186,112 |
| [diagnose](fast/oracle/pin2f0700f0-fast-samples.csv) | 5.165 (4.698–6.201) | 0.982 (0.936–1.046) | 0.987 (0.960–1.000) | — |
| [measure_edge](measure/oracle/pin2f0700f0-measure-edges.csv) | 1.759 (1.650–1.916) | — | 0.940 (0.870–1.110) | 4,112,384 / 4,161,536 |
| [intrinsic](measure/oracle/pin2f0700f0-measure-samples.csv) | 6.272 (6.038–8.533) | 0.703 (0.635–0.828) | 0.986 (0.977–0.998) | — |

[observed] The matched intrinsic driver improves on the control with K
dependencies. The shipping measurements for item, admission and intrinsic
still show large gaps. The prefix kernel wins against shipping and loses
against the matched control. The core example has a large duplicate-Rust
shift and cannot establish parity. Keep shipping Rust in all cases.

## Saved columns

[observed] The [resume comparison](layout/research.md) exercises the
draft, child holds, source order and optional tail shortcut. The full
graph overflow projection is available through API graph values and
lifetime. The adapter uses the original API cache and child list.
The 40-fault rerun rejected all changes after adding cursor endpoints,
the column writing-mode guard and a logical alignment case.

### Line layout through fragment publication

The startup, line, placement and publication checkpoint uses the same
K dependencies on both sides of a matched comparison, with K resume
in both. Shipping uses the original crate. The matched arm uses the
original Rust Layout on the ported prerequisites. In the linked arm
K controls line formation and packing, placements, scroll state and
the contents of the published fragment. Rust still dispatches phases
and supplies collection backing. No claim of an integrated K solver.

`layout/oracle/pre-clamp-drivers.csv` records 20 rotated pairs following
four warmups, with a second shipping run. Intervals are sorted ratios
6 through 15 inclusive, a nonparametric 95.9% interval for the median
under independent pairs. The host is shared. Times include process
startup. CPU contention and the cost of projecting every field across
the ABI are part of this baseline.

| Workload | Shipping / matched / K median ms | K / shipping | K / matched | Control / shipping | Shipping / matched / K median peak bytes |
|---|---|---|---|---|---|
| 512 frames of 24 items | 4.367 / 10.615 / 10.659 | 2.430 [2.318, 2.495] | 1.001 [0.964, 1.058] | 0.979 [0.870, 1.054] | 2949120 / 3014656 / 3039232 |
| 12 passes over 177 browser fixtures | 13.301 / 16.799 / 18.823 | 1.450 [1.332, 1.495] | 1.115 [1.079, 1.215] | 1.026 [0.962, 1.067] | 3751936 / 3801088 / 3866624 |

The line checksum was 7929104051823484160 in every arm. Frame sizes
were 920 / 952 / 952 bytes and Line stayed 112. Line images were
427696 / 444880 / 444400 bytes and browser images were 932128 /
983264 / 999728. The noisy line comparison against matched Rust leaves
parity unresolved. Browser layout regressed against both controls.
Preserve shipping Rust. Profile field projection, per-call allocation
and collection storage together after integration. Replacing many small
calls with a persistent K frame must preserve per-credit progress and
the exact order of arena transfers.

The startup replay lacked a nonempty prior column with raw text and a
live hold during cancellation. Both changed the mutation results. A
borrowed inset failure must leave the child alive, while a donated hold
on the same failure is released. Both ownership modes are now exercised.
K checks projected bounds using the vendored scroll implementation.
Scratch API accessors copy the four private extrema and the debug visit
delta. An editable tail currently becomes a read-only slice, so the
writer accepts a mutable slice and an offset. A checked mutable window
would remove that manual offset from each update.

The publication boundary surfaced a difference hidden by the Rust
arena. Inserting a scroll box clamps both baselines. The initial K
result differed on 69 newly observed calls, beginning with -37 versus
zero at vector 70,377. Moving clamping into K with la_graph_clamp
restores agreement before the adapter calls the arena. The corrected
checkpoint passes 73,708 vectors on Wasm and 852 native blocks on
three arms. All 91 explicit faults were refused. Of 200 further
seeded changes, 199 were refused. The remaining change compares zero
free space with >= instead of > under Stretch or Normal. Either
branch adds zero to the offset and line height.

After correcting publication, the same two comparisons ran again.
The 20 pairs are in `layout/oracle/before-phase-drivers.csv`. Sizes
and checksums were unchanged. Control variation was larger in the
second run. Both workloads still regress against shipping Rust.

| Workload | Shipping / matched / K median ms | K / shipping | K / matched | Control / shipping | Shipping / matched / K median peak bytes |
|---|---|---|---|---|---|
| Lines | 5.786 / 11.431 / 11.944 | 2.071 [1.675, 2.429] | 1.032 [0.950, 1.079] | 0.920 [0.825, 1.225] | 2965504 / 3014656 / 3031040 |
| Browser | 16.552 / 19.945 / 22.439 | 1.300 [1.151, 1.530] | 1.148 [1.014, 1.206] | 0.965 [0.882, 1.290] | 3751936 / 3817472 / 3899392 |

### Flex scheduling, order and positioned children

The phase machine now covers text scanning, line and cross sizing,
fitted minima, stretch, descendants, positioned children and resume
fallback. The ABI uses borrowed words for the active fields and a
small result for each edit. Buffer allocation and the storage of
Rust-facing API handles remain visible adapter costs. K chooses the
next operation and the edits, including the requested capacities.
Each hot action asks for one unit of credit. Cold and resume walks
pay in their own loops. A refused or suspended action leaves the
unpublished frame with its owner. Returning a fragment transfers the
lists. Cancellation retires any unconsumed final holds.

At 9716deaf9 a local stand-in handled positioning. Merge f871cbfb9
supplied block's K implementation. The joined dependency set now
has 131 unchanged files, including block's flow alignment and
positioned box, and API work, journal, roots and shaping. The flex
projection calls lb_positioned_box_new_with_clearance and
lb_positioned_box_step. The first replay exposed stale width on 597
intrinsic requests. Width is returned only for layout. The normalized
intrinsic basis now comes from la_constraint_space_normalize_for.
The old answer stream and the expanded calculated inset sample pass
on Wasm. The extra 797 calls include opaque entry and child states.

A binary heap replaces the ordered map on the nonzero-order path.
Collection finishes before draining. The discovery index therefore
gives a unique tie breaker. The zero-order queue can still serve
the common case without a heap allocation. Ascending, descending,
equal, extreme and repeated priorities are compared with BTreeMap.
The maximum standalone fixture has 1,023 children.

The layout replays exposed two different aliasing risks. The same
vector may answer more than one question when optional fields are
ignored. The choice replay now validates the sequence of requests
by filling only requested slots. The observer also needs access to
a private block type. Its scratch copy must be distinct from the
unmodified input. The mirror now isolates that crate for the
observer and checks the destination before appending projections.

The [driver study](layout/research.md) records both queue versions
and all 20-pair measurements. Two K source queues now select live
and reusable slots for pending positioned entries. The mixed workload
checks each requested child and placement as well as the charge count.
The final K time was 2.939 times shipping and 1.524 times matched Rust.
The browser fixtures took 1.564 times shipping and 1.306 times matched.
The K build passed correctness checks but has no demonstrated parity.
Shipping Rust stays in place.

### Shared positioning repeat

[observed] The 131-file dependency snapshot calls block's K position
code directly. On the [paired repeat](layout/research.md#shared-block-positioning)
the phase workload took 3.044 times shipping Rust and 1.624 times
matched Rust. Both original checksums and all 191,947 Wasm comparisons
matched. The line control interval missed parity. Keep shipping Rust.

## Published base check and the inline support boundary

[observed] The five-group root check at 79c31b2fc includes 545,969
differential comparisons, 5,215 native blocks and 365 targeted refusals.
The 2cd2451f3 refresh copies nine changed API list, work and transaction
files. The joint source already includes lu_product through layout/unit.
The copy in API core/product must stay out of the same module.
Block inline, shaping and line construction are outside the flex call
closure. The current [manifest](vendor/SNAPSHOT) uses base 006. The
old unused number file was removed. Each root check matches every
vendored base source and license to its published bytes. The three
files originally under 002 were absent from the coordinator's stale
list but differed from 006 in a local byte comparison.

[observed] The group [study](support/research.md) records the
projection and release costs. An integration-only control sets
FX_TEST_SKIP_K in a second process. It returns an error at the
generated Rust binding before dispatch to K for functions in that
group. Successful compilation and a test failure with the skipped
function name are required. The reported names show which entries
the suite reached before failing. This single group-wide substitution
cannot prove independent coverage for every ABI function. The other
controls operate on the K source and committed answers.

[observed] The final 20-pair support run gives median ratios of 3.420,
1.746 and 1.140 against shipping Rust for line resolution, absolute
layout and the edge driver. Against matched Rust the ratios are 2.337,
1.802 and 0.992. The last interval spans 1. Keep Rust on all three.

## Incremental edits and the row declaration

[observed] The [patch study](patch/research.md) measures eight
column edits and eight row edits in repeat drivers over the same
dependencies. The median paired cost was 2.114 times matched Rust
on columns and 1.549 on wrapped rows. Both arms paid for the same
K support library. The 1.007 ratio on share_edges against that
control remains unresolved. The shipping baseline is faster on
both patch drivers. The transaction projects a complete row for
every child even when the edited span is short. Profile this
projection in the joined solver before proposing adoption.

[observed] On 9d7587d8 a mutable slice requires its element type
in the calling module. The production join already does this. For
the separate two-module build we now split the frozen declarations
in the build directory, placing FxTarget in distribution and leaving
the other imports in shared. The independent sibling test imports
all 30 records and reads all 287 fields. The [array
trial](record-arrays.rfc.md) documents the local capacity limit.

## Compiler 9d7587d8 paired reruns

[observed] These are ratios of elapsed nanoseconds from the same
round. Values show the median and the middle ten of 20 rounds.
The control repeats shipping Rust. The matched denominator uses
the comparison implementation for the workload described above.
A dash means only the shipping comparator applies. Peak RSS values
are process medians in bytes in shipping and linked order.

| Workload and raw pairs | K / shipping | K / matched | Control / shipping | Peak RSS |
|---|---|---|---|---|
| [edges](oracle/pin9d7587d8-edges.csv) | 1.012 (0.975–1.101) | 1.043 (0.961–1.103) | 0.997 (0.965–1.026) | 4,096,000 / 4,096,000 |
| [geo_edge](oracle/pin9d7587d8-geo-edges.csv) | 1.121 (1.039–1.164) | — | 1.012 (0.927–1.043) | 4,104,192 / 4,014,080 |
| [construct_place](oracle/pin9d7587d8-geo-samples.csv) | 4.424 (4.415–4.439) | — | 1.000 (0.997–1.003) | — |
| [cross](oracle/pin9d7587d8-geo-samples.csv) | 2.720 (2.700–2.731) | — | 0.997 (0.994–1.003) | — |
| [source_order](oracle/pin9d7587d8-geo-samples.csv) | 3.205 (3.073–3.286) | — | 1.003 (0.996–1.022) | — |
| [before](oracle/pin9d7587d8-samples.csv) | 1.507 (1.477–1.521) | 1.542 (1.483–1.585) | 1.001 (0.977–1.060) | — |
| [freeze](oracle/pin9d7587d8-samples.csv) | 9.226 (9.075–9.822) | 2.651 (2.492–2.692) | 1.001 (0.997–1.021) | — |
| [freeze64](oracle/pin9d7587d8-samples.csv) | 5.384 (5.050–5.825) | 2.951 (2.915–3.109) | 1.001 (0.997–1.002) | — |
| [prefix](oracle/pin9d7587d8-samples.csv) | 0.767 (0.754–0.779) | 1.637 (1.636–1.645) | 0.999 (0.992–1.001) | — |
| [item_edge](item/oracle/pin9d7587d8-item-edges.csv) | 1.622 (1.515–1.730) | — | 0.983 (0.947–1.038) | 4,104,192 / 4,128,768 |
| [item](item/oracle/pin9d7587d8-item-samples.csv) | 12.397 (12.201–12.719) | 2.854 (2.738–2.962) | 0.993 (0.990–0.994) | — |
| [fast_edge](fast/oracle/pin9d7587d8-fast-edges.csv) | 1.612 (1.503–1.661) | — | 0.997 (0.945–1.060) | 4,104,192 / 4,243,456 |
| [diagnose](fast/oracle/pin9d7587d8-fast-samples.csv) | 4.982 (4.841–5.465) | 0.989 (0.957–1.031) | 0.991 (0.975–0.996) | — |
| [measure_edge](measure/oracle/pin9d7587d8-measure-edges.csv) | 1.653 (1.387–1.827) | — | 0.907 (0.834–0.983) | 4,128,768 / 4,128,768 |
| [intrinsic](measure/oracle/pin9d7587d8-measure-samples.csv) | 6.386 (5.959–7.576) | 0.696 (0.592–0.809) | 0.969 (0.830–0.988) | — |

[observed] The following [layout phase](layout/oracle/pin9d7587d8-layout-drivers.csv),
[resume](layout/oracle/pin9d7587d8-layout-samples.csv),
[edge](layout/oracle/pin9d7587d8-layout-edges.csv) and
[support](support/oracle/pin9d7587d8-support-drivers.csv) measurements
use the same order statistics. Times and process peak memory are in
shipping, matched and linked order. The layout edge has only the
shipping and linked implementations. The patch group uses this pin
in its [first baseline](patch/research.md).

| Workload | Median ms | K / shipping | K / matched | Control / shipping | Peak RSS bytes |
|---|---|---|---|---|---|
| resume | 0.423 / 0.665 / 1.024 | 2.422 [2.381, 2.455] | 1.534 [1.510, 1.557] | 0.999 [0.985, 1.022] | — |
| layout_edge | 17.533 / 37.291 | 2.117 [2.059, 2.152] | — | 0.952 [0.859, 1.046] | 4079616 / 4227072 |
| browser_driver | 13.054 / 16.329 / 20.306 | 1.525 [1.483, 1.640] | 1.266 [1.197, 1.304] | 1.011 [0.959, 1.039] | 3735552 / 3809280 / 3899392 |
| line_driver | 4.110 / 10.225 / 10.741 | 2.624 [2.550, 2.724] | 1.056 [1.017, 1.102] | 1.040 [0.896, 1.076] | 2949120 / 3022848 / 3047424 |
| phase_driver | 4.306 / 7.645 / 12.182 | 2.829 [2.636, 3.088] | 1.577 [1.475, 1.634] | 1.036 [0.918, 1.112] | 3227648 / 3309568 / 3473408 |
| simple_line | 7.659 10.045 24.164 | 3.135 [2.410, 3.607] | 2.220 [1.953, 2.832] | 0.938 [0.794, 1.028] | 2490368.0 2506752.0 2703360.0 |
| absolute_layout | 3.556 3.631 5.593 | 1.627 [1.439, 1.667] | 1.507 [1.351, 1.648] | 0.974 [0.904, 1.123] | 4554752.0 4603904.0 4702208.0 |
| share_edges | 18.657 23.901 22.011 | 1.201 [1.118, 1.317] | 1.014 [0.884, 1.178] | 1.028 [0.929, 1.097] | 4046848.0 4079616.0 4202496.0 |

[observed] Prefix beats shipping on this sample but loses against
matched Rust. The intrinsic probe beats the matched implementation
and remains slower than shipping. No primary set meets the adoption
threshold. The 9d7587d8 build retains runtime guards where Lean no
longer discharges a bound, including one fewer approved site in
support than the previous run. No guard was removed to recover a count.

## Synchronous layout

[observed] The [simple solver study](simple/research.md) measures
the private inline path with the validated subtree flag. Over 20
rotating pairs the linked driver took 7.739 times shipping Rust on
rows and 7.893 times on columns. The matched comparison isolates
adding simple layout over the same dependency stack. Its ratios were
4.029 and 4.094. The complete share_edges driver took 1.155 times
shipping Rust. Profile item transfers and allocation in the joined
solver before making a performance claim. Keep shipping Rust.

## Integrated frame study

[observed] The [frame mapping](frame/README.md) and
[comparison](frame/research.md) cover the complete experimental link.
The eight preceding groups run through the API job with K control of
frame initialization, recycling, dispatch, budget decisions and
saved placements. Rust owns the job's trait-object handles, the
backing storage lent through the API, and the callbacks requested by
K. The unmodified test files remain the oracle. Only scratch copies
carry observers. The job guard that rejects sideways writing before
frame allocation uses the published K API rule on the linked path.

The example owns its table in K and requests the actual layout
factories. Validation of generated headers and items runs inside the
check. It compares 2,000,516 outcomes, including rejected fields.
The sampled boundary change that accepted a decimal digit of value
ten now fails on the committed vectors. The [frame study](frame/research.md)
records the other initial misses and how to reproduce the audit.

[observed] The original integrated median paired time was 2.086
times shipping. A separate profile counted 982,376 K calls, with
routing and dispatch the two most frequent. Forced inlining in the
three busiest forwarding functions yielded an integrated ratio of
0.892 against the ordinary link with an interval of 0.655 to 1.042.
That experiment remains 2.308 times shipping in its paired rerun.
Neither shows parity. Retain shipping Rust. No language change is
needed to run the experiment on the present compiler. Review seats
are still open under the lane brief.

## Closing inventory

[observed] The merged root check on 9d7587d8 covers all 22 Rust
files, 13,538 lines, at rung 3. Fifteen implementation and example
files account for 10,223 lines. Seven Rust test files account for
3,315. Each file occurs once. The nine reports contain 658,519
differential inputs across 6,819 three-arm test blocks plus Wasm.
These are sums of group observations. A single job can contribute
to several groups. The 549 explicit faults were refused. The
separate samples rejected 2,164 of 2,200 changes. The other 36
have equivalence notes. No independent audit is claimed.

The [merged build](vendor/link.json) verifies 3,338 symbols on
native64 and 3,307 on Wasm. Lean approved 12,236 of 21,191 sites
and 12,105 of 21,024 respectively. The remaining 8,955 and 8,919
checks stay in the programs. The import probe read the 287 fields
of 30 records. Both projection tests passed on all three arms.
Every linked suite matched the original 67 release flex, 68 debug
flex, and 155 release block successes with the same 20 block tests
ignored. Omitting K calls caused failure in all nine integrations.
The frame suite links the whole solver and the example. Repetition
of a suite in isolated group checks does not increase its test count.

## Storage at group boundaries on 335a4d45

[observed] The [inventory](SEAMS.tsv) follows references in the
full solver. The previous reports called all implementation files
complete. Five still contained a Rust choice of slot, result write
or stored callback. They total 3,108 distinct lines. The line and
cold layout rows belong to two entries. The field views of styles,
metrics and items convert the live API data at calls. No change to
the frozen 30 records or the API schema was needed.

[observed] The shared target change preserves a single initialized
span across pauses and calls `fx_run` for a credit, including pass
boundaries. Its public header holds the live length. K requests
growth, creates each row, installs a late minimum and publishes the
reverse result. Only the private unit tests of the linked solver
require the old CSS-shaped input. The isolated groups that still use
the original Rust layout keep their earlier compatibility view.
The sibling build borrows typed rows on both targets without moving
a declaration between modules. The [caller](shared/test_targets.lsrk)
tests exact capacity, short loans, overflow guards, untouched adjacent
storage, repeated use and the last reverse write. All 40 mutations
were tried on this file via `python3 -B oracle/seam_audit.py targets`.
The single surviving comparison has equal return values at the point
where the decision changes. See [the sample](shared/kmutate.tsv) and
[the proof](shared/mutation-survivors.tsv). The earlier 2,200
mutations stay attributed to their original runs.

[inferred] Compare the storage on a line of 32 items with one
allocation reused for 4,096 cycles. All paths use the original Rust
factor and PhaseShares arithmetic to isolate the cost of moving the
rows. Compare the original Rust Target and a duplicate against Rust
on the K layout and the actual checked K interface. Include ABI
growth queries, initialization, reverse lookup and publication.
The matched Rust combines its capacity guard with append. K pays
separate calls for those two tasks. Use four warmups, rotate all
four paths for twenty paired rounds and assert equal checksums.
The size calculation includes the vector and header with padding
plus the initialized slots. Allocator metadata is excluded.

[observed] The [paired sample](oracle/pin335a4d45-samples.csv) used
the deployed compiler and rustc 1.100.1. The ranges below use ordered
observations 6 and 15 of twenty paired ratios, a two-sided 95.86%
sign interval for the population median under independent draws.
Shared-machine contention and serial dependence limit that inference.
All checksums agreed.

| Workload | K median ns | K / shipping, median [range] | K / matched, median [range] |
| --- | ---: | --- | --- |
| Prefix | 1,096,750 | 0.773 [0.767, 0.781] | 1.636 [1.623, 1.642] |
| Packing offset | 510,501 | 1.595 [1.578, 1.662] | 1.576 [1.559, 1.617] |
| Freeze, credit 1 | 2,106,938 | 9.117 [9.102, 9.258] | 2.631 [2.626, 2.678] |
| Freeze, credit 64 | 1,142,542 | 4.939 [4.910, 4.951] | 2.899 [2.868, 2.912] |
| Target stack | 1,143,104 | 1.803 [1.730, 1.816] | 1.804 [1.496, 1.821] |

[observed] The target stack used 1,312 bytes for K or matched Rust
and 1,816 bytes for shipping. The repeated shipping control on this
case was 0.995 [0.945, 0.997] times the first shipping arm. Resolution
used 891 credits for 32 rows. One row is 40 bytes in K and 56 in
shipping. The 72-byte K cursor plus four progress bytes compares
with 80 for shipping. Memory savings do not close the timing gap.
The evidence supports retaining shipping Rust. The separate calls
to reserve, initialize, look up and finish offer a specific candidate
for integration profiling. No language change is necessary for
these calls. A reborrow of an edit slice as a read view within a
single operation remains an ergonomic issue.

### First integrated comparison after sharing targets

[observed] The [whole-program samples](frame/oracle/pin335a4d45-target-drivers.csv)
use the same rotating four-arm design. Here the matched arm runs
the original Rust frame over K subgroups. It isolates the incremental
cost of the last group. The shipping arm exercises all the original
implementations. Compare both. Times include process launch, so
contention on this machine affects small workloads. The pool control
alone spanned 0.550 to 1.191 times shipping. No tie proves parity.

| Workload | K / shipping | K / matched | Median peak bytes for Rust, matched, K |
| --- | --- | --- | --- |
| Pooled work | 1.150 [0.707, 1.811] | 1.310 [0.770, 1.506] | 2,605,056, 2,654,208, 2,637,824 |
| Moved input | 1.845 [1.320, 2.507] | 1.680 [1.243, 2.196] | 2,588,672, 2,588,672, 2,555,904 |
| Edge table | 2.270 [1.884, 2.650] | 1.088 [0.896, 1.337] | 4,014,080, 4,292,608, 4,407,296 |

[observed] The layout and full frame adapters each passed 67 release
and 68 debug flex tests including Wasm and 155 dependent tests with
20 ignored. Both links rejected an omitted append, an omitted final
stack write, a zero size substituted after lookup and a premature
done result after a real one-credit offer. The direct build and
sibling tests are in [the target report](shared/target-build.json).

### Update 7

[observed] The compiler changed during the first combined check of
this change. That run was interrupted at support, exit 143. Its
partial results are excluded from the new check. The separately
completed 335a4d45 timings and direct integrations above retain
their original attribution. On 3214567e the same joined target
source gained 11 Lean approvals on each target before the vendor
refresh. The newer block alignment now uses the owner's shared
dispatch record and lookup. Both files are included in the new
joined build. The base sources used here match snapshot 007 too.

[observed] The compiler now accepts a local fixed array of the
imported target row. A new sibling test lends it for both reads and
edits on all three native arms. The test also builds with the Wasm
caller. Repeating just the target sample after changing this test
gave the same 39 refusals and one equivalent change. Native results
are checked for the expected path, completed status and exact case
outcomes. A rejected entry or a timeout cannot establish that a
seeded fault was detected. Each invocation names one file. There
were no omitted argument paths to restore.

[observed] The first new combined run reached both joined builds
and seven successful subgroup checks. Cargo then reused the layout
API linked against a different flex archive and returned E0463 for
frame. The job in the disposable copy now includes both archive
digests. An isolated frame link then passed 67 release, 68 debug
and 155 dependent tests, with 20 ignored in the dependent. Starting
two stock checks at once exposed a second issue. The nested Cargo
build could unlink share_edges.wasm before Bun read it. Item failed
with ENOENT and the run was stopped. A file lock now extends through
the entire stock test process. Each other build has its own target
directory. Neither interrupted run counts as a combined pass.

[observed] These [section measurements](oracle/pin3214567e-samples.csv)
use compiler 3214567e and the same protocol as the 335a4d45 run.
The two reference arms reproduce the shipping implementation and
its duplicate. The matched arm uses the same row layout as K.

| Workload | Median K ns | K / shipping | K / matched |
| --- | ---: | --- | --- |
| Prefix | 1,096,250 | 0.762 [0.754, 0.769] | 1.640 [1.636, 1.648] |
| Packing offset | 484,979 | 1.586 [1.577, 1.590] | 1.563 [1.562, 1.566] |
| Freeze, credit 1 | 2,109,458 | 9.206 [9.105, 9.248] | 2.631 [2.620, 2.686] |
| Freeze, credit 64 | 1,124,125 | 5.691 [4.992, 5.790] | 2.900 [2.878, 2.940] |
| Target stack | 1,142,708 | 1.813 [1.801, 1.875] | 1.810 [1.805, 1.821] |

[observed] The 32-slot comparison again used 1,312 bytes in K and
matched Rust and 1,816 bytes in shipping Rust. The paired shipping
control was 0.993 [0.983, 1.000] for the target stack. Its K time
regressed relative to both references. Keep shipping Rust.

[observed] With the corrected harness both `./check.sh build` and
`./check.sh` passed on native64 and wasm32 with identical joined
source digests. All nine suites matched their Rust controls. Each
of layout and frame rejected all four target faults. Distribution
and fast path return to complete, covering 757 lines. Layout and
cold layout still need the pending queue. The [per-change
record](shared/checks.tsv) counts each newly complete file once.
Adoption here means that the experimental consumer uses the shared
interface. It does not authorize a production switch.

### Pending storage

[observed] The inherited code kept typed payload slots in Rust and
used K to order slot numbers. The new [queue](shared/pending.lsrk)
keeps the live range in a public K record. Each append, lookup,
compaction and removal operates on the words of the entry itself.
The first grant holds two slots. On reaching the tail, K compacts
if at least half of the occupied prefix has drained or if growth
would exceed the u32 word limit. Otherwise it requests more storage.
There is room for at most 252,645,135 full entries. An unsuccessful
append leaves the record and span intact. The adapter resizes a
zero-initialized allocation to the exact length requested by K.

[observed] The layout API owns both the optional fields and the
17-word format. Its record cannot cross modules in a numeric row
slice because it includes booleans. The binding builder adds an ABI
export to the owner's projection in scratch. Rust supplies the
input record and decodes the returned words into the pinned enums.
The [vendored sources](vendor/SNAPSHOT) include the API's portable
tree implementation for aggregate builds. Its scan now uses two
classifier functions in admission. Isolated groups take those two
definitions unchanged. The aggregate build links the complete file.

[observed] The first queue sample let two changes through. The
sibling tests now also cover the largest doubling boundary and
an append with space at the tail. Repeating the changed sample
on 335a4d45 refused all 40 changes. The production file and these
test cases have not changed since that sample.

[observed] The direct and combined checks passed for native64
and wasm32 with matching source digests. All nine groups agreed
with the unmodified Rust suites. In both layout and frame the
suite failed on a skipped append to the queue and on a false
empty result after a real pop. The four target controls also
failed as intended in both groups. This completes layout.rs
and layout/cold.rs, 2,064 lines together.

### Selecting the child cursor

[observed] The stored choice is already in the frozen frame header.
It lives longer than a single offer, so an immediate function
parameter would not represent the full lifetime. K decodes the
measured byte to a private sum and matches it to the two API
constructors in [factory.lsrk](shared/factory.lsrk). The five-word
cursor includes the mode and parent. The trait adapter uses the
returned words to construct the API value. There is no stored Rust
function pointer. The sibling check exercises both choices, an
out-of-range tag and a short span with an intact adjacent sentinel.
The sample on 335a4d45 rejected all 11 possible changes. We kept the
same K file and tests for the 3214567e combined run.

### Queue and child section costs on 3214567e

[observed] The [driver](oracle/bench_shared.rs) uses the generated
production binding and the real adapter conversions. It runs four
warmups and twenty rotating paired rounds with the same interval
convention as the target study. The [raw measurements](oracle/pin3214567e-shared.csv)
include both copies of the shipping arm. All four arms returned
matching checksums. Queue inputs also round-trip through the API
word projection with both optional values present and absent.

| Workload | K median ns | K / shipping | K / matched | Control / shipping |
| --- | ---: | --- | --- | --- |
| Pending entries | 1,171,584 | 7.194 [6.944, 15.238] | 2.913 [2.844, 12.133] | 0.997 [0.986, 1.000] |
| Child cursors | 396,688 | 1.147 [1.146, 1.149] | 1.065 [1.064, 1.067] | 1.000 [0.999, 1.001] |

[observed] Each queue starts empty. Repeat 2,048 times, appending
16 entries, removing eight, appending eight, then draining. This
forces compaction in the flat layout. Matched Rust does the same
work on 17-word rows. Shipping uses VecDeque on the Rust API type.
The queue header plus allocated slots cost 864 bytes in shipping
and 2,208 bytes in K or matched Rust, excluding allocator metadata.
That projection is costly even before crossing the ABI. The wide
interval on the K arm also cautions against precise estimates.

[observed] Each cursor round makes 32,768 alternating raw and
measured cursors on a parent with text and counts 16,384 positive
raw tests. The shipping representation calls the stored Rust
function. Matched Rust projects and decodes five cursor words.
K uses the same API constructors and decode through the binding.
The stored selector alone costs eight bytes as a pointer or one as
a tag. This excludes frame padding and the common API cursor and
raw walk allocation. Neither section meets the adoption goal.

### Proving that the calls affect the solver

[observed] The guard is installed only in the test binding. Each
row below comes from a separate release run of the unchanged tests.
The guard emits the fault name when executed. The check requires
that name, a failed test summary and a nonzero process exit. A
compile failure does not count. The numbers count failing tests
per run and cannot be summed as distinct cases.

| Change | Layout | Full frame |
| --- | ---: | ---: |
| Omit target append | 51 | 51 |
| Return zero size after target lookup | 28 | 28 |
| Omit final target write | 5 | 5 |
| Return done after the real resolution step | 13 | 13 |
| Omit pending push | 3 | 3 |
| Report empty after pending pop | 3 | 3 |
| Omit cursor construction | Outside this group | 59 |
| Force a measured cursor | Outside this group | 1 |

[observed] Forcing a measured cursor failed
`childless_flex_charges_each_whitespace_scan_part`. It removes the
raw whitespace scan. The original linked examples and flex tests
still passed with all guards inactive.

[observed] The API owner confirmed both loans at the aa4e82d684
merge. The relevant schema, cursor, projection and graph payload
remain identical to our 03cc742837 snapshot. Tree undo, state and
portable changed upstream during this run. The recorded joined
source keeps the original tested snapshot together. None of these
three files supplies a requested declaration or a local stand-in.

### Integrated profile on 3214567e

[observed] The [untimed edge example](frame/oracle/pin3214567e-frame-counts.csv)
recorded 1,052,068 calls to generated flex functions. The bracketed
rows subdivide fx_f_run. Do not add them again. Routing, layout
dispatch and frame dispatch together account for 685,912 calls.
The example made 42,796 target initializations, 6,735 capacity
queries, 5,580 appends, 8,192 reads and 46 late minimum edits.
It opened 11,923 child cursors and made no pending queue calls.
A measurement on these edges alone cannot establish the queue
cost. The separate pending comparison above exercises compaction.
The counters measure frequency. Timing requires a separate run.

[observed] The [four-arm integrated measurements](frame/oracle/pin3214567e-frame-drivers.csv)
rotate order over twenty rounds after four warmups. Matched Rust
is the shipping frame over the ported subgroups. The duplicate
shipping arm shows wide variation from scheduling and process
startup. Intervals use ordered ratios 6 and 15 as above. Median
peak resident bytes below include the entire process. Each row
lists shipping, matched and K in that order.

| Workload | K / shipping | K / matched | Control / shipping | Median peak bytes |
| --- | --- | --- | --- | --- |
| Pool | 0.904 [0.574, 2.267] | 1.117 [0.580, 1.572] | 1.371 [0.674, 2.614] | 2,605,056 / 2,654,208 / 2,637,824 |
| Moved input | 1.314 [0.822, 2.078] | 1.401 [1.119, 1.797] | 0.927 [0.546, 1.351] | 2,605,056 / 2,588,672 / 2,539,520 |
| Edge table | 2.560 [1.402, 2.757] | 0.903 [0.751, 1.263] | 1.229 [0.846, 1.464] | 3,981,312 / 4,243,456 / 4,456,448 |

[observed] The linked edge executable measured 1,198,512 bytes,
compared with 948,368 shipping and 1,099,008 matched. The pool
and moved fixtures returned identical checksums in all arms. The
edge program asserts the original and moved results on every run.
The pool result is inconclusive. Shipping wins the edge comparison
even though the incremental frame cost is uncertain.

[observed] A [separate run](frame/oracle/pin3214567e-frame-tuned.csv)
forced inlining of the three busiest forwarding functions without
changing K, credit boundaries or payload checks. It repeated the
comparisons in five rotating arms after five warmups. The peak
column gives median bytes for shipping, matched, linked and tuned.

| Workload | Tuned / linked | Tuned / shipping | Tuned / matched | Control / shipping | Peak bytes |
| --- | --- | --- | --- | --- | --- |
| Pool | 0.947 [0.758, 1.142] | 1.230 [0.878, 1.638] | 1.143 [0.831, 1.640] | 1.071 [0.822, 1.248] | 2,605,056 / 2,654,208 / 2,637,824 / 2,637,824 |
| Moved input | 0.975 [0.915, 1.075] | 1.565 [1.188, 1.926] | 1.717 [1.466, 2.033] | 0.918 [0.726, 1.002] | 2,605,056 / 2,596,864 / 2,539,520 / 2,539,520 |
| Edge table | 0.999 [0.945, 1.081] | 2.096 [1.746, 2.324] | 0.959 [0.897, 1.071] | 1.023 [0.822, 1.524] | 3,997,696 / 4,210,688 / 4,456,448 / 4,374,528 |

[inferred] All three tuned versus linked intervals include one.
Leave the ordinary bindings in place. None of the integrated
comparisons supports a switch to K. The section results point to
two more specific costs worth measuring separately, repeated
crossings for one target credit and projection of a 52-byte Rust
entry onto 136 bytes of API words. Keep both presence bits and
all refusal and pause behavior in any future optimization.

## Results after the three shared changes

[observed] On 3214567e the [direct and combined checks](shared/checks.tsv)
passed after each change for both native64 and wasm32. For every
step the joined source hashes agree. The last change completed
lib.rs (287 lines). The three changes close five distinct rows
covering 3,108 lines. No line is counted twice. All nine integrations
matched the pinned Rust results of 67 release flex, 68 debug flex
and 155 release block tests with 20 block tests ignored. Each
rejected omission of its K binding. The final frame rejects eight
individual faults and layout rejects six.

[observed] The [final link](vendor/link.json) has 3,457 native
symbols and 3,426 Wasm symbols. Lean approved 12,635 of 21,945 and
12,504 of 21,778 sites. The remaining 9,310 and 9,274 checks stay
active. The imported schema still contains 30 records with 287
fields. Both projection cases and the four shared tests passed.
Group replay covers 658,519 observations in 6,819 three-arm blocks
plus Wasm and 2,000,516 grammar fields. All 549 explicit faults
were caught. Across the original and new samples, 2,254 of 2,291
changes were rejected. The 37 survivors have equivalence notes.
Two changes on line 32 of support/root.lsrk share one key and
explanation. Only the three new implementation modules were
sampled for this work.

[observed] Rung 3 covers 15 complete files (10,223 lines) and
seven replayed Rust test files (3,315 lines). There are no open
coverage blockers. Independent review and production adoption
remain separate. Performance still favors shipping Rust on the
queue and the edge workload.
