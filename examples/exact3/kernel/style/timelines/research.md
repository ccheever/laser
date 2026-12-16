# Timeline snapshots and placement

**Type:** Research
**Status:** Draft
**Systems:** Exact3, Language, Compiler, Interop
**Author:** Codex
**Date:** 2026-12-15

## Scope

[observed] This group covers timeline.rs and its range and scroll
modules at the pin in [evidence.json](evidence.json). Only a disposable
adapter replaces the Rust bodies. The production source order comes
from [SOURCES.txt](SOURCES.txt). See LLP 0042, “What K can own today”,
LLP 0041.004, “Conversions”, and LLP 0037, “Can the writer describe
its result?”. No changes to Laser or the shipping crate are proposed.

## Ownership and authoring

[observed] Parsing a declaration uses five words, borrowed UTF-8 and
one exclusive byte slice. K computes an exact size for retry, including
added spaces and default units. No tokens or names are kept on failure.
The scratch prefix may be dirty. A caller can discard both buffers
without walking or dropping any children. The successful bytes plus
the packed words form a snapshot. For a drag the retained name is
only the prefix. For a stored animation the canonical spelling can
eliminate one signed zero. records.lsrk projects values and optional
references into the lead's shared types without allocating another
record store. The record and slice lifetimes coincide.

[observed] The oracle still presents its original String, enum and
closure types to callers. The host publishes a KsGrammar record with
OnceLock. Repeated publication is idempotent. K decides
which modes require the link, including pre-link reads of stored
anonymous values. The process has no function pointer table in the
overlay. This tests observable linking behavior. Dead stripping of
unused grammar in a web artifact has not been measured.

[observed] Rust invokes a user closure for each K request. Even identical
names can yield different intervals. K chooses the fallback independently
for each end, resolves the offsets, then clamps the end. K derives a four-bit
signed-zero convention from four host probe results. The probe never
receives workload data. The static RangeName borrow uses an offset and length
from K at runtime into the same literal in both languages. The adapter
keeps RangeEdge constants and mirrors the clock strings. No handwritten
Rust lookup, parser or geometry implementation is used.

[observed] The port uses the lead's vendor/num decimal and shortest
binary32 conversion and base 007 text routines. The axis spelling is
a four-word local projection of the generated TimelineAxis grammar.
The motion reexport is type-only. Shape tokens, Unicode trim and
ASCII whitespace come from shapes, words and ratio. The control
examples directory.lsrk and layout_graph.lsrk use explicit ownership
for retained graphs. These declarations require no such graph.

[inferred] Keep the span representation for static text and the
explicit two-request boundary for a runtime resolver. The awkward
parts are referencing the same literal in two languages and preserving
the difference between absent slots, enum ordinals and packed names.
Checked projections make those conventions local. No distinct language
change emerged to propose in a sub-RFC. The lane brief disallows
reviewers and remote commands. The Astra 6.3, Fable and Neon seats
remain open. These observations are the author's assessment.

## Limits and failures

[observed] The first scratch Cargo run failed with “cannot update the
lock file ... because --locked was passed”. Staging the dev dependencies
from the lead's schema helper resolved the mismatch without changing
the pinned packages. The [combined check](oracle/combined-failure.json)
stopped in shared.waiting on a stale StyleValue dependency. See
[the lead handoff](NOTES.md). The independent group build uses the
same joined K library with only timeline Rust adapters. A passing group
run grants no claim about the other 77 style files.

[observed] Single calls are limited to the portable slice descriptor's
u32 length. The generated binding refuses an oversized slice. No test
allocated a multi-gigabyte declaration. No x86-64 measurement was
made here.

## Earlier implementation findings


[observed] The first grouped compilation stopped at the reserved
parameter name `out` with `[LSR0002] expected parameter name`.
The output slice is now named dst. The first generated comparison
then exposed a difference in the representation of equal view sides.

