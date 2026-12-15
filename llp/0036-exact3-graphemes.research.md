# LLP 0036 — Grapheme boundaries in Exact3

**Type:** Research
**Status:** Draft
**Systems:** Language, Compiler, Interop, Exact3
**Author:** Codex
**Date:** 2026-12-13
**Related:** LLP 0034.002, LLP 0034.010, LLP 0035.002

## One call per string

[observed] Exact3 c412b1a326ed878e4042d514b50f6d5022315b6f exposes
`grapheme::boundaries(&str)` in `text/engine/src/grapheme.rs`. It returns
the UTF-8 byte positions including the final endpoint. The CSS line breaker
`linebreak::tailored` uses this result. The asynchronous paragraph path
instead calls `boundary_steps` with scheduling and checkpoint state.

[inferred] Try one borrowed input, a static table generated from Exact3
properties and one caller-owned output buffer. Keep scheduled calls, the
incremental editor state and inputs outside the ABI domain in Rust. The
experiment tests agreement with Exact3. It cannot settle Unicode conformance
independently of that reference.

## Comparison fixed before timing

[confirmed] Charlie Cheever, 2026-12-12, requested the correctness and
performance loop in AGENTS.md. Keep Rust for unresolved or slower cases.

[inferred] Primary workloads are short labels, a long ASCII paragraph with
CRLF, mixed scripts and emoji, and a paragraph rich in combining sequences.
Compare full synchronous boundary vectors and their use by `tailored` with
default configuration and no dictionary. Run optimized shipping Rust,
optimized Rust with the same fused table and output policy as K, and K
including its generated call, checks and materialization. Keep the original
dependency graph in an isolated copy. Check exact offsets and full CSS
results before timing. Measure allocation requests and peak live payloads
separately, plus table and executable sizes. Use a shuffled paired design
with a duplicate shipping invocation, one warmup and 51 measured rounds.
For each final candidate require the simultaneous 95% upper bounds of
median paired ratios to both Rust controls to be at most one on all eight
workloads, with no unresolved drift or memory concern. Use sign intervals
with Bonferroni correction over 16 comparisons assuming independent rounds.
Keep exploratory runs separate. No change to shipping Exact3.

## First experiment

[observed] The first version in the Laser-Text.d2IiQh evidence bundle
(`measure/summary.txt`, `checks/*.txt`, `src/diff.rs` and `checks/diff.log`)
passed 81 Exact3 tests with 7 ignored. It matched the streaming Rust state
on every scalar in sequential chunks, every length-four sequence of the 19
distinct property tuples, 20,000 generated strings and CRLF placements.
The property generator checked all 1,112,064 scalar values. Negative cases
include all byte pairs, malformed longer UTF-8, short output and a bad page.
The table is trusted data, not authenticated by the scan. The host owns
the only mutable loan and discards scratch after failure. Lean approved
21 of 32 sites. The `no_alloc` claim covers the K body, not host storage
or semantic equivalence to a Unicode specification.

[observed] On this Apple Silicon host K cut time against shipping Rust
by 31–34% for non-ASCII offsets and 10–16% for their CSS paths. It took
18.5 times as long on ASCII offsets and added 24% on ASCII CSS. Against
Rust using the same table and output allocation it lost on all eight
comparisons. That Rust uses `char_indices` on an existing `&str`. K
validates UTF-8 itself. This comparison includes different decoding work.
The K executable added 33,344 bytes. The mixed offsets workload reduced
allocation requests from twelve to one but raised peak live payload from
32,768 to 80,648 bytes. The table adds another 33,024 static bytes.

[observed] The K state record and same-name arguments make the transition
rules readable. Encoding Unicode classes as numbers, writing a decoder
and supplying room for the maximum byte count are more work than using
Rust enums, an iterator and `Vec`. The script ABI takes one borrowed view.
The demo supplies the trusted table followed by UTF-8 and returns only a
count. Building such a frame may copy data. The bridge rejects the native
output signature in the same module. See [LLP 0036.000](0036.000-kernel-visibility.rfc.md).

