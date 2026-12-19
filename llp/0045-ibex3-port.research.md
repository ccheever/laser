# LLP 0045 — Ibex3 in Laser K

**Type:** Research
**Status:** Draft
**Systems:** Ibex3, Compiler, Language, Interop, Verification
**Author:** Codex
**Date:** 2026-12-16
**Related:** LLP 0034, LLP 0034.002, LLP 0043

## Direction

[confirmed] On 2026-12-16 Charlie Cheever asked to wind down the
large parallel Exact3 effort and focus on porting Ibex to K.

[inferred] Use the [Ibex3 sequence](0034-k-systems-architecture.research.md#writing-ibex3-in-k).
Start at the shared decoder, exercise a real caller, and retain Rust
in production. Reuse the compiler and lessons from the framework port.
Archive the working-set link for [the grapheme study](0036-exact3-graphemes.research.md)
to make room. Keep all its evidence.

## Applying the control goal to Ibex

[inferred] Use the decoder as a test of [how far a K author can tune
one routine](0000.000-fire-goals.principles.md#what-an-exact-request-means).
First decide which result the caller consumes. A boundary walk can
store program counters while disassembly needs whole instructions.
Choose scratch ownership, layout and batching for each consumer.
Then inspect the linked loop. An author should be able to choose
a field extraction or a register sequence inside that loop without
adding a call per bytecode or changing how the caller lends input.

[inferred] Keep the typed Rust decoder and its real callers as
independent references. Test truncation and invalid opcodes as well
as successful decoding. A smaller output or a correct instruction
sequence establishes one useful property. Adoption still requires
correctness, ownership and performance evidence for the full workload.

## Instruction contract

[observed] Ibex3 `59ad00ab323fce7464acc78cd5fcb7b1ae459902`,
`crates/ibex-bc/src/{decode,spec,opcode,disasm}.rs` defines 148 wire
opcodes. At `3b2d0647aca335cf4da8cc4eff19e0099bf731fa` those files
differ only by an additional helper after `decode_all`. The existing
Beam path for structural checks does not return `DecodedInst`.

[inferred] Target the native 64-bit interface with K slices up to
`u32::MAX` bytes. Preserve full input PCs, wire opcode, width, canonical
operation, each operand in declaration order and wrapping start-relative
jump targets. Distinguish end of input, unknown byte and truncation at
the original PC. The [K decoder](../examples/ibex3/bytecode/decode.lsrk)
uses caller scratch. Only a successful batch publishes rows. A short
destination returns a distinct status at the first unplaced instruction.
A malformed instruction there takes precedence. The typed Rust adapter
must withhold all partial results.

## Evaluation plan

[inferred] Primary inputs are the Ibex3 `bench/apps` mini React runtime
and sloppy React dashboard compiled by `ibex3c`. Include all functions.
For each input measure a typed single-instruction walk, full typed
collection per function and the complete disassembler. Compare the same
pinned optimized Rust functions with K including conversion costs.
Also isolate reusable output storage on both sides. Compare exact
outcomes before timing. Alternate order in paired samples, report
median K/Rust time and a 95% interval. Require the upper bound at or
below 1 on every primary comparison for timing parity. Include memory
and ownership evidence. Time compilation separately. A decoder test
cannot establish equivalence of the entire VM or adoption readiness.

## Review and revision

[observed] [Astra](reviews/0045-ibexdec01.astra.md),
[Fable](reviews/0045-ibexdec01.fable.md) and
[Neon](reviews/0045-ibexdec01.neon.md) independently flagged duplicated
wire knowledge and the cost of reconstructing typed results. Replaced
the handwritten width digits, ranges and exception lists with one
256-entry table. [layout.rs](../examples/ibex3/bytecode/layout.rs)
reads OpcodeSpec. Canonical aliases are explicit. The harness checks
the literal against that engine's declarations before every run.
Rust's typed decoding implementation remains independent. Keep u64
targets because a negative displacement at PC zero can wrap beyond u32.

## Results

[observed] Run [compare.py](../examples/ibex3/bytecode/compare.py)
with Laser d84af8783, rustc 1.99.1 and each engine revision's locked
release ibex3c. Both revisions passed the three local tests in Pilot,
native O3 and native with runtime instrumentation. Both Lean and
forced-check native builds matched Rust on all 256 lead bytes, 80
payload patterns each at PCs 0 and 2, all 444 interior cuts, oversized
PCs and the two apps including all interior cuts of their instructions.
Tests compare typed values and the full rows including unused fields.
They check zero, short and exact capacity, error precedence, untouched
tails, retry and the real disassembler including malformed endings.
This samples operands. It does not enumerate the full operand space.

| Engine | Functions | Instructions | Code bytes | Identical disassembly bytes |
|---|---:|---:|---:|---:|
| 59ad00ab | 113 | 7,180 | 26,451 | 237,259 |
| 3b2d0647 | 113 | 6,941 | 25,862 | 231,946 |

[observed] The K exports certify no allocation. The Rust wrapper borrows
shared bytes and exclusive initialized output, checks u32 lengths and
uses generated ABI layout assertions. The adapter keeps scratch private.
Only success converts rows. Raw calls still require the caller to meet
the ABI borrowing contract. Each success advances by 1 to 8 bytes in a
loop bounded by input length. Lean accepted 30/50 sites including tests.
The normal build emitted 20 checks, forced 33. This is partial evidence.
An uncached normal build took 226 ms with a 4,912-byte archive.

[observed] On Apple silicon with 59ad00ab, 36 paired blocks per cell
across three processes, alternating order. Each block repeats a full
app 120 times per side (12 for disassembly). The table gives median
microseconds per app and median paired K/Rust ratios with order statistics
12 and 25 as a conservative nominal 95% median interval under independent
sampling. Adjacent samples can correlate. Rust uses the engine release
profile including fat LTO. Both use identical function slices.

| App | Output | Rust µs | K µs | Ratio [interval] |
|---|---|---:|---:|---|
| Runtime | Typed walk | 30.23 | 41.69 | 1.378 [1.367, 1.396] |
| Dashboard | Typed walk | 24.33 | 33.83 | 1.383 [1.370, 1.409] |
| Runtime | Typed collection | 42.42 | 49.64 | 1.169 [1.144, 1.183] |
| Dashboard | Typed collection | 33.63 | 38.38 | 1.155 [1.117, 1.195] |
| Runtime | Disassembly | 293.50 | 307.19 | 1.044 [1.021, 1.063] |
| Dashboard | Disassembly | 233.07 | 248.41 | 1.061 [1.048, 1.075] |
| Runtime | Reuse, Rust converts to rows | 34.03 | 18.29 | 0.537 [0.531, 0.543] |
| Dashboard | Reuse, Rust converts to rows | 26.77 | 14.91 | 0.556 [0.547, 0.565] |
| Runtime | Reuse, same table and rows | 12.44 | 18.25 | 1.457 [1.434, 1.487] |
| Dashboard | Reuse, same table and rows | 10.09 | 14.74 | 1.457 [1.418, 1.489] |

[observed] Separate Rust allocator instrumentation counts requests and
peak additional live requested bytes with allocate-copy-free growth.
Walks and reuse made zero measured allocations. A reusable 40-byte row
per input byte needs 80,840 and 80,680 bytes for the longest functions.
Collection used 278 and 213 Rust allocations with 61,440 peak bytes vs
66 and 47 allocations with 80,840 and 80,680 peak bytes via K. Consuming
the scratch Vec during conversion removed a second allocation per function.
Disassembly used 346 and 251 allocations with 196,791 and 196,792 peak
bytes on both paths. These exclude allocator overhead and stack.

[inferred] **Keep** the isolated experiment, table generation check and
the matched Rust control. **Revise** integration before considering a
switch. Rust wins all primary comparisons and the equivalent flat loop.
Moving conversion to Rust reverses the apparent result. Disassembly
mostly formats text and rereads operands. Profile a narrower interface
there before claiming a decoder speedup. Preserve Rust in production.

[observed] The [language survey](0045.000-reading-port-code.research.md)
compares this decoder with the larger existing port corpus.

## Native storage and instruction control

[observed] On the arm64 release build at 4d86ca4d5, `query layout`
and the native ABI both give 40 bytes per Instruction. The generated
`decode_all` entry checks that the mutable row span fits `INT32_MAX`
bytes. This limits one native destination to 53,687,091 rows. The
differential driver's one-row-per-byte reservation therefore limits it
to at most that many input bytes even when the actual instruction count
is smaller. The single-instruction input length remains u32. These are
interface limits, not tested capacities or memory availability guarantees.

[observed] The pre-link arm64 object for the revised decoder has a call
from the batch loop to the single instruction function, a stack result,
and a copy to the caller's rows. A scratch build with a private helper
still contained a call. Reproduce with `laser build decode.lsrk --release
--lean --emit-object-listing view --static-lib ./libdecode.a` and inspect
`view/listing.txt`. The listing does not assign time to individual
instructions or characterize the linked engine.

[inferred] A candidate low-level implementation could write the complete
row directly after the same input and capacity checks. Preserve the
portable implementation, exact errors, initialized fields, valid-prefix
semantics and inability to overwrite the untouched tail. Compare against
both the portable form and the matched Rust table before choosing it.

## Explicit representation and call control

[observed] The [direct control trial](0046-direct-control.research.md#ibex)
retains the full operand decoder and adds a separate boundary consumer.
With the named record hint and Lean mask the full row loop reached
0.959× matched Rust time on each input. With all checks forced it
took 1.152× and 1.149×. The integrated disassembler still needed
1.046× and 1.047× in the named Lean runs. These figures use a fresh
control and retain the separately recorded earlier baseline.

[inferred] Keep the experiments and Rust production. Investigate
eliminating the per-instruction boundary on the typed walk and the
40-byte materialization where a consumer does not need it.

## Cache indices during decoding

[observed] [The property consumer](0045.001-cache-use.research.md#measurements)
matched the typed decoder on two real apps and on malformed streams.
Lean-backed inlining in a combined module took 0.964× and 0.965×
matched Rust time. Both intervals cross one. The separate modules
took 1.722× and 1.654×. The late duplicate still lost even with
specialized table reads. Reusing already decoded rows was cheaper.

[inferred] Preserve the two modules as the authoring example and
the combined copy as an experimental control. Carry forward
[direct field membership](0045.001.000-field-membership.rfc.md)
and the improved private record diagnostic. Keep the initializer in
Rust. Measure its integrated work separately if its design changes.

## Register set population

[observed] [The live-set experiment](0046.027-widening-reductions.rfc.md#results)
checks 13,882 sets from the two freshly compiled applications.
Writing a four-word loop in K exposed a limit in proof extraction.
[Counted loops](0046.026-loop-specifications.rfc.md) now support
a scalar reference and two checked instruction sequences without
expanding the source into 64 iterations. No new loop syntax.
Neither app exercises a register above 127. Directed full sets
caught a narrowing error that could have passed both workloads.

[observed] The new traversal can borrow the native representation
under the experiment's layout assumptions. It took 0.559–0.569×
the original Rust method traversal time. A word copy into
preallocated storage followed by K took 1.292–1.399×. On
identical packed input, the widening K loop took 1.093–1.120×
an explicit NEON implementation in Rust. The bit-by-bit portable
K specification took about 45× the matched ordinary Rust time.

[inferred] Keep the experiment and the production Rust path.
Look for a caller whose natural input is a borrowed group of
words. The engine currently owns the data and its layout.
An explicit representation agreement would let the caller
share storage without the experiment's private layout assumption.
Measure single-set calls and the integrated analyzer before
proposing a switch.

## Borrowed words in the emitter

[observed] [The next trial](0046.028-word-views.rfc.md#results)
borrowed arrays of words with ordinary K subscripts and
no knowledge of the engine's private record layout. On both
applications conversion through `words()` cost more than the
population kernel saved. Testing remaining length kept one K
loop invariant and shrank the traversal. The explicit vector
version still took 1.031–1.039× Rust NEON time. The short
integer assembly loop lost to portable K on emptiness.

[observed] The temporary Ibex3 emitter changed four real
emptiness checks. Both passing a temporary array and passing
four scalar words produced identical C to shipping Rust and
the same measured Rust allocation costs. The checks ran
2,879 times for mini-react-runtime and 2,556 times for
sloppy-react-dashboard. Passing the slice took 1.003–1.019×
Cargo release time end to end for module emission. In one
dashboard run the 95% interval excluded parity on the slow
side. The scalar experiment failed to establish parity too.

[inferred] Keep the production emitter intact. Prefer the
typed K view when storage is already a word slice. Revisit
how much work belongs in one call before specializing single
set tests further. Preserve the portable algorithm and compare
it with the same guarantees in every integrated run.

## Borrowing four register sets

[observed] The [liveness experiment](0046.033-eight-outputs.rfc.md#results)
replayed 17,306 real transfers, matched all live sets and
generated identical C for both applications. Allocation
counts and peak live Rust allocation bytes were unchanged.
The fastest integrated K version borrowed the single normal
successor and used integer instructions. Liveness cost
4.6–5.1% more than the unmodified rebuild. Full analysis cost
1.9–3.2% more than the shipping Cargo build. Neither link
order established emission parity.

[inferred] Keep Rust in production. Price a larger unit
of work so K can hold intermediate results in registers
and reuse storage without a call for every instruction.

## Choosing where the two sets land

[observed] [The placement study](0046.035-result-stores.rfc.md#measurements)
kept both sets in vector registers until two paired stores.
Both requested orders produced the same live sets and C as
Rust on both applications. Across schedules and link orders
the three new versions took 1.064–1.079× the liveness time
of unchanged rebuilt Rust and 1.064–1.090× Rust with the same
successor borrowing policy. Analysis took 1.032–1.050× the
shipping version. Emission medians ranged from 0.988 to
1.010× and the intervals did not establish parity. Measured
Rust allocation costs matched.

[inferred] Keep the controls and the Rust implementation.
Moving two stores saves instructions in the helper. The
caller still materializes the full result for each transfer.
Test keeping the traversal in K before adding further
special cases to the single-instruction interface.

## Keeping the reverse traversal in K

[observed] On [both applications](0046.037-reverse-traversal.rfc.md#measurements)
the complete borrowed K traversal matched 249 Rust pass
boundaries, both sets, PC maps and emitted C. Carrying
the previous incoming row reduced liveness time by about
19% against the original rebuild. Flat storage reduced
peak incremental Rust allocation from 120,560 to 98,400
bytes for both languages. Checked carried Rust took less
time. K used 6–8% more time against that control and
12–13% more against tuned Rust. Analysis took 5–6% longer
than tuned Rust and emission parity remains unresolved.

[inferred] Keep the traversal as an experiment and retain
production Rust. The direct [XOR](0046.036-vector-exclusive-or.rfc.md)
block worked but lost to portable K. Prioritize register
reuse across rows and evidence for validated indices.

## Carry through joins

[observed] The [broader traversal](0046.039-register-carry.rfc.md#measurements)
matched all 249 original pass boundaries and both generated
C outputs. Four-chain K used 7–10% less solver time than
narrow K. It used 19–21% less liveness time than the original
rebuild, 4–5% more than checked Rust and 9–10% more than
compact Rust. Analysis was 4–5% slower than compact Rust.
The flat variants and compact Rust shared the 98,400-byte
liveness peak. Emission parity remains unresolved.

[inferred] Keep production Rust. Retain the simpler ordinary
K control. Selected vector inputs worked on uninterrupted
runs but the compiler reconstructed them at the graph join.
[The next trial](0046.040-maximum-control.research.md#execution-order)
must include the actual caller and the stopping reduction.

## Controlling a complete liveness loop

[observed] [LLP 0046.041](0046.041-closed-reverse-loops.rfc.md#measurements)
reproduced an independently assembled Arm64 loop on two Ibex3
graphs. Both schedules agreed with Rust at the tested pass
limits. Selected K took 14–16% less liveness time than the
original rebuild and 15–18% more than compact Rust. Analysis
took 6–9% more than compact Rust. Emission remains unresolved.
Liveness peaked at 98,400 tracked bytes. The selected path
has no allocation certificate or whole-machine proof.

[inferred] Keep Rust in production and the unsplit broad K
solver as the experimental control. The cost of validation,
discovering runs and moving state between runs warrants a
separate integrated comparison before choosing a threshold.

## Proved reverse selection

[observed] [LLP 0046.042](0046.042-reverse-selection.rfc.md#measurements)
compares guarded, proved selection against the same 17 instructions
with all checks forced. Retaining caller proofs saved 13–15% of
solver time on both graphs. Ordinary unsplit K remained faster.
With construction and conversion the selected liveness routine
used 17–18% less time than the original Rust rebuild and 12–15%
more than compact Rust. Analysis used 6–7% more than compact Rust.
Peak tracked liveness storage remained 98,400 bytes. Emission
parity is unresolved.

[inferred] Keep production Rust and the unsplit release control.
Test continuous register state across a join and compare the cost
of validation at the internal and exported boundaries separately.

## Carry across conditional rows

[observed] [LLP 0046.043](0046.043-indexed-reverse.rfc.md#measurements)
keeps the same inputs and includes conditional rows without
handlers in the selected run. It matches the tested states
and fixed point on all 113 functions. The selected solver
still took 17–20% more time than Rust calling the hand listing
and 13–15% more than unsplit K. With preparation and
conversion, liveness took 16–17% less time than the original
Rust rebuild but 13–14% more than compact Rust. Peak tracked
liveness storage was 98,400 bytes. Emission parity is open.

[inferred] Keep Rust. Compare retained checks against proved
ones independently from keeping or eliminating the inner
call. The [Alien study](0046.045-alien.research.md#first-experiment)
describes the experiment and its negative controls.

## Whole solver under one convention

[observed] [LLP 0046.044.000](0046.044.000-whole-solver.rfc.md#assessment)
compares a single 179-instruction graph with portable K and
Rust. All 475 real calls and 46 additional bit-oracle calls
agree. All 17 memory sites still need bounds evidence.
A separate fixed hand routine called from Rust took 20–23%
less time than unsplit K. Its integrated liveness took 2–4%
more time than compact Rust. The matched safe Rust schedule
was too close to settle parity. No native graph was selected.

[inferred] Retain Rust. Study validated storage across the
construction and traversal boundary before adding more
instruction forms for this workload.

## Calling the whole solver from K

[observed] The [live caller comparison](0046.044.004-machine-callers.rfc.md#measurements)
keeps the same Arm64 solver and calls it from ordinary K.
Both callers matched all 722 expectations. On Mini React
and Dashboard, avoiding a redundant scan saved 3.3–3.6%
of integrated liveness time. The faster variant took
21.5–22.6% less time than the original Rust rebuild, 2.8–3.3%
more than optimized scheduled Rust and 9.2–11.6% more than
specialized Rust using construction facts. Reset and solve
alone took 8.8–10.4% longer than scheduled Rust. Both the
new variant and scheduled Rust peaked at 98,400 additional
live bytes tracked by the Rust allocator.

[inferred] Keep Rust. Compare direct register arguments and
reuse of checked graph properties independently. The test
link does not establish verified selection, whole-application
parity or total memory cost.

## Register placement across the K call

[observed] In the [paired trial](0046.044.005-direct-register-calls.rfc.md#measurements),
the direct caller with local checks took 6.8–7.8% longer
than scheduled Rust for reset and solve and 1.8–2.1% longer
for integrated liveness. The integrated cost was 6.5–7.8%
higher than Rust with construction facts, 2.9–3.3% lower
than ordinary K and 22.6–23.9% lower than the Rust rebuild.
Both K and scheduled Rust again peaked at 98,400 additional
live bytes in the Rust allocator. The direct and framed calls
matched the same 722 cases. These are liveness measurements
on Mini React and Dashboard, with two link orders per app.

[inferred] Keep Rust. Measure reuse of checked construction
facts in the linked implementation. Avoid attributing the
change in gap across compiler builds to a single optimization.

## Frozen independent authors

[observed] The [fourth author trial](0048.002-frozen-machine-author.research.md#fourth-trial)
covers 113 functions and 475 pass prefixes on Mini and Dashboard.
On both primary runs, using the same checked writer, the 141-word
K entry beat the 143-word K entry. Across those orders it saved 1.6–2.8%
at the full liveness boundary. It still cost 3.0–4.2% more than
independently tuned safe Rust with the same cap and 12.2–14.7%
more than specialized Rust with its own builder. The original
Rust rebuild is a weaker baseline. The [artifact record](../examples/ibex3/bytecode/adjacent.md)
includes both arms, resource bounds, raw memory and paired data.
In a later short-batch control the full gain over earlier K did not
clear the placement threshold. Treat the integrated saving as provisional.

[inferred] Keep the new dense solver for experiments. Retain Rust
in production. The skip adaptation is a separate test of how
much control the author already has. No code is selected by these
measurements. Next separate the cost of the first pass, unchanged
stores and the writer-to-consumer representation.

## Extracting a checked consumer

[observed] The [abstraction study](0049.011-nearly-free-extraction.research.md#results)
recovered the direct 26 instruction words after moving the
population count through a public local helper and an import.
A new [borrowed consumer](0049.011.003-borrowed-batch.rfc.md#assessment)
sums live sets without repacking them. The real emitter
uses separate emptiness queries. Both applications emitted
identical C with the trial path. Fresh analysis plus consumption
and real emission did not establish parity against the strong
Rust controls. Keep Rust in production.

## Delayed vector reductions

[observed] The [two-row K schedule](0049.012-vector-state.research.md#results)
preserved both live vectors on the linked back edge. In
the repeat, consumption of original vectors took 1.018
[1.010, 1.028] and 1.012 [1.003, 1.020] times inline split
Rust on Mini React and dashboard. Fresh analysis ratios
were 1.008 [0.994, 1.038] and 1.007 [0.993, 1.019].
No extra consumption buffers were needed. The
[odd-row trials](0049.012.001-carry-evidence.rfc.md#odd-rows)
failed to improve the complete workload.

[inferred] Retain the K experiment. Keep the existing Rust
implementation and production emitter.

## Changing the decoder's destination

[observed] The [two-layout trial](0050.001.008-one-contract-through-linking.rfc.md#field-results)
kept the K observer and its proof unchanged across dense PCs and
PCs paired with a tag. Entry medians were 1.0–1.8% faster than an
inlined Rust scan. With a checksum over the completed records they
ranged from 0.9% faster to 0.8% slower. Full dense scratch used
15,232 bytes on Mini React and 12,532 bytes on dashboard. Tags doubled
those costs. The host preallocated storage and supplied the counts.

[inferred] Keep the layout experiment and production Rust. Application
consumption, allocation and validation costs remain unresolved.

[observed] The [three-layout repeat](0050.001.008-one-contract-through-linking.rfc.md#record-constant-results)
added safe two-step Rust controls. Dense entry in the fresh run was
0.8–2.0% faster than the inlined one-step control and 0.2–1.0%
slower than the two-step control. With consumption it took 1.0–2.1%
longer than the best of four Rust comparisons per case. Adding both
a tag and an origin tripled the full scratch to 45,696 and 37,596
bytes. On Mini React the three-word entry was 2.0% [0.6, 3.8] and
1.2% [0.4, 2.7] slower than inlined two-step Rust on the two links.
The dashboard comparison changed sign. These samples were under
load and the duplicated K timing itself varied by several percent.

[inferred] Retain the ability to change storage without rewriting
the machine schedules or consumer proof. Keep production Rust.

[observed] The [five-layout repeat](0050.001.008-one-contract-through-linking.rfc.md#field-choice-results)
moved the PC to byte 4 or 8 in a 12-byte record. It retained the
same four K schedules, the same consumer and the same 45,696 and
37,596 bytes of full scratch. All ten processes passed 5,173 visits
per layout and initialization. The two new layouts took 0.7–1.4%
longer with consumption against the strongest median of four
optimized Rust controls per case. Versus inlined two-step Rust the
range was +0.3% to +1.4%. The dashboard failure path favored K over
a separately compiled two-step Rust loop on both links. Its advantage
did not reliably transfer to inlined Rust.

[inferred] Keep the checked private experiment. The checksum
consumer and supplied capacity still leave application cost open.
Keep production Rust.

[observed] The [crossed store and call trial](0050.001.008-one-contract-through-linking.rfc.md#store-schedule-results-and-decision)
used the compiler at 21bc2e3fa and extended the proof library. It
crossed two store schedules with two call paths on all five layouts.
Ten processes passed 5,173 case visits per layout and initialization
including prefix consumption checks. Neither change cleared the
two-link reporting rule against the original K. With both changes,
K took 0.4–1.1% longer with consumption than the strongest of four
optimized Rust controls per case. At half capacity it took 2.0–3.7%
longer than inlined one-step Rust and 3.3–5.1% less time than
separately compiled two-step Rust. Scratch was unchanged.

[inferred] Keep the authoring and proof options. Leave the default
alone. Test an independent algorithm with the compiler and shared
proofs frozen. Retain production Rust.