```text
assertion left == right failed: case 9130 mode 1 s="view( 0 -0)"
  left: Some(([4, 0, 0, 0, 2147483648], "view(0px)"))
 right: Some(([4, 0, 0, 0, 0], "view(0px)"))
```

[observed] AnimationTimeline stores canonical CSS. Equal sides
collapse to the first one, including its sign. The anonymous getter
on that CSS consequently sees the first side twice. An explicitly
constructed AnimationTimeline with the raw string still exposes both
signs. The regression exercises both paths. The generator with seed
0x871965 then accepted 122,518 drag, 365,027 animation, 413,027 scope,
311,539 name, 149,301 range, 232,791 inset and 224,066 raw anonymous
inputs out of one million per mode, with matching refusals.

[observed] The initial 1,616 vectors matched on the integrated
example, native K and Wasm. The final corpus adds boundary strings,
malformed calls and short clock identifiers.

[observed] Three kmutate sweeps refused 116 of 120 changes initially.
Inputs with a closing parenthesis and no open parenthesis killed
both scroll changes on replay. Each failed three tests in a 91-test
control. The range suffix length and the private identifier guard
survived the repeat. The historical sample appears in oracle/sweeps.tsv. No sweep timed out.

[observed] The first full check stopped at the seeded change
to the length check on a dashed name.

```text
fault_ident.lsrk --json returned 0
{"ok":true,"passed":91,"failed":0,"arms":["native-o3","native-asan-ubsan","pilot"],"elapsed_ms":3311.594}
```

[observed] At exactly two bytes the private identifier helper
already rejected the empty suffix. The earlier change at line 7
was equivalent only because the prefix check also required the
suffix. The prefix now checks the two dashes and the helper alone
enforces nonempty. Dropping that requirement failed two native
tests. The previous sweep entries refer to the pre-change program.

[observed] A separate probe of RangeName::Contain.offsets with
[-0, 0, 0, 0, 0] and [-0, -0, 0, -0, -0] yielded [-0, 0] for
both on arm64. Selecting the first operand on a tie lost one
sign. The adapter supplies the host tie rule for zeros as four
bits. The grammar example also runs all 32 zero-sign combinations
through Contain, Entry and Exit. The first replay call passed
signs before the other arguments, producing LSR0109. Restoring
declaration order fixed the call.

[observed] The clean source-only build without the Rust tree
variables produced an identical joined source, 432,296-byte
native archive and 422,160-byte Wasm module. The shape provider
now always takes platform.lsrk for numeric extrema, removing
target-based source selection. This leaves the K bytes on this
machine unchanged. No x86-64 run was available.

[observed] Repeating the two sweeps affected by the guard and
zero-sign changes refused all 40 timeline faults and 39 of 40
range faults. The extra lookup at end of input returns no offset.
It is recorded in mutation-survivors.tsv. The second pair of
runs is appended in oracle/sweeps.tsv in run order.

[observed] The separate rerun of the grammar comparison with
three additional getter probes matched Rust over ten million
calls. Out of a million each, 51,638 raw values supplied a clock,
121,717 a dashed name and 156,829 contained the queried scope
name. The standalone evidence covers the first seven entries.
The root check includes all ten.

[observed] The standalone group check passed 491 joined tests on
native O3, ASan with UBSan, Pilot and Node Wasm, with 12,703 vectors
including 2,152 timeline vectors. It refused all 25 seeded changes
and all 85 binding skips. Both original and integrated suites passed
153 style tests and 30 SVG dependent tests. Native and Wasm each
reported 2,451 approved and 1,101 residual sites.

## Current differential and mutation evidence

[observed] The stock and overlay examples gave the same 2,163 vectors.
The additions include pre-link anonymous reads, the clock constant,
nine placements with the original test intervals, and writer output for
nonfinite offsets. The generated comparison covered ten million calls.
The old combined counts above belong to a different source join. Current
[evidence](evidence.json) records 96 focused tests and 30 explicit
faults. The first style run passed 153 tests and reached 11 timeline bindings.
The 30 SVG tests passed without touching a timeline binding.