[inferred] Keep the reference. First test an ASCII fast path and a smaller
output bound in both K and optimized Rust. Inspect why the native K loop
calls two private helpers per scalar despite crossing the Rust ABI once.
Test inlining separately before proposing a compiler default. Avoid
unchecked UTF-8, layout-specific alias promises and scripted mutation.
Keep the simple state source if a compressed form offers no clear win.

## First review

[observed] [Astra](reviews/0036-graphemes.astra.md),
[Fable](reviews/0036-graphemes.fable.md) and
[Neon](reviews/0036-graphemes.neon.md) all requested a validating Rust
control and identified the script table as an obstacle. Fable advised
deferring the script path until the kernel owns the table. Both concerns
are addressed in the proposed second experiment. The existing executable
size measurement already includes the embedded Rust table.

[inferred] Try [private byte tables](0036.001-private-byte-tables.rfc.md)
alongside the revised visibility proposal. Keep the same gate and original
four workloads, include an additional diagnostic with Rust validating
bytes, and compare ASCII handling and scalar-sized storage. A separate
inline diagnostic changes only Clang hints on the original generated C.
Preserve the pinned reference's linker behavior and document the difference
between reference agreement and correctness on arbitrary Indic input.

## Second review and decisions

[observed] [Astra](reviews/0036-table.astra.md),
[Fable](reviews/0036-table.fable.md) and
[Neon](reviews/0036-table.neon.md) supported trying both changes with
the revised comparison. Fable withdrew the request to wait on scripting
once the table became private. None recommended adoption. The author
kept the native library ABI and selected public K functions for mixed
kernels. This can break an existing script that imports an ABI-only
function. The RFC and README give the migration. The public signature
constraint still applies to unused public functions.

[observed] The second version uses
[generated class constants](../examples/grapheme/prepare.rs), a
[private byte table and ASCII scan](../examples/grapheme/kernel.lsrk.in),
a [TypeScript caller](../examples/grapheme/main.ts) and a
[K caller](../examples/grapheme/app.lsrk). The script sees ordinary
UTF-8 and gets a count, including the terminal offset. Native code gets
the offset vector. Both loops call the same decoder and transition code.
The script loop avoids materializing a vector. Both Rust and K adapters
pay for `text.chars().count() + 1` initialized output slots. Truncating
the resulting vector keeps its capacity. No borrowed reference persists.
A zero result requires discarding the scratch prefix. The Rust adapter
expects valid UTF-8 and sufficient capacity and asserts success. The
endpoints must fit a u32 count. Native callers at or above 4,294,967,295
input bytes stay on the Rust fallback. Such large inputs were not run.

[observed] The final differential driver (`final/diff.rs` and
`checks/final.log`) covered the earlier valid cases, all 24 reachable
Rust histories times 19 representative tuples, 16,384 ASCII pairs at
group edges and 301 suffix lengths. Rust and K returned `[0, 6]` for
U+094D followed by U+0915. The reference sets linker state even with
no preceding consonant. Preserve this in the comparison and investigate
the intended rule in Exact3 separately. The default tests include ten
grapheme conformance rows. The complete Unicode test files were not run.
Lean approved 35 of 56 sites in the final native module. The compiler
emitted 21 runtime checks. There is no full semantic proof.

## Results with smaller storage

[observed] The local evidence directory `~/Downloads/Laser-Text.d2IiQh`
contains `plan.md`, `result/paired.csv`, `result/summary.txt`,
`checks/{ship,rust2,rustvalid,k2}.txt`, `final/` sources, `rebuild.sh`
and `verify.py`. The matching zip includes both review packets. Apple
M5 Ultra, arm64, rustc 1.100.1, Exact3 release profile, Clang 22 and
the default K release archive. Signed percentages are paired K time
relative to the indicated Rust time. Negative means faster. Brackets
are the simultaneous intervals above, using ranks 15 and 37 of 51.

| Work | Shipping Rust | Fused Rust with `&str` |
| --- | ---: | ---: |
| Label offsets | −28.3 [−30.0, −26.5] | +29.6 [+27.6, +34.4] |
| Label CSS | −11.8 [−13.5, −10.5] | +6.8 [+4.3, +9.0] |
| ASCII offsets | +91.6 [+87.5, +94.3] | +33.2 [+30.0, +36.3] |
| ASCII CSS | +1.4 [−0.5, +4.1] | +2.3 [−0.4, +3.7] |
| Mixed offsets | −31.1 [−32.5, −30.5] | +53.3 [+49.3, +55.2] |
| Mixed CSS | −10.3 [−12.4, −7.8] | +8.5 [+5.9, +10.2] |
| Combining offsets | −36.3 [−37.2, −34.4] | +52.0 [+48.8, +55.3] |
| Combining CSS | −15.0 [−16.3, −13.4] | +11.9 [+10.0, +13.4] |

[observed] The duplicated shipping process had median differences below
one percent in magnitude. Each interval included zero. The paired rows
retain first and last 25 medians. The four workloads are synthetic and
repetitive. Shared host load and correlation across rounds can reduce
coverage. The existing synchronous code pays for a checkpoint-capable
implementation. It also starts non-ASCII input with no scalar hint.
The allocation gain is achievable in Rust. The optimized Rust control
uses a specialized ASCII range fill and the same fused data for other
input. A diagnostic control additionally runs `str::from_utf8` on
opaque input before iteration. K still took 9–25% longer on offsets
than this control. This extra pass has different work from K's single
validating decoder. None of these comparisons isolates ABI cost alone.

[observed] Cold and repeated host allocation probes agreed. Offset
requests for the batch of twelve labels went from 25 to 12 and peak
live payload went from 128 to 104 bytes. For ASCII, mixed and combining
input, K and fused Rust made one request each and used 65,544, 36,872
and 32,488 bytes. Shipping Rust used 65,544, 32,768 and 32,768.
Mixed CSS peaked at 306,696 bytes against 302,592 shipping. All returned
to the starting live count after the result was dropped. These counters
exclude allocator metadata and stack. The executable was 574,392 bytes
against 541,000 shipping, including the 33,024-byte static table.

## What generated code costs here

[observed] A single external call still left private calls to `decode`
and `advance` per scalar in the general loop. Fable flagged host drift
in the initial forced-inlining trial. The independent repeat on that
version saved 14–21% on offsets. In `inline` and `inline-repeat` only,
the generic summary's `k/rust` column compares hinted K to ordinary K.
For the final code, `hints/summary.txt` uses `k/normal` for that comparison.
It shows 12.5–20.2% faster non-ASCII offsets and 2.6–6.3% faster non-ASCII
CSS after adding Clang always-inline hints to private functions in a
copy of generated C. ASCII remained unresolved against ordinary K.
Even then K took 15–23% longer than fused Rust on non-ASCII offsets.
This diagnostic does not alter the compiler or remove checks. See
`generated/final.s` and `generated/final-inline.s`.

[inferred] Keep both language experiments and the research port.
Keep shipping Rust for all workloads. Optimize compiler handling of
private calls only after trying unrelated programs and measuring size.
A reusable checked UTF-8 view deserves investigation once a second
caller has the same need. K still lacks Rust's easy way to carry that
invariant across this interface. The tests do not justify unchecked
decoding or merging the asynchronous and synchronous APIs.

[observed] To keep 15 current links, this study and its two RFCs took
the places of the completed trials in LLP 0034.010.000, LLP 0035.001
and LLP 0035.002. Their sources, reviews and parent links remain.

## Private call comparison

[observed] [LLP 0036.002](0036.002-private-calls.rfc.md) keeps the
unmodified K source and two private functions. It adds an experimental
standalone compiler switch. I used the same Exact3 archive, caller and
inputs as above. Results are in `Laser-Private.Zey2z5`. Each column pair
below is the percentage change in time for the compiler trial, first
shuffle then second. Negative means faster. See `result/summary.txt`
and `repeat/summary.txt` for intervals, control runs and split medians.