[observed] The first 160 sampled changes produced twelve survivors.
Removing the private offset refusal still failed in the public writer
because an invalid packed tag cannot be serialized. The new private
test requires refusal before calling the writer. Ten changes in the
shared projections exposed holes in the short-record, absent-offset
and tag-boundary tests. The [follow-up](boundaries.json) checks every
possible operator column where the mutation tool reports a repeated
operator only by line. A greater-than comparison changed to greater
than or equal in ks_time_max is equivalent because the preceding
branch already returned on equality. The first sample thus accounts
for 159 rejected faults and one equivalent fault.

[observed] Additional consumer staging initially failed with
`couldn't find file contract/lower/src/origin/../../../tests/account_work.rs`
and then `couldn't read .../../../apps/notebook/app.contract`.
The projection now includes both files from the reference.

## Timing rule and first sample

[observed] The [first nine triples](oracle/initial-baseline.json)
used 20,000 iterations per sample. The placement medians were 1.65 ns
per stock call and 25.11 ns through the adapter. The fastest entire
Rust samples took under 0.1 ms. Rust against itself varied from
−98.6% to +2,337% on placement. The paired median parsing change
was +19.9%, with a −45.8% control.

[inferred] These batches are too short for this machine. Repeat the
same nine triples, inputs, checks and publication lifetimes with
80,000 iterations for parsing and 2,000,000 for placement. Use
the median of per-pair percentage changes with the observed range
and a separate Rust control. A noisy tie is inconclusive. Keep Rust.

## Longer batches

[observed] The [nine longer triples](oracle/pre-audit-baseline.json) use the same joined
library source digest as the differential. The stock API is the shipping
Rust implementation. The overlay uses those same public calls with
generated bindings and no tracing. The comparison includes parsing,
allocation, canonical CSS and drop on 14 declarations, or placement
of four pre-parsed values with named, repeated, absent and reversed
intervals. The table gives the median of each arm in ns per call.
The percentage is the median of paired changes, so it need not equal
the ratio of the two arm medians. Ranges are sample extrema, not
confidence intervals.

| Workload | Calls per arm | Stock | Overlay | Paired change | Observed range | Rust control change |
|---|---:|---:|---:|---:|---:|---:|
| Parse and format | 1,120,000 | 144.48 | 225.49 | +43.3% | +1.5% to +138.4% | +23.8% |
| Place | 8,000,000 | 3.48 | 19.29 | +726.9% | +279.2% to +883.3% | +0.6% |

[observed] Median process peak RSS in bytes was 2,998,272 stock and
2,654,208 overlay for parse, 2,555,904 stock and 2,588,672 overlay for
place. This does not isolate heap allocation. The Rust control changes
ranged from −8.9% to +99.4% on parse and −50.0% to +76.5% on place.

[inferred] Retain Rust. Neither workload establishes parity. Placement
makes two requests and a final call for every pair and transports all
six basis words. The Rust closure in this test can inline. The benchmark
does not identify the separate costs of calls, packing, validation and
arithmetic. A separate integrated profiling pass should measure a K
caller that already has a typed snapshot. For text, measure avoiding
canonicalization during numeric parse when the caller only wants the
two offsets. Preserve link gating, signed-zero handling and callback
order in either experiment.

## Entry audit

[observed] [Binding skips](evidence.json) refused all 15 calls, including
the request for each named interval. [Separate probes](entries.json)
matched each of the 26 public methods against Rust and detected a
substituted default result at the relevant binding. The example and
the individual probes use instrumented builds. The timed binaries do
not contain fault switches.

## Production build and repository gate

[observed] A separate build with a fresh target directory and a
nonexistent reference tree produced the same joined source as
[evidence.json](evidence.json). The archive measured 1,372,992 bytes
and the Wasm module 1,491,410 bytes. Each target had 8,416 approved
and 3,867 residual checks. These sizes and counts include the rest
of the joined style library.