| Workload | vs ordinary K | vs fused Rust | vs shipping Rust |
| --- | ---: | ---: | ---: |
| Labels, offsets | −9.5 / −13.7 | +18.8 / +15.9 | −36.0 / −36.7 |
| ASCII, offsets | +1.5 / +2.1 | +43.9 / +45.2 | +119.8 / +112.5 |
| Mixed, offsets | −12.9 / −19.5 | +35.3 / +29.8 | −42.9 / −46.6 |
| Marks, offsets | −15.8 / −13.0 | +30.6 / +34.0 | −47.5 / −47.5 |
| Labels, CSS | −2.9 / −4.2 | +5.4 / +5.3 | −14.2 / −14.1 |
| ASCII, CSS | −0.7 / −1.2 | +1.4 / +0.5 | +1.3 / +4.0 |
| Mixed, CSS | 0.0 / −3.3 | +5.7 / +5.6 | −13.9 / −14.1 |
| Marks, CSS | −3.4 / −5.2 | +7.5 / +5.3 | −21.8 / −20.7 |

[observed] With ranks 15 and 37 over 51 shuffled pairs and 24 comparisons
per series, all six non-ASCII offset intervals against ordinary K were
below zero. Both halves improved in each case. Most CSS comparisons
against ordinary K remained unresolved. The duplicated shipping control
and shifts between halves show noise on this shared machine. ASCII
offsets still take over twice the shipping time. The trial left heap
measurements unchanged from ordinary K, including the mixed CSS peak
of 306,696 bytes. All three Exact3 builds with K passed the differential
driver and 81 tests with 7 ignored. Unchanged standalone and mixed
script paths agreed on 2,007 checks each.

[observed] Keeping the general scan in Rust and using the same one-pass
byte validation through generated bindings versus directly produced
offset deltas from −3.3 to +4.3%. All eight intervals include zero.
Against that same-ABI Rust control, hinted K still took 11.7–18.5%
longer on non-ASCII offsets. It is a separately compiled implementation
and keeps Rust's own ASCII loop. The K entry has 125 static conditional
branches compared with 90 in this Rust control. Counts include cold
paths and do not measure dynamic execution or attribute individual costs.

[inferred] Keep the flag for diagnosis. Preserve shipping Rust. A new
binding convention alone looks unlikely to close the general scan gap.
Study the ASCII fill and redundant work in the output adapter separately
from the checked scalar transition. No new surface syntax was needed.

[observed] The current link for the completed LLP 0036.000 trial made
room for LLP 0036.002. The original visibility RFC and reviews remain.

[observed] The separate length sweep in `checks/sweep.txt` uses live
borrowed preallocated slices, the generated wrapper and a native function
that returns only the length. Its median premium over a black-boxed local
length was 0.30–0.32 ns per call. On eight bytes the validating Rust
scanner took 22.4 ns directly and 22.8 ns across the ABI. K took 27.9 ns.
These are warm-loop throughput measurements on one host.

## Checked output

[observed] [LLP 0036.003](0036.003-output-prefix.rfc.md) tests writing
directly into reserved Rust vector storage. The example remains ordinary
portable K. It first reduces the high bits of eight-byte words, then
writes consecutive offsets. It checks available input and output before
each group. A line feed triggers the CRLF check, including across words.
The host uses byte length for ASCII at 32 bytes and up, scalar count
otherwise. Both versions use the same large-input Rust fallback.
The current link for the completed 0036.001 trial made room for
0036.003. The original RFC and reviews remain.

[observed] The comparison used the same pinned Exact3 archive on one
shared M5 Ultra. `Laser-ASCII.WDtqRV` includes the caller, full result
hashes, both timing series, independent review inputs and rebuild steps.
Each cell below gives two median paired time changes in percent for K
with checked append. Negative means less time. The prior column uses
the private-call trial above, rebuilt in this comparison. Rust range
uses a CR search and extends ranges. Rust word uses the eight-byte
LF test and a range fill. Both avoid prefill, exploit valid Rust
strings and use a fused scalar path. K validates incoming bytes.

| Workload | vs prior K | vs shipping Rust | vs Rust range | vs Rust word |
| --- | ---: | ---: | ---: | ---: |
| Labels, offsets | +0.0 / +0.3 | −36.7 / −36.9 | +35.6 / +37.0 | +16.7 / +17.0 |
| ASCII, offsets | −45.4 / −45.5 | +5.7 / +8.8 | +14.6 / +14.9 | +30.1 / +33.5 |
| Mixed, offsets | −2.6 / −1.4 | −46.5 / −46.4 | +25.8 / +27.3 | +25.2 / +26.9 |
| Marks, offsets | −0.8 / +0.4 | −48.0 / −48.1 | +28.1 / +28.3 | +25.4 / +26.3 |
| Labels, CSS | +0.1 / +0.1 | −13.5 / −13.5 | +8.5 / +7.1 | +4.3 / +3.8 |
| ASCII, CSS | +0.2 / +1.5 | +1.5 / +4.9 | +0.4 / +1.9 | −1.4 / +0.9 |
| Mixed, CSS | +1.5 / +1.3 | −12.9 / −12.7 | +4.9 / +5.0 | +2.5 / +4.6 |
| Marks, CSS | +1.2 / +0.9 | −19.6 / −19.8 | +7.8 / +7.9 | +6.5 / +7.1 |

[observed] Each series used one warm-up and 51 shuffled pairs. Ranks
14 and 38 give simultaneous intervals for 40 comparisons per series
against shipping, fused, range and word Rust plus the new initialized K.
See `result/summary.txt` and `repeat/summary.txt`. Against initialized K
with identical sizing, append cut ASCII offset time by 33.0% [29.8, 35.1]
and 30.1% [28.3, 33.2]. Both halves improved. No other workload showed
a clear loss above 5% against that control. Against Rust word, ASCII
offset time rose 30.1% [26.2, 34.3] and 33.5% [29.2, 36.0].
Both ASCII CSS comparisons against prior K span zero. All duplicated
shipping intervals span zero. These measurements cover one host and
the same binaries across shuffles. They cannot rule out layout effects.

[observed] Diagnostic changes on ASCII offsets were −14.5 / −14.6%
for the scan rewrite, −6.8 / −8.0% for conditional sizing and
+5.8 / +6.1% for the additional writer checks on initialized slices.
Against that same checked object on initialized storage, direct append
took 36.2 / 34.6% less time. These are separate ratios. The output
conversion to usize reuses the allocation on this target. The successful
caller returns the vector descriptor without a conversion loop. Native
object text changed from 3,152 to 2,716 bytes for initialized K and
2,852 for checked K. The private table remains 33,024 bytes.

[observed] Cold and warm allocation counts, peak requested bytes and
retained bytes matched prior K for all eight workloads. ASCII offsets
used one allocation of 65,544 bytes. Mixed CSS used 4 allocations
peaking at 306,696 bytes versus shipping Rust's 15 at 302,592 bytes.
All measured calls returned to baseline after dropping results.
Ordinary, checked and forced K each passed the full differential driver
and 81 Exact3 tests with 7 ignored. The checked builds tested appending
after a nonempty prefix into dirty spare capacity. All five standalone
and script configurations agreed on 2,007 checks each.

[inferred] Keep the option experimental and leave production Rust in
place. The two biggest remaining opportunities are contiguous range
generation and the general Unicode transition. Six alternative source
spellings in `checks/fill.txt` did not remove the run of capacity
branches on this target. A checked range operation needs evidence
from another real writer before expanding the trusted implementation.
Next compare the general loop with Rust validating the same bytes,
separating decode, transition and storage. Keep the same baseline
and check the integrated CSS cost again before considering adoption.

## Reusing consecutive writes

[observed] The prior checked ASCII object contains eight separate store
bounds branches for an eight-position run. A diagnostic edit of generated
C kept the checked loop as fallback, tested cursor equality and both
endpoints, and filled a local range before copying. The median warm,
initialized CRLF scan in 31 shuffles fell from 2.15 to 1.52 µs in that
screen. The machine was shared and we did not time an integrated caller
or spare publication in that probe. See `Laser-Ranges.CevLgD/src/probe.py`
and `checks/probe.txt`.

[observed] The same Exact3 revision has an independent producer.
`game/physics/2d/src/solver.rs`, lines 529–531, clears a Vec of usize
and extends it with 0 through body count exclusive before joining
islands. The 3D solver has the same operation. A direct K spelling in
`src/roots.lsrk` compiles under Lean on initialized storage but needs a
cursor, loop, cast and increment. The current output profile demands
a byte input even when only a count is needed. Pretending unrelated
storage is an input would obscure ownership. This trial considers
only the 2D initialization step.