[observed] The generated binding for a single Slice[u8] uses
`u32::try_from(s.len())` on the native target. The adapter retries
with the exact requested length if it fits. The transport cannot accept an input
or expanded CSS result larger than u32::MAX bytes. The initial test adapter unwrapped
the binding error. See the updated checks below. A multipart grammar and text owner
would need to handle splits within identifiers, numbers and UTF-8.
This remains outside the single-slice coverage claim.

[observed] The repository command npm run check reported ETIMEDOUT
for budgets, caps tests, issues and LLP references and metadata, then
“5 check(s) failed in 60.09s.” Each component returned zero when run
separately. The results included seven budget categories, 22 cap tests
and 2,475 references in 74,425 files with zero errors or unchecked
references.

## Dependent regression

[observed] The [contract-lower run](dependent.json) passed 205 tests
on both stock and overlay, plus the three ignored operand limits
run separately on each. Its runtime trace reached ks_timeline_link,
ks_timeline_is_linked and ks_timeline_parse. The test
transition_and_range_accept_disabled_and_step_timing lowers a
declaration with animation-range set to 50% 50%.

[observed] The first negative run replaced the parser with a zero
return and untouched buffers. Cargo returned 0 and printed
`test transition_and_range_accept_disabled_and_step_timing ... ok`.
A zero length means success. This consumer checks acceptance and
does not compare edges. A second instrumented binding for this
consumer returns the refusal sentinel −1 when the parser is skipped.
The unchanged regression failed with lower-attr-value for that
substitution and separately for a missing grammar link. The original
default-result probes still run in the method and vector checks.
Use those comparisons to detect a wrong range on success.

## Pre-audit checks on December 16

[observed] Update 7 was current in the lane. The command
`laser --version` reported the full commit matching K_PIN.
The older revision in the opening paragraph of the steering note
was superseded by its instruction to use the current environment.
The silent findings report lists two false alarms for kernel/style,
no confirmed errors and no unchecked invariants. In the four production
modules, the arithmetic literals in range.lsrk are binary64. Binary32
inputs come from decoded bits.

[observed] [The standalone build](build.json) ran with RUST_TREE,
EXACT3_BASE and LANE_ROOT unset. Its joined source digest matches
the full differential and the [new timing run](oracle/pre-shared-baseline.json).
The tool now obtains the commit from the running compiler. The
lead's combined diagnostic still calls git rev-parse. A scratch
copy with Git metadata available reproduced the same
[StyleValue failure](oracle/combined-failure.json).

[observed] The ten generated comparisons now run alongside all Unicode
scalars around the word auto, checked against the pinned Rust parser.
The geometry comparison includes 600 named offset pairs and 400
placements. It covers nonfinite values and changes of sign at zero.
Each NaN result must be a NaN. Other results match on every bit.
The fixed replay and [private checks](boundaries.json) still use
unchanged K implementations. The latter now check grammar refusal
before capacity retry and the exact size response for 2^32 bytes.
Three optimized Rust tests exercise the real conversion helper with
synthetic size responses, without allocating a 4 GiB buffer.

[inferred] The coverage ledger should describe the full Rust input
domain. The earlier complete labels assumed that the portable slice
contract was the entire domain. A valid declaration padded with
whitespace can exceed that length on a 64-bit Rust host. The bridge
refuses such a parse and a too-large retry before allocating. An
oversized manually constructed Rust value still has no way to request
a chunked CSS write or membership test. All three files keep rung 3
for the exercised calls and remain partial for multipart text.

[observed] Rust publishes the grammar word with atomics. K determines
the word, checks its validity and controls grammar admission. The
optional name and clock getters now call K even on an absent value.
The closure in AnimationRange::place may capture state. The function
parameter form in Update 6 requires a known same-module function and
cannot capture. The K request sequence retains call order and the
choice of intervals. The host performs only the foreign callback.
The bindings contain no serde decoding or serialization.

### Repeat measurements