[inferred] Compare both producers before specializing the compiler.
The roots loop is much less concise than Rust's range, and Vec reuse,
capacity and fixed overhead matter more here than rich text processing.
Keep the solver, frame scheduling and production calls in Rust. Measure
the section and an actual scene, including small body counts. Compare
the same algorithms with all checks before attributing any improvement
to the [range trial](0036.004-checked-ranges.rfc.md).

## Checked ranges on two producers

[observed] [LLP 0036.004](0036.004-checked-ranges.rfc.md#panel-and-disposition) records the restricted experiment. Using 51 shuffled matched rounds after warmup per link, ASCII offsets took 1.376 and 1.597 µs in K, 20.94% and 14.52% less paired time than shipping Rust. Against the Rust word scanner, K changed by −2.43% [−4.15, −0.85] and +13.09% [10.41, 16.91]. Against the validating Rust variant the corresponding figures were −5.27% and +9.24%. These are per-link simultaneous median intervals with 40 planned comparisons. Changing link order also changed placement. There is no causal attribution to alignment alone. The full ASCII CSS comparison does not demonstrate parity.

[observed] The 2D island initialization experiment ported only two Rust lines. With reused storage, eight bodies took 2.758 ns in K and 1.801 ns in Rust, paired +53.94% [50.62, 56.86]. At 16,000 the interval crossed zero. At 0, 8 and 96 dynamic bodies the full-step intervals all crossed zero. Ninety successive state hashes per scene, digests and recorded heap costs matched. See `Laser-Ranges.CevLgD/physics` for the independent 30-comparison family. [LLP 0037](0037-writing-k.research.md) tests a simpler spelling.

[inferred] Retain Rust for both. Text needs integrated tuning against the best Rust controls. The tiny reset pays call and validation costs that an inlined range avoids. Investigate a larger unit of work before specializing this interface.

## From the synchronous writer to scheduled calls

[observed] At Exact3 `c412b1a3`, `text/engine/src/itemize.rs` lines 340 and 676, `linebreak/css.rs` line 81 and `lines/prepare.rs` line 275 call `boundary_steps`. Work is charged before processing. ASCII charges the full next chunk of up to 256 bytes, including a final short chunk. Other text charges one Unicode scalar at a time. A checkpoint yields on the carry out of an eight-bit budget. The [result trial](0036.005-writer-results.rfc.md#decision-after-the-two-rounds) leaves these four calls and the Rust scheduler intact.

[observed] `Laser-Writer.58xiNM/src/checkpoints.rs` tests the original Rust future on 91 inputs for all 256 starting budgets. It compares offsets against streaming `GraphemeState` and checks poll count and residual budget after completion and cancellation. There were 23,296 completions and 54,468 cancellations including drops before first poll. This is a Rust reference test. It cannot see intermediate private stores or prove prompt release of every allocation.

[inferred] Next port one resumable grapheme engine. Keep the scheduler and allocation in the host first. Pass bounded work to K, carry the streaming state across calls and release all loans before yielding. Preserve the ASCII charge rule and partial chunks. Test CRLF, emoji joins, regional indicator parity, combining marks, cancellation and exactly one terminal endpoint. Compare section cost, peak storage and the four consumers against shipping and equivalently optimized Rust. Keep the research and review loop after correctness and baseline measurement. Profile the integrated path before deciding on new syntax or adoption.

## Resuming a paragraph

[observed] In the isolated Exact3 `c412b1a3` text engine the [host](../examples/grapheme/adapter.rs.in) now calls K for the public scalar, synchronous and scheduled APIs. The original segmentation logic remains only in the test oracle. A `Batch` carries next byte, scalar work, number of offsets written, success and Unicode history. It can consume a scalar without producing an offset. Invalid input and short output refuse the loan. The caller discards all speculative stores on refusal. Normal completion appends one terminal byte position.

[observed] Exact3 charges ASCII chunks before scanning. Otherwise, the host asks how many scalars fit before the next carry, charges actual use and prepays the crossing scalar before yielding. Each K call sees at most 256 scalars and 1,025 input bytes, including one possible lookahead byte to distinguish a chunk from EOF. The host retains the original ASCII classification pass. The host resizes an initialized output suffix, lends it exclusively to a synchronous call and truncates before suspension. The memory record does not establish an allocation-free host.

[observed] In `Laser-Steps.5iDB7M` the initial K run and the forced build matched 23,296 completed futures, 54,468 cancellations and the independently computed streaming offsets. Generated bindings needed no handwritten unsafe code. Script-level count tests stayed green in both directions. All 1,112,064 scalar values and 130,321 four-property sequences passed. The name `next` describes a window-relative displacement while the written outputs are absolute. The extra lookahead and work accounting are easier to get wrong than the native Rust iterator. K needs explicit handling of invalid raw bytes. Its typed history made carrying state without a suspended loan straightforward.

[observed] The first 15 paired exploratory rounds on the same four synthetic inputs include full preparation with unit budgets, the scheduled section and the synchronous call. Rust controls are shipping Rust and a fused, validating Rust scanner retaining shipping ASCII. With other checks overlapping, scheduled ASCII took about 19.5 times as long as shipping. Mixed text was 32% quicker than shipping and 39% slower than validating Rust. Allocations on these scheduled and preparation paths matched shipping. See `initial/summary.txt` and `checks/*.txt`. This is a baseline only.

[inferred] First measure a K ASCII path retaining the exact charges, cross-chunk CRLF and valid terminal offsets. Avoid a language primitive for one scheduling policy. Test why a new caller also changed generated code for existing functions in [0036.006](0036.006-multiple-callers.rfc.md). Keep the production path unchanged.

## Revised scheduled trial

[observed] The first reviewers found two missed behaviors. Rust reaches equal states after `a` and `U+0600 a`. K stored a transient boundary decision in the state and compared unequal. Also a small caller estimate could cause a panic on otherwise valid input. The initial scheduled label median was 32% slower than shipping [+3%, +94%] and all eight preparation comparisons spanned zero. See `Laser-Steps.5iDB7M/trial/equality.txt` and `initial/summary.txt`.

[observed] The revised `Transition` separates the boundary decision from state, and invalid scalar input is explicit. The host appends the terminal endpoint. K consumes up to 256 scalars and returns a relative byte count and absolute starts, with no lookahead. The output suffix is initialized on demand. Short capacity retries once from the same state with enough room. At a pause the only persistent state is host-owned. K uses a validated ASCII chunk path when possible. It carries CR across chunks and leaves possible Prepend interactions to the general scanner. The non-ASCII path can end its byte window inside an unconsumed scalar, so a successful call only validates the portion consumed.

[observed] The revised direct and forced builds agreed on all 853 pinned Unicode 18.0.0 grapheme test rows and 2,208 resumable scans. We test random quotas, refusal, partial stores, high offsets, malformed data beyond a quota and the public equality counterexample. A second reference test covers 8,192 estimate and budget cases including zero and one as estimates. It checks both byte position and written length at 19,340 suspensions. See `checks/test-batch*.log` and `checks/ucd-*.log`. Passing this suite cannot rule out a shared error such as the treatment of a leading Indic linker.

[inferred] Keep both host and K implementations experimental. Include shipping Rust, the per-scalar fused validating scanner, a fused scanner using Rust characters, and a validating Rust batch implementation with the same caller and scheduling in the comparison. Measure all four workloads in both link orders on synchronous, scheduled and preparation paths. Check memory and cancellation. The scheduled job covers real paragraph preparation. It does not establish that every branch of all four call sites executes in the benchmark. Keep the [revised inlining decision](0036.006-multiple-callers.rfc.md#revised-decision) separate from the port.

## Scheduled comparison

[observed] In `Laser-Steps.5iDB7M/{result,repeat}` we ran 51 paired rounds after warmup per link order. The order of inputs, operations and executables was shuffled within rounds. Numbers below are median paired changes in elapsed time. Negative means K took less time. Each cell gives the ordinary and reordered links. Files `summary.txt` give sign intervals corrected for 60 comparisons per link. These synthetic workloads exercise one machine. The two links are a sensitivity check.

| Scheduled section | Against shipping Rust | Against validating Rust with identical host batching |
| --- | ---: | ---: |
| Short labels | +14.2%, +11.1% | +14.6%, +17.2% |
| ASCII | +65.8%, +77.9% | −10.7%, −2.8% |
| Mixed scripts | −29.2%, −35.4% | +29.3%, +32.2% |
| Combining marks | −31.8%, −37.2% | +27.7%, +41.5% |

[observed] The change cut the original scheduled K ASCII time by 91.1% and 91.0%. Its second interval against matched Rust spans zero. All eight paragraph preparation intervals against shipping span zero. For example, mixed text took 631 µs against 643 µs in the ordinary link, with a paired change of −1.5% [−3.9%, +2.2%]. The synchronous, per-scalar and scheduled APIs must be assessed separately. The `trusted` control uses Rust characters only on the scheduled path. The public scalar call still crosses a native boundary per character and has no standalone timing.

[observed] On scheduled and preparation calls, counts of allocations including reallocations and peak requested live bytes matched shipping for all four workloads on two passes. The scheduled mixed case made one allocation peaking at 36,872 bytes. Preparation made 2,563 with a 585,300 byte peak. The synchronous mixed case reduced 12 calls to one while raising the peak from 32,768 to 36,872 bytes. This measures the Rust allocator on a 64-bit host. The scheduled vector conversion may need additional storage on a 32-bit target. See `checks/{ship,batch,final}.txt`.

[observed] A separate caller trace shows preparation alone in the timed job shape. The release tests reached preparation and CSS. Twelve styled inputs split inside combining, emoji, regional indicator and Indic clusters. Both itemizer sites ran and all twelve itemization dumps matched shipping. No retries appeared at these four sites in the trace. Artificially small estimates remain a separate test. The [comparison harness](../examples/grapheme/compare.rs.in) also preserves the shared behavior of U+094D followed by U+0915, both at the start and after ASCII `a`. Both implementations join without tracking an earlier Indic consonant. Keep this open as a potential correctness issue independent of port equivalence.

[observed] After timing, the Rust vector alias changed for `no_std`. The generated native object matched after normalizing the build-specific symbol prefix. We reran release correctness, memory and bridge checks. The Lean pass discharged 63 of 97 obligations, including the synchronous count bound. This does not prove Unicode segmentation or scheduling. Reproduce the core test in the [example](../examples/grapheme/README.md). [Panel dispositions](0036.006-multiple-callers.rfc.md#second-review-and-disposition) record the remaining concerns.

[inferred] Keep Rust in production. Profile preparation and the cost of crossing the language boundary before further specialization. Resolve the shared Indic behavior against an independent oracle before changing either implementation. Prioritize the next adjacent text component where K can keep state and storage across more work. Keep both section and integrated parity requirements.

## Unicode 18 linker rule

[observed] The potential discrepancy identified in the [scheduled comparison](#scheduled-comparison) is resolved. [Unicode 18 revision 49, GB9c](https://www.unicode.org/reports/tr29/tr29-49.html#GB9c) permits a linker followed by zero or more Indic extenders to join the next consonant. [Revision 47](https://www.unicode.org/reports/tr29/tr29-47.html#GB9c) required an earlier consonant. Exact3 pins 18.0.0. Its checksum-verified [test data](https://www.unicode.org/Public/18.0.0/ucd/auxiliary/GraphemeBreakTest.txt) explicitly joins U+094D to U+0915, both directly and with intervening U+0308. Keep the existing K and Rust state machines. The [direct test](../examples/grapheme/compare.rs.in) now checks independent byte offsets, including interrupted chains, across quotas. The original panel concerns are preserved as submitted.

[observed] In 25 randomized profiling rounds of the same unit-budget job shape, the grapheme stage occupied 0.26–5.89% of shipping Rust preparation across the four workloads. Line breaking took 12.35–29.33%. These are instrumented stage shares including polling, with identical dumps. See `Laser-Phases.2JR5EO/profiles` and [the next experiment](0038-exact3-line-breaking.research.md).