[observed] The [new nine triples](oracle/pre-shared-baseline.json) include the checked
size conversion in the overlay. The Rust implementation is unchanged.
The percentage columns give medians of paired changes and their
observed ranges.

| Workload | Calls per sample | Rust ns/call | Overlay ns/call | Paired change | Observed range | Rust control |
|---|---:|---:|---:|---:|---:|---:|
| Parse, CSS and drop | 1,120,000 | 82.56 | 113.06 | +43.4% | +0.7% to +124.0% | +1.8% |
| Place | 8,000,000 | 1.88 | 12.06 | +536.9% | +217.8% to +1,078.5% | −7.9% |

[observed] Median process peak RSS was 2,949,120 bytes stock and
2,637,824 bytes overlay for parsing. Placement measured 2,555,904
and 2,572,288 bytes respectively. Rust control changes ranged from
−21.0% to +34.5% for parsing and −60.2% to +331.9% for placement.

[inferred] Retain Rust. All measured pairs favored it, with substantial
variation on this shared machine. These samples cannot establish the
cost of each boundary operation or an improvement over the last run.

### Archive reproduction

[observed] The first export of 1faa8caa90 ran the full group driver
with existing Cargo targets. All 916 tracked files under kernel/style
still matched their Git blobs after the run. The second export of
525f60ae97 included the added boundary and adapter tests. It started
with empty Cargo and Laser caches. Both used `git archive HEAD` and
ran without Git metadata or the lane variables LANE_ROOT and
EXACT3_BASE. Both ran on macOS arm64. Linux x86-64 remains untested.

[observed] The 153 original style tests reached 11 bindings in the
first export and 10 in the fresh target. The only difference in the
two evidence.json files was ks_timeline_finite. Four additional
runs of the integrated suite with one, two, default and default
test threads passed 153 each and reached 10, 10, 10 and 11 bindings
respectively. The source of the variation was not isolated. The
archive at 33f3e83d7a records ten. Separate probes for
AnimationRange::is_finite and ViewTimelineInset::is_finite both
required that binding and detected the changed answer when it
was skipped. The original suite alone cannot establish their coverage.

[observed] The December 16 repository gate passed budgets but reported
ETIMEDOUT for caps tests, issues and references, then “4 check(s)
failed in 60.06s.” The four commands passed in sequence, including
22 cap tests and 2,475 references in 74,429 files with zero errors
or unchecked references.

[observed] The second full check exited zero. All 919 tracked style
files matched their Git blobs afterward, with no additions. The
archived run passed 96 replay tests and four private tests on each
of native O3, ASan/UBSan, Pilot and Node Wasm. The 153 style,
30 SVG and 208 lowering tests passed on each side. Both deliberate
lowering failures identified the animation-range attribute. The
recorded sweep matched the compiler pin and every input digest.
The evidence, entry, boundary and dependent reports match the files
written under the fresh target.

## Shared grammar and range callbacks

[observed] At c4f593dd91 the pre-change run reproduced 2,163 Rust
answers and stopped with [AssertionError on storage](oracle/merge-failure.json).
The group's scratch projection requires exactly the twelve assigned
paths from the aggregate. This allowed the original join to expose
duplicate declarations for the link operations. Removing the local
copies made the shared grammar the authority. The six parsers enter
ks_timeline_grammar with a KsGrammar published by K. Stored anonymous
values still bypass the link requirement. A skipped animation record
initially left the example output unchanged because both absent text
and stored auto serialize as auto. The example now checks that the
typed result has absent text.

[observed] The host no longer decodes offsets out of the parser's
packed words, tests the inset sentinel, builds an interval basis or
computes sign and availability masks. It lends raw probe results and
optional pairs. The K helper for reply assembly requires the whole
pair and six basis words. Its caller rejects malformed pair lengths
before entering it. Both measured and user-defined resolution preserve
two calls for a repeated name. A missing answer consumes a call.
For known measurements the shared resolver performs both offsets and
placement in K. Arbitrary captured Rust closures need host invocation.

[observed] The strict arithmetic bit probe on arm64 found a pair of
NaNs with bits 0x7ff8000000000000 and 0xfff8000000000012. Both inputs
were NaNs. The generator counts all differing arithmetic NaN results
under R4 and requires bit identity for every other result. Length
payloads cross as uninterpreted binary32 bits, including NaN payloads.
The tests exercise every combination of the two result-presence bits.

[observed] The new timeline sample refused 40 of 40 faults. For
range, the fast stage refused 37. The private parser test refused
the dropped invalid-offset guard. Equality overwrites the lower
bound selection and the private helper's only caller satisfies both
preconditions. Those two changes are [equivalent](mutation-survivors.tsv).
The two unchanged modules retain their earlier compiler and input
digests in [the sweep receipt](oracle/sweep.json).

[inferred] The remaining size limit needs a shared grammar contract.
The [minimal reproduction](repro/text_window.lsrk) returns a wide
length but still generates a u32 length check at the boundary.
A segmented cursor must preserve token and UTF-8 state as well as
absolute spans and partial writes. This changes several shared APIs.
The proposed handoff is in [NOTES.md](NOTES.md). No new syntax is
needed for the five-word snapshot or for measured view callbacks.

### Paired measurements after the shared imports

[observed] The [nine paired triples](baseline.json) use the same
joined source digest as the [build without Rust sources](build.json).
The benchmark compares uninstrumented public APIs. Shipping optimized
Rust is also the equivalent implementation for this comparison.
The Rust control repeats shipping code. All answers and checksums
matched. Timings include the public conversions and host crossings.

| Workload | Calls per sample | Rust ns/call | Overlay ns/call | Paired change | Observed range | Rust control |
|---|---:|---:|---:|---:|---:|---:|
| Parse, CSS and drop | 1,120,000 | 158.25 | 328.23 | +95.0% | +14.8% to +214.4% | +18.1% |
| Place | 8,000,000 | 2.04 | 15.72 | +712.3% | +72.7% to +933.4% | −9.7% |

[observed] Median peak process RSS in bytes was 2,965,504 for Rust
and 2,621,440 for the overlay during parsing. Placement measured
2,555,904 and 2,572,288 respectively. The Rust control varied from
−53.0% to +234.1% for parse and −71.5% to +123.0% for place.

[inferred] Keep shipping Rust. The variation prevents attributing a
change since the last run to these imports. Every paired measurement
favored Rust. A separate integrated profile should distinguish the
costs of converting text, projecting the records and invoking captured
closures. Measure the closed view path with existing caller-owned
measurements before considering adoption. The present placement
benchmark uses the arbitrary callback interface.

### Verification on the merged branch

[observed] The [group run](evidence.json) used compiler 3214567e
on macOS arm64. The 32 base snapshot files matched version 007.
The native64 and wasm32 builds each report 9,325 approved and
4,186 residual sites. The 97 focused tests, 32 animation imports,
42 range imports and four private checks ran on native O3, native
ASan/UBSan, Pilot and Node Wasm. The adapters also passed three size
tests. The generator matched ten million text calls, all 1,112,064
Unicode scalars and 4,320 geometry cases. It counted 997 arithmetic
NaN bit differences and zero differences outside that class.

[observed] Both style suites passed 153 tests. The integrated suite
reached 18 distinct timeline bindings on this run. The SVG suite
passed 30 on each side and reached none. All 32 directed changes,
24 individual binding skips and [26 public method skips](entries.json)
were detected. The evidence distinguishes these independent tests
from the four sampled mutation sweeps.

[observed] The repository gate ran for 60.01 seconds and timed out
in the reference check. Running each command separately passed all
four checks, including 22 cap tests and 2,549 references in 83,027
files with zero errors and zero unchecked references.

[observed] The [lowering dependent](dependent.json) passed 205
ordinary tests and three separately enabled operand tests on each
build. It reached publication, the grammar, range projection, edge
projection and offset payloads. Skipping publication or injecting
a parser refusal failed the original animation-range regression.
