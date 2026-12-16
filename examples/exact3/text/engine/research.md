# exact-text port study

**Type** Research · **Status** Draft · **Systems** Exact3, Language, Interop  
**Author** Codex · **Date** 2026-12-15

Lane-local companion to [LLP 0042](../../../../llp/0042-parallel-exact3-port.research.md).
The brief confines edits to this crate and leaves Astra 6.3, Fable and Neon
open. No independent assessments or production adoption.

## Predeclared comparisons

Compare the full ordered grapheme offsets of the nonempty text rows in
tests/breaks.txt and a 257-byte ASCII line crossing CRLF. Measure the scan
against an equivalent Rust writer using GraphemeState and preallocated u32
offsets, and the caller including allocation and Vec conversion against
shipping Rust. Check every offset before timing. Alternate order across
21 pairs after warmup, include a second Rust run as a noise control.
Report median paired relative change and the 5th to 17th ordered changes,
a distribution-free interval for the median. Only an upper bound below zero
and no unresolved memory or integration cost could support replacement.
Keep failures and uncertain comparisons. Measure requested allocation
bytes separately from timings. A second workload for UAX 14 uses the same
corpus and rules. No optimization pass until after integration.

## Dependencies and initial findings

[observed] The table assembler transcribes original Unicode 18 ROM into
scratch. Source files under vendor are byte-identical to text/tables, base
snapshot 002 text, layout/api shared and budget, and layout/unit helpers.
No layout substitute is used. Standalone replay joins record calls. The
native sibling probe imports 78 declarations from shared.lsrk. LSR0203
still prevents passing TeWork from work.lsrk to grapheme.lsrk as a record.
The compiler upgrade removes the need to duplicate declarations in native
scalar consumers. No proposal beyond the existing record import research.

[observed] The first oracle link failed with "Unknown attribute kind (105)"
when the system linker read Rust bitcode. Matching thin LTO and codegen
units to the pinned release profile fixed the link. The first capacity
mutation survived with "passed":2,"failed":0 because the two-byte input
filled both slots and refused only its terminator. Added a three-byte case
to exercise the distinct mid-chunk refusal. No expected value changed.

## Graphemes and work

[observed] See [initial paired data](grapheme-baseline.json). On this
shared Arm64 host K was slower on all four workloads. These numbers are
paired percent changes (5th, median, 17th). The 257-byte control puts LF
at byte 256. The last two columns count peak live requested heap bytes
above the pre-call baseline. They exclude inputs and preallocated output.

| Workload | K vs Rust | Rust control median | Rust bytes | K path bytes |
|---|---|---|---|---|
| 271 corpus rows, borrowed | +30.58 / +31.71 / +50.40 | +0.32 | 0 | 0 |
| Corpus, allocated | +26.88 / +28.35 / +42.71 | +3.26 | 24576 | 36380 |
| ASCII, borrowed | +38.19 / +46.13 / +65.38 | +0.18 | 0 | 0 |
| ASCII, allocated | +333.04 / +344.31 / +462.65 | +0.51 | 2064 | 3088 |

[observed] The Rust control is noisy. K validates the mixed string and
decodes it again. The Rust adapter currently stages u32 offsets and widens
to usize for the returned Vec. Rust owns those two allocations and drops
unpublished buffers on cancellation. That gap matters especially on ASCII.
The K writer allocates no heap, tracks the published prefix, accounts for
a chunk before suspension and keeps that charge on retry. The reference
Rust private modules are compiled separately to observe polls and credit.
The 30 traces cover initial steps 0, 1, 127, 254 and 255. The first
integrated link failed with E0463, "can't find crate for exact_text".
The transitive dependency needed a Rust dependency search path as well as
the native archive path. Adding that path preserved forbid(unsafe_code)
and all original tests. 81 engine tests and three balance tests passed.

[inferred] Use a K-owned storage path for an integrated session and a
single borrowed conversion boundary where Rust needs a Vec. Retain
the syntax. Further timing work belongs to the integrated pass. The
current evidence does not measure text layout latency or prove parity.

## Unicode line breaking

[observed] The reader stages one uncommitted token for LB9 and two complete
lookahead tokens. A positive result publishes the prefix. Each opportunity
contains the offset, forced bit and two histories. Each history records two
tokens (21-bit scalar, six-bit class, one ZWJ flag) and non-space class and
four state flags. The observer reads private fields from the pin's Debug
output, using the input characters, 'A' for LB10 and property enum names.
Only the recorder depends on the Debug spelling. The CSS caller requests
strictness for CJ alone. The token observer appends a recorder to an exact
copy of the private tokenizer, leaving the oracle crate unchanged.

[observed] Adding the second UTF-8 boundary made the invalid-input mutation
ambiguous. The driver stopped at "assert tests.count(old)==1". Targeting
the grapheme check by its complete guard restores the original mutation.
The token reader also tests invalid input and capacity explicitly.

[observed] The matching Rust scan uses the pinned rules and ASCII class
table with the same sliding successor window. The shipping public call
allocates tokens, opportunities and offsets. K uses table lookup even for
ASCII. Timing and memory use the same protocol as the grapheme study.
See [paired samples](line-baseline.json).

| Workload | K change, 5th / median / 17th (%) | Rust control median (%) | Rust peak bytes | K peak bytes |
|---|---|---|---|---|
| Corpus scan | 22.91 / 30.37 / 32.03 | 1.27 | 0 | 0 |
| Corpus allocated | 0.03 / 13.75 / 23.32 | -0.76 | 149376 | 29028 |
| ASCII scan | 60.51 / 88.17 / 118.21 | -1.43 | 0 | 0 |
| ASCII allocated | 64.75 / 81.87 / 96.62 | -0.57 | 4368 | 1040 |

[inferred] Lower peak allocation does not settle latency. There is no
parity result. Look first at ASCII lookup and repeated UTF-8 validation
in the later integrated profile. The current syntax supports the ordered
tests directly. No language change proposed.

## Work collections protocol

Before measuring, compare gathering u32 IDs after 513 pushes including
the final partial page, with and without the output Vec. Apply the same
timing and memory rule. Measure the scheduler separately from the storage
pass. A host Vec or destructor remains host work wherever used.

[observed] The local integration branch published the pinned Unicode
ROM in 87a9c7b1. The engine now joins the committed gen_lb, gen_bidi,
gen_grapheme and gen_script declarations and all five lookup modules
in upstream order. The previous transcription step has been removed.
There is no Rust input to assembly. The earlier timings predate this
change. Shared layout declarations and snapshot 002 text still match.

[observed] The unguarded tiny arena test failed before the owner was
integrated. The first disagreement and the reduced compiler probe are
shown below. The native inline storage allowed a fifth u32. Pilot
honored the requested budget. The implementation uses an explicit logical
limit and checks every physical append separately. Test both a refusal
inside the inline buffer and a real spill past 1,024 bytes. The compiler
probe remains separate from the implementation results.

```text
FAIL test_te_parts_rollback: pilot=Ok(1) arm1=`test_te_parts_rollback 0 0` arm2=`test_te_parts_rollback 0 0`
FAIL test_te_tiny: pilot=Ok(1) arm1=`test_te_tiny 0 0` arm2=`test_te_tiny 0 0`
```

A signed shift in the extra position assertion failed with LSR0117.
Check non-negativity then split the unsigned packed index. The native
paged build uses the existing llvm-ar in scratch because Darwin ar
rejected the D flag. Sharing a public scalar function in the same build
failed with "paged owners have a private ABI". Compile the scalar
adapter and the owner separately. The native pager does not target Wasm.
Only the cursor, addressing and table algorithms are portable.

[observed] The [work samples](work-baseline.json) include 21 ordered pairs
for 513 operations. The timer repeats each gather 1,000 times and each
scheduler pass 3,000 times. The untimed meter counts peak live requested
heap above the caller's baseline, including Rust allocations, the generated
session, the C directory and page storage. It intercepts malloc, free and
realloc in the emitted owner alone. A nonzero final live delta fails the
run. This excludes stack, allocator overhead and the resident ROM.

| Workload | K change, 5th / median / 17th (%) | Control median (%) | Rust bytes | K bytes |
|---|---|---|---|---|
| Scheduled charges | 336.71 / 351.65 / 385.22 | -0.12 | 0 | 0 |
| Borrowed gather | 79.17 / 96.80 / 103.19 | 0.02 | 3168 | 3192 |
| Allocated gather | 89.18 / 90.77 / 94.64 | 0.00 | 5220 | 5244 |

The scheduled loop crosses the scalar ABI per call. The Rust compiler can
inline its reference. The borrowed Rust variant uses stock Parts push and
copies full pages and the tail to a slice. The allocated Rust comparison
executes shipping gather. K uses one append, drains its ID pages, and
retires every block. These results cannot establish parity. K pages do
not yet own the generic Rust payloads in preparation.

## Next comparison

Repeat both Unicode workloads with K owning all unpublished pages until
final publication. Compare both kernels with the matched writers and
also time the generated session plus publication, conversion and retirement
against the shipping public calls. Include the same independent byte meter.
Test the small pages, a chunk split at CRLF and refusal followed by retry.

For the integrated cost, prepare and lay out the same 271 paragraphs
at width 320 with the style and direction protocol of prepared_footprint.
Compare every formatted Line field before timing. Warm each process once,
then time one full corpus including preparation, layout and destruction.
Keep input construction outside the timed interval. Alternate stock,
integrated and duplicate stock in the same 21-pair protocol. Apply the
same separate peak live byte measurement. The hybrid still exercises
Rust itemization, preparation and painting and has no adoption claim.

## Native scan ownership

[observed] One private native session now owns unpublished grapheme,
line offset, opportunity and token data. Portable and native paths share
the same UTF-8 reader, Unicode rules, work and window transitions.
Native output uses a K arena. A previously published result cannot be
edited. Work, open tokens and cursor changes commit only on a successful
poll. A capacity refusal rolls back every new row. The caller retains
the same immutable str and can retry with a larger limit. The owner
returns 1 for a checkpoint and 2 for a strictness request. Reading
is permitted only after 0. Destroying the native owner releases the
entire arena, including on cancellation. Rust is responsible for the
returned API Vec and for the lifetime of the input loan.

[observed] The first paged builds failed with "unsupported function
base_kind in page trial" and "unsupported function tt_raw_line_break
in page trial". Passing a single constant byte slice to a helper
reproduces the issue. Ordinary native ownership verifies. The paged
work list remains separate. The window uses a 256-word temporary and
retains one open pair on the token path. Neither partial batch nor a
strictness request publishes a result.

[observed] The native binding checked 1,602 scan recordings, including
credit and callback order for 65 traces. The ordinary owner survived eight
destroy and recreate checks. The paged ID owner matched 120 traces and
ten cancellations, with the table writer matching 35 more traces.
The remaining 128 rows compare ASCII properties. The 1,885 total counts
each input once even where both storage paths replay it. The suite
refused 56 seeded defects. The three non-data release tests that Cargo
normally ignores passed through both builds. Four full-data tests
require the absent pinned Unicode 18 files. The 10 and 47 bundled rows
are a subset. Bidi and contextual shaping remain separate groups.

### Session and integrated results

[observed] The first [owner measurements](scan-baseline.json) used
the updated K Unicode tables and base text snapshot 003. Both public
Rust signatures allocate a Vec. The experimental path includes a native
session, storage, conversion in 256-word batches and destruction.
The byte meter now covers both generated owners. All 2,194 lines from
the corpus compared byte for byte in the pinned Debug representation.
The timings below report the 5th, median and 17th ordered percentage
changes over 21 pairs. Heap bytes are peak live requests above baseline.

| Workload | K change (%) | Control median (%) | Rust bytes | Hybrid bytes |
|---|---|---|---|---|
| Corpus grapheme scan | 21.30 / 28.80 / 32.54 | -0.46 | 0 | 0 |
| Corpus grapheme Vec | 29.72 / 31.51 / 33.76 | -0.13 | 24576 | 20680 |
| Corpus line scan | 28.45 / 32.46 / 40.79 | 1.11 | 0 | 0 |
| Corpus line Vec | -0.02 / 16.91 / 20.25 | -8.94 | 149376 | 9608 |
| ASCII grapheme scan | 39.03 / 44.16 / 58.07 | 0.02 | 0 | 0 |
| ASCII grapheme Vec | 1741.25 / 1887.74 / 2183.83 | -1.53 | 2064 | 5272 |
| ASCII line scan | 65.49 / 79.23 / 93.50 | 2.96 | 0 | 0 |
| ASCII line Vec | 79.73 / 94.92 / 121.37 | 7.27 | 4368 | 1176 |
| Prepare and lay out | 16.73 / 28.40 / 59.65 | 2.10 | 292348 | 317644 |

[inferred] The largest regression is short ASCII grapheme output.
Session initialization, a second result buffer and boundary crossings
are plausible costs. Profile them separately when the groups are linked.
The smaller mixed-corpus scan allocations did not reduce whole-layout
peak usage. The corpus line Vec interval includes zero. Keep Rust.
Checked integer records and the split window are adequate for now.
The remaining constant-slice pager restriction and inline arena refusal
are issues in existing implementations. No language change proposed.

## Retirement comparison

Before measuring, compare the session's handoff of work-list pages to
layout's published release FIFO with the same page counts, limits and
final empty step as Rust. Time short and deferred retirement in the
same paired protocol, including the stock layout iterator. Measure
the updated integrated workload again. Preserve the earlier samples.

[observed] Received layout graph and base snapshot 003 through local
merge 9f6c2851. The layout graph's release operations consume a handle
to the page iterator. A final empty probe is a charged step on the
deferred path. The item count alone cannot recover page count because
popping the first row of a new page can leave an empty tail. The
retirement recorder therefore replays both pushes and pops before
comparing every drop count. Test 0 and 1 credit, partial drains,
resumption, queue refusal and retry with the original handle. K
chooses immediate or deferred retirement in the adapter. The Rust
FragmentArena still enqueues and drops Rust generic values. K services
the independent ID version with layout's real FIFO.

[observed] Joining every layout module for this single FIFO call gave
"counterexamples":4 even without the engine. The same build had
"lean_certify_ok":true and 673/1127 sites approved. Removing graph
left three counterexamples. This remains an unresolved wider check.
The linked K unit includes the unedited declarations for the required
operations from shared, lifetime and drain. It passes the zero
counterexample assertion on both targets at 43/62 sites. All 33
retirement traces matched, including 8,192 and 65,536 items. Seven
mutations of handoff, authority and progress failed as intended.
The original trial of a generic record failed with "K line 1: expected
fn or pub fn". Keep explicit IDs until the typed producers are present.
No placeholder layout helper or external library routine is used.

### Core paired results

[observed] In the [core samples](core-baseline.json) each timing row is stock,
K and a second stock measurement. Use the median of the ratios within
pairs. Dividing the two separate median durations can give a different
answer. The release decision case uses the same exact upper bound
and eight-page limit on both sides, including the out-of-domain check.
It isolates the decision. The three cancellation cases construct and
drop a real Preparation before its first poll and drain the queue with
one step per call. They include item collection, eight repetitions per
timing and one per memory measurement. The 2,048-mark case releases
inline. The larger cases observed 33 and 257 steps on both paths.

| Workload | K change, 5th / median / 17th (%) | Control median (%) | Rust bytes | Hybrid bytes |
|---|---|---|---|---|
| Retirement decision | 46.16 / 46.45 / 47.06 | 0.14 | 0 | 0 |
| Cancel 2,048 | -2.85 / 14.70 / 42.82 | -2.35 | 179276 | 179268 |
| Cancel 8,192 | 11.03 / 16.11 / 36.02 | -1.53 | 696020 | 695988 |
| Cancel 65,536 | 5.82 / 16.14 / 20.58 | -6.00 | 5518292 | 5518260 |
| Prepare and lay out | 4.64 / 19.92 / 39.63 | -2.91 | 292348 | 317644 |

[observed] The 2,194 formatted lines matched again, including the
earlier checksum. The Rust duplicate layout control ranged from -16.64
to +33.20 percent across its 5th and 17th samples. The shared host had
a one-minute load average of 35.81 before timing and 56.05 afterwards.
The largest isolated regression remained ASCII grapheme publication,
at +2,414.85 percent. The matching borrowed writer was +44.36 percent.
Even the two allocated mixed-corpus cases, with their lower peak heap,
took longer at the median (+31.37 percent grapheme, +18.05 percent line).
All sixteen cases and their ordered bands remain in the raw file.

[observed] The native ID harness initially used the recorded presence
of a last element when deciding whether to replace it. The final
version asks K, then compares the actual last value with Rust. Popping
the only member of the tail leaves no last element even when earlier
pages are full. Testing total count instead of tail occupancy fails the
new mutation. The adapter also takes this decision from K.

[observed] A benchmark rebuild failed with E0463, "can't find crate for
exact_text". Cargo placed transitive rlibs in per-package build output
directories. Both the recorder and benchmark now select dependency
directories from the active build's JSON artifact list. The rerun
completed. The integration gate compares each test name and status
across stock and hybrid builds as well as the suite counts.

[inferred] There is no parity result. The cancellation deltas include
host tasks and payload destruction, so they cannot isolate the FIFO
cost. Keep the Rust implementation. In a separate pass after the other
groups integrate, profile repeated ABI calls, UTF-8 validation and
session creation, then repeat both the isolated and public comparisons.
No compiler or syntax change is required for the two scans. Keep the
existing record import proposal separate from the implementation defects
reported to the coordinator. All reasoning here is the author's.

## Verification before the group split

[observed] The initial core check recorded 1,918 inputs in
ten streams. The fresh checkout-style run and final run produced
identical input and answer digests. All 45 tests passed in each of
optimized native, ASan/UBSan and Pilot. The suite caught 64 mutations.
Node executed 15 Wasm tests. Native and Wasm each recorded 249 approved
and 171 residual checks for the main unit, plus 43 and 19 for retirement.
The scan owner had 299 approved and 180 residual, the ID owner 41 and
27, and the sibling build 2 and 2. Residual checks remain live.
The raw tiny-budget probe failed on dc92ac9b. Its later rerun passed
on 378c10b8 with unchanged assertions.

[observed] Both builds passed 81 default engine cases, three normally
ignored release cases, three balance cases and twelve typeset cases.
The unmodified Rust tests agree by name and outcome. Full-crate rung 3
still requires the seven open groups in [the plan](PLAN.md). The
lead combined the original smaller groups to fit the published ranges. Keep the module
root and the two test shapers with their Rust consumers until that join.

## Shared record experiment on 378c10b8

[observed] In the native sibling graph the linked consumer read 380
fields of all 78 records. The aggregate matched the seed. A separate
three-arm sibling test passed. Scalar APIs can use this recipe directly.
A typed call still failed at the import boundary even when both modules
used the same declaration. See [minimal cases](BLOCKERS.md#friction).
Explicit targets and owners require closed programs. The combined build
stages each declared producer once, checks for name collisions, verifies
the joint unit and compiles its C output. Separate owner builds retain
the closed allocation and destruction boundary. The initial joint unit
had 951 symbols and no counterexamples. The FIFO selector now accounts
for the export annotation added by layout. No layout code was forked.

## Single-line flow

[observed] On Rust 1.100.1 and K 378c10b8, both test functions in
collapse_normal.rs supplied 31 cases, including the borrowed fast path.
The oracle captured 154 additional strings and six mode answers. The
first mutation exposed a missing leading-only space case. Ten small
edge inputs now isolate leading, trailing, adjacent, segment and control
decisions. Eight tests passed per arm and in Wasm, with 13 mutations
rejected. The same file also built with native sibling imports for
TeTrailing and base_scalar. A loop over a modified cursor failed the
Lean cutpoint gate until the end was bound to a local. The returned
count or borrow marker belongs to K. The Rust caller supplies storage
for the owning Cow on request. This path currently rescans dirty text.

## Paragraph storage and scheduling

[observed] K owns raw cells, edge offsets, lookahead and source ranges
through publication. The flow owner uses two native arenas. The pinned
Rust module supplied 406 traces, including every browser paragraph and
46 starting credits on the same box, place and whitespace sequence.
The three-arm check compares every cell's byte, tag, scalar, source,
style and edge list plus pending count and final work steps. Mutating
the width of a supplementary scalar initially passed because it ended
the short test paragraph. Adding a following scalar to the differential
cases caught this. In the joined build, the counterexample count went
from one to zero after replacing subtraction on unrestricted tags with
a total tag mapping. The host still packs the output into Flow, retains
the original layout payloads and performs async polling.

[observed] The first paired run with TeFlowOwner used 21 alternating
triples, optimized Rust, identical public calls, the same full line
output and a separate peak live allocation pass. The 5th, median and
17th paired time changes were +143.85, +148.34 and +373.13 percent for
phase one and +543.18, +581.00 and +839.49 percent for the decorated
normal-Cow workload. Peak bytes were 67,552 versus 182,168 and 6,274
versus 6,274 respectively, Rust first. Full layout had -27.16, -5.96
and +19.20 percent on the same 2,194 lines. Its Rust control moved
-21.33 percent at the median. Peak bytes were 292,348 versus 317,644.
This comparison is unresolved. The older core run is in
[core-baseline.json](core-baseline.json). The collection case still
uses the Rust builder on both sides at this point. Retain shipping Rust.

[inferred] Repeating UTF-8 decoding, the extra item loan table and
building raw rows even on clean single-style input cost more than
direct compact output. Measure those costs separately before adoption.

## Items and byte indexes

[observed] The run scanner and UTF-16 map replayed 69 byte strings, 52
cell descriptions and six virtual scalars. Both test functions for
normal single-line collapse ran against K in the unmodified engine
suite. Interleaved reads through 65,536 appends, mismatched node
generations, decorated empty inlines, refusal and queue draining are
separate checks. One typed payload transfer still requires a host
projection. Storing opaque row IDs in K lets the tests distinguish
alignment, holds, and source identity from host object layout.

The initial [collection run](items-baseline.json) moved phase-one time
by +134.40 percent (5th and 17th changes +100.69, +183.32), item
collection by +154.79 (+129.73, +167.72) and full layout by +26.81
(+15.97, +32.62). The full line transcript was identical. An indexed
plain-text path then avoided allocating raw rows on a clean synchronous
paragraph. On [retest](index-baseline.json), phase one took +65.72 percent
(+34.45, +83.18) and peak live bytes fell from 182,168 to 73,864,
against 67,552 in Rust. Collection still took +158.14 percent
(+130.88, +200.60) and used 19,139 bytes against 19,115. Dirty Cow
took +579.47 (+512.13, +932.01) with equal 6,274-byte peaks.
Full layout took +46.47 (+7.51, +109.16), with 317,644 versus
292,348 peak bytes and a control median of -11.79 percent. Matched calls
include the public Rust return representation. A linear compact byte
lookup avoids an ABI copy but can repeat work. Profile lookups and
per-scalar calls separately before changing storage. No parity claim.

The shorthand K shift on a signed result failed LSR0117. Converting
the packet to u64 before unpacking kept the same representation. The
Rust tail expression in Items::push had no trailing semicolon, so staging
initially failed with a substring error. Selecting the exact pinned
statement fixed the adapter. Rust fixtures and test bodies stayed intact.

## Mutation sampling

[observed] The additional [sample](mutation-sample.tsv) used kmutate
with seed 1 and five faults per implementation file. Run
`python3 oracle/mutate.py 5` after the combined check with TMPDIR
pointing at its scratch directory. Each replay is made from the generated
Rust recordings. Owner-only files run the native ABI harness. Counts are
independent of the targeted mutations in evidence.json and can overlap.
The first replay for work used the grapheme suite, which never reached the
scalar charge facade. The table suite does. Focused checks now cover
single-element and full-page pending transfers, U+0080's isolated
continuation byte, quotation lookahead, nonempty seeds on the wrong scan,
an under-sized line buffer, charge position on short ASCII input, writes
during drain, invalid edge reads, a plain outer inline and empty attached
retirement. A new owner sample accepted a failure to invalidate the
published session on a second finish. The owner harness now attempts
readout after that error. After the reruns 88 of 90 sampled changes
were rejected.
Two conditional edits produced identical results for every reachable
input. The campaign reports those two and exits nonzero. The reasoning
is in [mutation-survivors.tsv](mutation-survivors.tsv). Only the sampled faults are included in this count.

## Flow publication

[observed] For 25 paragraphs the pinned Rust oracle recorded item kind,
atomic payload identity, compact-table flags, byte offset after copying,
same-item decisions, shape indices and edge queries. The last paragraph
has 1,025 non-ASCII cells. Crossing the 1,024-cell threshold changes the
index requirement. The seven byte-index cases also checked 9,668 byte
queries, including offsets inside a scalar and past the end. The owner
refused partial pages and unpublished reads, including after cancellation.
The generated K build works with RUST_TREE unset. It reads Unicode tables
and base snapshot 003 from vendor. The six K layout transfers exercise
the unmodified LaShapeParagraph allocator. There is no local layout or
math substitute.

[observed] The integrated owner now publishes optional source and style
table requirements, packed rows, line-paint and place flags, atomic IDs
and shape indices. The typed Rust projection copies fields and recovers
borrowed payloads. It no longer calls the original Flow::push_raw for
publication. The Rust editing and shaping consumers remain in the path.
K has its own byte, source, opening, resumption and item queries for the
joined consumers. The Rust API still holds the open stack and cached
views, and its bidi producer supplies the controls. The standalone K
item table consumes virtual controls with zero-width source ranges.

[observed] The [flow run](flow-baseline.json) had 19 workloads with
21 triples each, then 21 separate allocation triples per workload.
The two engines emitted identical paragraph dumps and all 2,194
layout lines matched byte for byte. The table reports percent time
changes against optimized stock and peak live requested heap bytes.

| Workload | 5th / median / 17th (%) | Rust control median (%) | Rust bytes | Hybrid bytes |
|---|---|---|---|---|
| Collect items | 155.99 / 166.84 / 210.35 | 2.51 | 19115 | 19139 |
| Phase one | 62.99 / 69.36 / 99.85 | 1.38 | 67552 | 73864 |
| Dirty single-line Cow | 540.29 / 548.78 / 600.95 | 3.06 | 6274 | 6274 |
| Prepare and lay out | 34.16 / 45.98 / 48.94 | -2.12 | 292348 | 317644 |

[inferred] The direction of the regression is clear on these inputs.
The preceding index run overlaps the current intervals. Shared machine
load and a concurrent differential run limit attribution. The next
integrated profile should separate setup, per-scalar calls and conversion
of the typed Rust result, including the second pass over the side tables.
Keep the strict validation, refusal, ownership and release checks while
measuring each change. None of these measurements warrants adoption.

### Native projection replay

[observed] The [binding replay](flow/oracle/pages.rs) reads the same
406 work traces and 25 view traces in pages of 1, 7, 128 and 257 rows.
Each pass checks 43,491 cells, all edge pairs, 403 pauses, final work
credit and the published counts. The view subset also checks source
and style requirements, shape indices and atomic IDs. It uses the same
session slot across destruction and recreation. These traces overlap
the three-arm corpus and add no distinct inputs to the ledger.

The first isolated run found an ambiguous string in a mutation selector.
The reader and projection now have separate publication mutations. The
exact diagnostics and results are in [the failure log](BLOCKERS.md).

### Shared build and ownership checks

[observed] The [flow evidence](flow/evidence.json) records 762 inputs
in nine streams and 223 tests per native arm. All nine recordings
matched the separate Rust oracle run byte for byte. The 65 targeted
mutations failed their tests. Node ran 33 portable Wasm tests. Lean
approved 102 sites and left 55 runtime checks for each portable build,
249 and 138 for the paragraph owner, 188 and 84 for the item owner,
and 62 and 35 for the sibling build. The session tests also covered
11 cancellation points and six item queue sizes through 65,536.

[observed] The isolated combined build and the assembly without a Rust
tree produced the same source digest for 1,049 names. The joined unit
had 606 approved and 344 residual checks and no counterexamples.
This counts checked sites on the compiler's entry assumptions. It does
not prove cancellation safety, termination or native equivalence.
The 78 public records kept their original names and fields.
All 33 vendored files match the merged sources at 95645d51d. The
last merge changed layout's hash and marks helpers. These two files
are available for downstream groups and are outside the current join.

### Combined run at 95645d51d

[observed] The [combined check](evidence.json) ran with fresh output,
Cargo and compiler cache directories. The core produced 1,927 inputs
in ten streams. Each digest matched the prior run. All 48 tests passed
in each of optimized native, sanitizer and Pilot and all 64 targeted
faults were rejected. Node ran 15 core Wasm tests. The core portable
unit had 305 approved and 196 residual checks on each target. Retirement
had 43 and 19, the page owner 41 and 27 and the scan owner 299 and 180.
The unguarded 16-byte arena probe passed on all three native arms.

Both paths passed the same 81 engine, three release, three balance and
twelve typeset tests by name. The four full Unicode data files were
absent. Checks of the staged tree found byte-identical copies of all
32 unchanged Rust engine files, all three files of the two dependents
and the original test sections of the substituted modules. The seven
open groups still need to deliver their implementations. This limits
the integration evidence to the exact paths in the two coverage tables.

## Bidi, visual order and CSS

[observed] The pinned compiler accepts the linked opening stack and
the separate forward walk over matched openings. These avoid a tree
of start and end positions. The walk still has linear work to find
the next match, including when it finds none. The charged visits are
checked against the scheduled Rust future. The replay counts pending
polls and the remaining credit, plus visual steps and previous-level
reads. The visual adapter still copies a typed result on completion.
That conversion and the cost between two charges need separate profiling.

[observed] The original CSS sample let a tab and hyphen condition change
without a test failing. Added a run of tabs followed by ASCII and
Unicode hyphens, punctuation, Latin, Hebrew and CJK. A mutation that
removed every sequence visit stopped making progress. The first
mutant process was terminated. A replay now rejects zero progress before
completion. The repeated campaign completed without a timeout. The
adapter is limited to the paths in [bidi coverage](bidi/coverage.csv).

## Script and shaping experiment

The itemize group replaces the indexed bracket stack, ordered
intersection of script extensions, byte commitment, fallback target
and next byte, joining and hidden predicates, safety bit packing and
line cache selection. The bracket index has 128 open-addressed slots.
Each opener records two links so popping an unmatched inner bracket
and restoring the previous opener for the same key both take bounded
work. The state keeps the number of full discarded pages even at
exact multiples of 256. A pending close costs a charge on each retry.
The native suite retains the independent search over 262,144 strings.

The 401 rows include 64 cache decisions and both sides of the 64-bit
inline boundary. The fallback oracle evaluates the original target
expression copied out of the pinned private function at recording time.
The Rust implementation tests link unchanged. All ten kmutate samples
and sixteen dedicated faults were refused. The K replay checks the
committed byte and work residue as well as every script.

The scalar ABI requires copying the boundary column and repacking
the unsafe flags. An opener row costs 16 bytes for every scalar and
the script state costs 2,080 bytes per active call. Rust allocates
its bracket rows only for openers. Compare a K owner with sparse
pages and a compact ordinal buffer before adoption. A typed loan
of a contiguous scalar field inside a record slice would avoid the
projection and reduce this cost. See the columns reproducer and
the existing loan proposal. The local branch keeps Rust for all
public operations. The earlier flow timings are in flow-baseline.json.

## Preparation experiment

K computes the paragraph cuts, prefix and edge widths, two trim
recurrences, trailing place scan decisions, intrinsic filters and the
clamped byte sum. The Rust oracle verifies the union of mandatory
breaks and bidi paragraph separators over every valid scalar. Native
code dispatches one call per scalar inside the original work chunks.
This keeps the charge trace and adds ABI traffic. One floating point
expression uses previous plus left plus right. Another uses the sum of
the edges first. The K replay compares their bits including signed
zeros. Regrouping the first expression failed a cancellation case.

The first sample reported “SURVIVED prepared.lsrk:31” when replacing
the hanging-space guard by false. Adding a space just before a place
for each white-space mode made the Rust result distinguish this
change. The new sample rejects all ten faults. The preparation
adapter still holds the scratch prefix row on the stack and asks the
host to lend every column. It preserves the original Vec capacities.
A K owner should accept a block of cell metadata and advance the four
columns before yielding. This could remove the per-cell call overhead
and keep each chunk short without changing floating point order.

## Paint experiment

Each line-end walk now keeps its fit, place, pending hyphen, whitespace
and phase cursors in a ten-word K state. The adapter lends cells as
requested and preserves the test-only read and whole-walk counters.
The replay checks final indices and reads in each phase, including a
soft hyphen before paint positions. Piece decoration and fragment
continuity, extent inclusion and growth, the font strut, justification
eligibility and logical glyph advance use separate K calls. Glyphs
are projected to pairs of cluster and f32 bits. The Rust fast path can
read the original records in place. This is an allocation disadvantage
of eight temporary bytes per glyph in the largest slice plus Vec state.

The shared integral.lsrk and its license come unchanged from base
snapshot 005. The private recorder initially failed with E0433 on
libm::floor because libm is conditional on exact_core_no_std. Only
the recording copy adds a locked dev dependency on the same 0.2.16
crate. K matches its bits for 90 extents. Host floor changed zero
outputs, with zero maximum ULP difference. All other floating point
comparisons in this group use the original operation order and bits.

The first replay let the direction mutation pass. Three advances
of 1e20, -1e20 and 1 across several cluster arrangements expose the
difference. The first phase mutation also timed out at 45 seconds.
The replay now enforces the linear step bound as well as the number
of yields. The sampled rerun rejects 24 of 25 changes. The remaining
equality assignment is documented in paint/mutation-survivors.tsv.

## Line selection experiment

K computes tab advance in 1/64-pixel units, settled and discretionary
offers, candidate actions, admission to the balance search and the
validation of its answer. Hyphen visibility and decoration use lu_fits
from the pinned layout unit port. Tests enumerate 6,820 short lists,
counts and end limits, plus sixteen admission cases. Replaying 336
tab inputs against the no_std fmod path agreed bit for bit. The std
rem_euclid path changed zero answers, maximum zero ULP. This includes
negative positions and saturation beyond each LayoutUnit boundary.
The shared remainder.lsrk comes from snapshot 005. The recording
workspace adds libm 0.2.16 as a test dependency only.

The first verification reported one counterexample in the private
base_m_mod helper. The same result occurs with remainder.lsrk alone.
Both public callers return before the modulo for zero divisors and
pass the constant precision 52 or 23. The assembler now declares
that domain on the helper in memory. The shared file and arithmetic
are unchanged. Selection runs all three arms with the unmodified
source first and again with the domain contract. The integrated
program and Wasm use the contracted version. A separate contract
declaration at the import site could remove this assembly step.

The host retains the selector callback, its pending paint job, the
prefix arrays and the chosen Vec. The K validation adapter projects
one u64 per chosen end. A K-owned candidate table could remove this
copy and let a pending selector hold indices across charge boundaries.

## Compiler and runtime checks

The compiler changed from 378c10b8 to 2f0700f0 during the combined
prepare and paint checks. Both hit the compiler_pin assertion. The
former had completed the three release tests. Neither run supplies
new evidence. The new compiler imports plain record arguments and
accepts explicit targets in the sibling build. The layout, result,
mutable loan and owner probes record each actual outcome separately.

The generated engine binding now records the first successful native
return at each entry during integration only. Removing every event
for one required entry must invalidate the trace even with matching
Rust results. This negative control detects a path that always falls
back to the stock answer. It is an entry-level check. It cannot
detect skipping just one of many calls to the same function. Timed
binaries have no event writes or counters.

The first combined native call audit refused six missing entries.
The stock suites never reached te_bit_safe, te_flow_styles_valid,
te_grapheme_advance, te_grapheme_new, te_mandatory or te_parts_take.
A supplemental comparison after the unchanged suites now exercises
all six. The two 292-value traces matched and all 87 required entries
through selection had at least one successful K return. These calls
are counted separately from the crate's own tests.

## Walking and exact widths

An eight-word K job owns every probe of the tight-width search.
Rust lends the requested measurements. The replay compares all 1,313
requested widths across 384 jobs. It checks 240 publications and
144 TightWidthNeedsShaper results. There are 84 regular and emergency
candidate traces and 616 prefix rounding cases. For those scaled
values host round and libm 0.2.16 agreed with zero ULP difference.
K uses the shared round and absolute value operations. The same
prepared inputs still feed the host paint fallback.

The first precision mutant survived since the nonpositive step cases
had no interval to narrow. Adding widths of 8,192 raw units with
steps 0 and -1 exposed the difference. Testing exactly 1e-7 from
an offer and 1e-7/64 from zero also rejected the sampled comparison
mutation. The remaining phase change writes the existing lower bound
on rejection. See walk/mutation-survivors.tsv.

Five layout files changed upstream. The next join uses the unchanged
unit library, arithmetic, core marks, graph drain and shape paragraph
from 9a723f226. The integrated benchmark now separates bidi resolution,
itemization, preparation, painting a prepared paragraph, minimum
content selection and glyphless walking. Each has its own caller and
includes lower-level K work it invokes. They overlap and their deltas
cannot be summed.

## Editing experiment

The splice first searches the contiguous marker run at the insertion
point. A strictly larger nesting depth wins, preserving the earliest
equal depth. It then emits the left and right passes around the
inherited insertion. Output marker handles index the old source.
The adapter projects the new owner only after success. Two passes
cost more reads but keep marker order stable without relocating
payloads. The input costs 32 bytes per piece, the output reserves
64 per piece plus one 32-byte insertion. Rust can reuse its original
markers. A future K owner should retain the handles and allocate
typed marker rows once for the life of the editable paragraph.

K also clips window ranges, rejects stale epochs before checking the
receipt byte boundaries, handles signed shift overflow and grows the
reflow window. The 2,033 recordings cover 365 splice and clip cases
and 1,668 admission, offset and convergence cases. The initial six
failed batches came from growing the window before computing its
initial lookahead in the replay. After correcting that ordering both
standalone bindings matched every row. All ten sampled changes were
refused. The host still owns the cache and final splice of lines.

The caller benchmark includes 32 edits of a two-style paragraph,
cycling among appends, replacements, deletions and prefix changes.
The output comparison includes the text, epoch and every line of
the final paragraph. Only the combined measurement can quantify
the effect of reusing the prepared artifacts across these edits.

## Integrated costs after editing

[observed] The [26 workloads](pre-seams-bench.json) use 21 timed triples each
and a separate 21 allocation triples each. For the public comparisons
the reference is the unmodified release crate and the alternative
is the same caller linked with the experimental K bodies. They use
the same shaper, inputs, schedules and result type. Rust uses the
pinned release profile and thin LTO. Native K uses the release Lean
build and Clang at O3 with floating contraction disabled. No call
recorders or negative tests run in these binaries.

The two scan writers also have a Rust comparison with matched buffers.
The allocated rows use each implementation's own storage strategy and
include the public conversion. The second Rust run measures variability
on this shared arm64 host. One-minute load averages were 128.48 and
108.24 at the ends of the run. Other validation builds overlapped.
These samples cannot isolate the cost of generated code from ABI calls,
allocation, projection and remaining Rust work.

Each duration is the median nanoseconds for the batch in
[bench.rs](oracle/bench.rs) or [layout_bench.rs](oracle/layout_bench.rs).
The percentages are the 5th, 11th and 17th ordered changes relative to
the first Rust measurement within each triple. Negative means faster.
The interval estimates uncertainty about the median assuming independent
pairs. Host load can correlate trials. Peaks are maximum live requested
heap bytes above the pre-call level from the separate metered builds.
They exclude resident code, stacks, inputs and allocator overhead.

| Workload | Rust ns | K path ns | K change (%) | Rust control (%) | Rust bytes | K path bytes |
|---|---:|---:|---:|---:|---:|---:|
| `parts_schedule` | 546,042 | 2,392,000 | +297.13 / +338.67 / +440.16 | -11.29 / +0.15 / +15.79 | 0 | 0 |
| `parts_into` | 620,791 | 1,255,958 | +91.94 / +96.75 / +105.41 | -2.49 / -0.79 / +0.17 | 3,168 | 3,192 |
| `parts_allocated` | 659,917 | 1,232,625 | +66.58 / +80.63 / +87.28 | -3.33 / +0.00 / +1.37 | 5,220 | 5,244 |
| `retire_decision` | 394,042 | 565,458 | +42.70 / +43.80 / +47.29 | -0.16 / +0.18 / +0.87 | 0 | 0 |
| `corpus_line_scan` | 4,086,250 | 5,326,709 | +7.17 / +30.40 / +32.26 | -17.13 / +1.45 / +35.76 | 0 | 0 |
| `corpus_line_allocated` | 3,858,542 | 5,490,833 | +16.67 / +20.65 / +39.13 | -0.49 / +4.78 / +28.83 | 149,376 | 9,608 |
| `corpus_scan` | 3,190,000 | 4,191,042 | +31.22 / +33.77 / +38.25 | -0.51 / +0.00 / +0.46 | 0 | 0 |
| `corpus_allocated` | 3,426,625 | 4,511,417 | +29.84 / +33.55 / +102.47 | -0.37 / +0.88 / +29.73 | 24,576 | 20,680 |
| `ascii_line_scan` | 36,018,250 | 68,116,417 | +83.11 / +90.56 / +106.64 | -3.78 / +0.64 / +8.05 | 0 | 0 |
| `ascii_line_allocated` | 38,170,958 | 72,736,208 | +74.67 / +93.68 / +104.70 | -3.89 / +2.78 / +10.07 | 4,368 | 1,176 |
| `ascii_scan` | 1,989,125 | 2,901,000 | +32.89 / +46.11 / +69.76 | -16.69 / -0.12 / +19.88 | 0 | 0 |
| `ascii_allocated` | 780,417 | 17,289,375 | +2025.46 / +2154.05 / +2829.34 | -0.86 / +2.26 / +33.81 | 2,064 | 5,272 |
| `layout` | 9,773,500 | 15,663,959 | +22.40 / +61.54 / +111.46 | -16.45 / -0.72 / +31.55 | 292,348 | 317,644 |
| `cancel_2048` | 105,833 | 216,542 | +53.37 / +104.00 / +132.47 | -12.83 / -0.23 / +15.30 | 179,276 | 180,612 |
| `cancel_8192` | 395,166 | 829,875 | +56.34 / +95.63 / +143.51 | -7.32 / +4.56 / +17.63 | 696,020 | 697,332 |
| `cancel_65536` | 3,063,209 | 6,538,833 | +36.53 / +112.08 / +189.36 | -22.44 / +5.01 / +27.32 | 5,518,292 | 5,519,604 |
| `phase_one` | 1,292,208 | 2,187,041 | +65.42 / +70.43 / +111.00 | -2.56 / +20.54 / +28.69 | 67,552 | 73,864 |
| `normal_cow` | 551,709 | 3,776,333 | +543.78 / +584.41 / +683.70 | -1.43 / +1.35 / +9.72 | 6,274 | 6,274 |
| `collect_items` | 482,292 | 1,324,042 | +168.83 / +177.97 / +272.54 | -1.64 / +14.89 / +28.14 | 19,115 | 19,139 |
| `bidi` | 5,809,042 | 8,206,500 | -20.29 / +54.74 / +86.82 | -42.30 / -0.78 / +29.68 | 208,036 | 225,096 |
| `itemize` | 9,241,917 | 14,887,792 | +21.42 / +70.76 / +122.89 | -19.29 / +4.27 / +37.68 | 24,213 | 48,380 |
| `prepare` | 33,973,834 | 60,350,917 | +41.42 / +78.57 / +118.31 | -24.05 / +1.00 / +25.49 | 289,692 | 317,644 |
| `paint_lines` | 6,045,667 | 8,948,916 | +9.76 / +48.08 / +136.49 | -27.07 / +2.91 / +38.26 | 157,280 | 157,330 |
| `min_content` | 7,656,209 | 30,241,167 | +256.96 / +290.25 / +440.84 | -15.25 / +3.83 / +26.86 | 3,714 | 3,714 |
| `walk` | 3,907,834 | 7,286,792 | +62.09 / +94.18 / +155.71 | -6.61 / -0.40 / +14.95 | 7,912 | 7,998 |
| `edit_32` | 948,666 | 1,748,166 | +39.45 / +83.36 / +138.13 | -4.80 / +0.69 / +30.79 | 53,966 | 57,414 |

The layout trial covers preparation and line output for 271 paragraphs
at width 320. All 2,194 formatted lines matched the earlier scan run
byte for byte. The separate flow and detail files matched too. Each
section batch runs four passes. For example, edit_32 includes four
paragraph constructions and four series of 32 edits. Its allocation
trial runs one series. The section callers overlap. Adding their times
would double count substantial work.

[inferred] Keep Rust for every measured path. The median paired cost
is higher for all 26. The bidi interval crosses zero and its control
is noisy. The line writer and some paint results also overlap wide
control intervals. There is no evidence of parity. The full layout
peak grows by 25,296 bytes. In isolation, line publication reduces
the corpus peak from 149,376 to 9,608 bytes, but takes longer. The
largest relative loss is the allocated ASCII grapheme API. Its
matched-buffer counterpart also loses, by much less. That narrows
the next investigation to owner setup and conversion as well as
the scalar loop.

### Follow-up on repeated normal whitespace validation

[observed] Profiling the public call sequence in
[the adapter](flow/oracle/adapter/whitespace.rs) identifies a redundant
pass on dirty text. K validates and decides whether the caller needs
space. For an owned result the adapter then allocates and repeats the
same validation before writing. The first standalone profile build got
E0433, "cannot find module or crate `alloc` in this scope". Declaring
alloc in the profile driver fixed the build. An exploratory metadata
check also reproduced E0463 with a guessed deps directory. The committed
driver reads the actual Cargo artifact paths.

[The follow-up](pre-windows-cow-profile.json) compares stock, the integrated adapter,
a candidate that provides a full destination immediately and a second
stock run. Only the order of allocation changes. It calls the same
verified K body and checks the same UTF-8 result and borrowed or owned
variant. The driver alternates direction over 21 trials and repeats each
measurement with the allocation meter. All 271 decorated inputs required
a copy. All 271 same-length ASCII controls borrowed.

| Inputs | Stock ns | Integrated ns | Eager ns | Eager vs integrated (%) | Stock control (%) | Peak bytes, stock / integrated / eager |
|---|---:|---:|---:|---:|---:|---:|
| dirty | 663,458 | 3,894,750 | 3,042,542 | -30.06 / -22.44 / -3.66 | -33.71 / -10.69 / +35.75 | 6274 / 6274 / 6274 |
| clean | 474,167 | 1,319,917 | 1,331,083 | -4.94 / +4.21 / +6.00 | -25.36 / -0.09 / +5.81 | 0 / 0 / 6274 |

[inferred] Reject eager allocation. The dirty median improved by 22.44%
in the paired run. Stock variability is large, the clean interval
crosses zero and clean inputs now allocate. The candidate still takes
longer than stock on both workloads. Neither the integrated algorithm
nor its user-visible allocation behavior changed. A better experiment
would let one owner continue writing after it requests space, with
the same input loan and a checked continuation. It must retain the
invalid-suffix refusal and leave the destination unchanged on failure.

## Additional validation on 2f0700f0

[observed] The [native generator](oracle/generated.rs) used seed
1403501953. It compared [1,000,137 valid inputs and 31,378 malformed
inputs](generated.json), counting trials including repeated short
strings. The generator combines ASCII, arbitrary Unicode scalars,
bidi isolates, separators, spaces, combining marks, regional indicators,
emoji and control characters. It covers all single bytes, empty strings
and lengths around charge and index boundaries. It inserts invalid
bytes at different positions. The driver prints the first failing
input and query. These are native comparisons. They add no tests to
the three-arm or Wasm totals.

For valid strings the stock engine supplies grapheme and line offsets,
opportunities with before and after state, whitespace ownership and
bytes, styled item rows and UTF-16 offsets. The harness also compares
plain cells and index lookup with Rust character boundaries, the clean
predicate with the rule in phase_one and admission with the epoch and
str boundary checks. Rust str cannot represent malformed UTF-8.
The refusal reference there is Rust from_utf8. K must refuse the bad
input, including a malformed suffix after whitespace, and leave the
collapse destination untouched. The index and edit calls that require
a valid loan only receive valid text. The generator does not cover
arbitrary external shaping responses, unbounded texts or all possible
suspensions.

[observed] The [early-return campaign](oracle/skip.py) builds a separate
binding from the same K ABI. It discovers a test for each declared
entry during a passing run. The next process returns Fail(417) once
at that entry before native dispatch. Both the marker and a failing
test are required. Subsequent calls remain available for cleanup.
The first build failed in exact-text-typeset with E0463, "can't find
crate for `exact_text`". Adding the separate binding directory to the
transitive dependency paths fixed it. This supplements the trace
deletion experiment above. The latter simulates a fallback returning
the correct result. An explicit error probes the actual path through
the caller. Neither establishes that all individual invocations reach
K or that every output field matters.

## Author assessment and draft sub-RFCs

These are lane-local proposals under the port study. They have no
assigned central numbers. The lane's write boundary excludes the
repository LLP directory. The brief excludes reviewers and remote
commands. Astra 6.3, Fable via Claude CLI and Neon via OpenRouter
remain open. The following judgments are the author's.

### Sub-RFC A. Preserve exclusive record edits across imports

**Type** RFC · **Status** Draft · **Systems** Language, Interop
**Author** Codex · **Date** 2026-12-15

[observed] The [read](oracle/imports/argument.lsrk) call works.
The [change](oracle/imports/change.lsrk) call still reports LSR0203.
The result probe by itself lacks the Row import. In a scratch copy
of oracle/imports, prepend the first line of argument.lsrk to
result.lsrk and append the following test.

```text
@export_abi
fn test_read() -> bool:
	return demo()==3
```

With K tab indentation, `"$LASER" test result.lsrk --target=native64`
passed 1/1 on all three arms. Retain the explicit type import.
The change needed for mutable records is narrower.

[inferred] Accept the existing `change_row(edit row:)` across a
module boundary for an imported fixed-width record with the same
definition and no escaping fields. Check exclusive access through
return and preserve the callee's effects and contracts at the call
site. Reject overlapping loans and incompatible record identities.
No new surface syntax is needed. Compare emitted copies and retained
guards with the joined version on Work and the scan cursor. Test
native and Wasm results, charged yields, refused edits and aliases.
Keep the joined build until those comparisons agree. There is no
evidence that splitting a translation unit alone will save time.

### Sub-RFC B. Borrow a checked writable prefix

**Type** RFC · **Status** Draft · **Systems** Language, Ownership
**Author** Codex · **Date** 2026-12-15

[observed] The [prefix call](oracle/limits/writable.lsrk) gives
LSR0105. Passing dst in full checked successfully but exposes the
unused tail. Changing only Slice to SlabView in
[columns](oracle/limits/columns.lsrk) checked and built with the
native ABI. Its generated C type holds a const pointer and u32
length. This already handles read-only rows with a matching layout.

[inferred] For a writable loan, allow a checked prefix expression in
an edit argument to reborrow just that range for the duration of the
call. Preserve the range check, exclude all simultaneous mutable access
through the parent, and forbid saving the loan. Retain read-only take
in other contexts. Test empty, exact and excessive lengths, a competing
borrow, a failed callback and a sentinel just outside the prefix.
Compare index writes, copy traffic and live storage with today's
whole-buffer and count convention before adopting new syntax. Prefer
a library operation if the checker can already express the same loan.

### Sub-RFC C. Carry private arithmetic obligations across a join

**Type** RFC · **Status** Draft · **Systems** Verification, Modules
**Author** Codex · **Date** 2026-12-15

[observed] Selection needs a restricted private helper domain. The
[assembler](oracle/assemble.py) currently adds that precondition
in memory. The unmodified vendor verification and the differential
checks are described above.

[inferred] Allow a module-local proof of a private function's input
domain derived from every caller. Require a closed call graph, reject
an escaping function or unresolved edge and invalidate the proof
whenever a caller or imported body changes. Never accept an unproved
assumption from the importer. Test with the guarded fmod callers, then
add a direct zero-divisor call and require rejection. Compare surviving
integer checks and release timings on the tab workload. Prefer a
contract in the shared source if its owner can supply one. There is
no need to extend the language for this example alone.

### Keep the current lifetime rules

[inferred] The retained loan diagnostic prevents a suspended consumer
from reading a reclaimed string or glyph run. Use owned row handles
and explicit request and reply jobs. Test refusal, stale completions
and drop ordering before measuring whether batching avoids the current
per-cell adapter costs. Function pointers with arbitrary effects or
long-lived borrowed fields would undermine the present guarantees.
The main remaining design work is ownership of the typed producer
and consumer together.

## Joint verification after editing

[observed] On K 2f0700f0 and Rust 1.100.1, the 39 vector streams
retained their hashes across the individual and combined checks.
There were 18,106 recorded rows, 415 passing tests per native arm
(optimized, ASan/UBSan and Pilot), 192 Wasm tests and 256 rejected
seeded changes. The independent mutation sample here means a
separate run of kmutate by the lead. It rejected 193 of 197 changes.
Four survived. See [core and flow](mutation-survivors.tsv),
[paint](paint/mutation-survivors.tsv) and [walk](walk/mutation-survivors.tsv)
for the arguments that they are equivalent. No reviewer confirmed them.

The joint build had 1,251 symbols, 1,191 Lean-approved sites, 808
residual checks and zero counterexamples. The original unrestricted
vendor helper had one counterexample. The joined program adds the
private caller domain in memory. The compiler changed during two
earlier combined runs. Both stopped at the pin assertion. All groups
then passed together on the current pin. See the
[compiler history](research.md#compiler-and-runtime-checks).

Stock and integrated builds each passed 81 default engine tests,
three release-only engine cases, three balance tests and 12 typeset
tests. Four full Unicode cases need external files. The native binding
logged all 96 required entries. The extra 292-value comparison is
separate from the unchanged suites. The [forced skips](skips.json)
failed 96 targeted runs, including 6 using the supplemental probe.
The [native generator](generated.json) matched 1,000,137 valid inputs
and checked 31,378 malformed inputs. Those trials do not raise a rung.

[observed] The generated binding for both begin and advance has an
i32 length guard. A [minimal owner](oracle/limits/length.lsrk)
produces the same check. I revised the two scan rows from complete
to partial. This finding comes from the emitted code. The tests did
not allocate a multi-gigabyte paragraph. The portable u32 count and
the native owner check both need attention before a Rust usize API
can be replaced. The [blocker](BLOCKERS.md#native-text-loan-bound)
gives the exact guard and a small reproducer.

[inferred] The next experiment should preserve the owner checks and
carry a 64-bit source origin between chunks. Stress boundary histories,
poll charges, late invalid input, cancellation and rollback before
timing it. No change to the language is needed to try that protocol.

## Update 6. Flow cells and paint ends

[observed] The flow cell seam was the largest at 10,130 lines.
Those are dependent files, with overlap across seams. Only the
337-line ends module is the first adoption target. The paint group
had no separate lane. The new shared slot adds a checked position to
the compact cell. The K cursor requests a cell and, when needed, a
trim table lookup. It preserves original fit, hyphen, position and
charge across polls. Rust converts the requested row and provides
the existing PreparedRef lookup. No paragraph-wide copy occurs per
poll. Published phase and optional hyphen are projected into PaintJob.
Storage for the input Flow and its typed payloads still belongs to
the flow group.

Predeclared comparison on 335a4d45. Repeat the existing 26 workloads,
including layout and paint_lines. Add four paint passes over the
same prepared paragraph with 512 interleaved spaces and out-of-flow
boxes, from the unchanged worst-case test. Compare the complete
line dump before timing. Keep the same 21 alternating triples, meter
and decision rule. The targeted case includes public layout and line
emission. It cannot isolate native call overhead.

[observed] The original shared build rejected mixed shift and equality
precedence with LSR0010. Parenthesizing the shifts fixed it. The engine
Wasm build then refused "Wasm Arena, Pool and Handle values must stay
inside a call". Borrowing functions stay public to siblings and private
inside the flattened program. The first sibling verification said
"could not prove imported te_slots_at requires at call site". The test
now checks the actual length after the borrowed appends before each
lookup. All checks on the shared module then passed on both targets.
The unmodified paint suite passed with the typed cursor. Returning
before te_end_tick and replacing a successful charged step with zero
each independently failed the original paint-bound assertion.

[observed] [Raw paired results](seams-bench.json) on the shared machine
(load averages 117.83 and 86.79 at the ends) retained the full
2,194-line layout dump. Stock Rust and the K adapter also matched on
the additional prepared end-walk output.

| Trial | Rust ns | K path ns | Paired change, 5th / median / 17th (%) | Control median (%) | Peak requested bytes, Rust / K |
|---|---:|---:|---:|---:|---:|
| 512 places | 104,417 | 166,958 | 4.77 / 61.30 / 122.22 | -0.84 | 145,888 / 145,888 |
| Paint | 7,558,542 | 10,108,625 | 33.17 / 53.62 / 70.56 | -10.68 | 157,280 / 157,330 |
| Full layout | 11,653,125 | 18,932,500 | 49.54 / 69.09 / 91.79 | 2.58 | 292,348 / 317,644 |

[inferred] Keep shipping Rust. Per-read requests mean several calls
per charged step. Replacing the Rust projection with a K-held flow
would let a single call run to its budget. Keep the unchanged
per-poll read assertion as the guard against batching too far.
No new language feature is needed for the current cell loan.

[observed] Update 6 checks the shared cell module and the edited
paint file with eight sampled mutations each. All 16 were rejected.
The earlier paint survivor belongs to the earlier file only. The
unchanged files retain their earlier samples and compiler history.

## Shared storage and callbacks on 335a4d45

[observed] The ranking counts 29 distinct files and 14,737 lines once
across all dependencies. Summing across interfaces would count some
callers many times. The paint end walk is the only new ownership
promotion. The import tests exercise the remaining interfaces before
their callers migrate. A passing import test cannot show what a Rust
caller did with an answer. [The run history](shared/checks.tsv) records
the committed steps. [Stable exports](EXPORTS.md) fix each public layout.

| Consumer | K state or operation | Ownership check and cost to investigate |
|---|---|---|
| Flow | Source and style columns | Ordered adjacent bytes, empty source ranges, wide lookup before narrowing. Compare the extra row width with compact identity flow. |
| Bidi | Resolved rows and explicit status stack | Preserve original class, protect the base entry, close an isolate through nested overrides. Measure links on the paragraph fast path. |
| Preparation | Core loans and break table | Refuse a new loan after detach. Exactly one final release. Compare the saved lookahead IDs and binary search with the compact Rust points. |
| Shaping | Wait state and safety words | Refuse mismatched, duplicate and cancelled completion. Check truncated tails, all-safe semantics and high indices. Measure allocation for the mixed case only. |
| Itemization | Run intervals and boxes | Gaps miss, empty boxes close, overlap is refused. A caller must supply the current open parent. Keep the original parent ID across the edit. |
| Work | Poll residue and page retirement | Charge once and resume after the yield. Preserve 256-row parts, empty tails and acknowledgements by slot even for repeated IDs. |
| Paint | Line spans, phase handoff and maps | Seal the placement span before lookup. Keep glyph ownership in layout. The two digital trees consume key bits in insertion order. Measure pointer chasing against HashMap on sparse and deep lines. |
| Items | Nominal TeItem and TeAtomicCell rows | Refer directly to the original type definitions. Check the scalar, empty-inline flag and atomic range. Count any table copies before replacing the paged owner. |
| Selection | Discretionaries, search and exclusions | Preserve the terminal exception, forced prefix and exact measurement pair. Check selector ordering, pending tabs and full-width bands. Measure callback traffic with a real shaper. |
| Line breaking | Visible byte map and CJ policy | Reject an interior segmentation offset. Test both strict modes. Retain the original byte for each kept cell. Measure projection on omitted places. |
| Editing | Cache keys and source pieces | Use exact canonical equivalence classes for restart state. An epoch mismatch prevents reuse. Test the first deepest cut, including a closing edge. Check retention through rollback before replacing Rc. |
| Walking | Range visitor | Publish once and keep the first inexact observation. Keep layout's arithmetic for height. Compare callback and metrics-only paths. |
| Scan | Immutable UTF-8 snapshot | Check epoch, length and bytes on renewal. The snapshot costs a full copy and renewal costs a full scan. Do not put this in a per-cell poll. |

[inferred] A producer can replace an allocation only after its staged
caller demonstrates a release and a refused or cancelled operation.
The external protocols still need the owning crate. Per-invocation K
arenas do not hold host objects between Wasm calls. The map keys,
shape replies and core IDs refer to owner tables. Reusing IDs without
retaining the matching table would invalidate those protocols.
No speed or memory claim applies to an unpublished caller path.

### Sub-RFC D. Propagate a field guard through a sibling call

**Type** RFC · **Status** Draft · **Systems** Verification, Modules
**Author** Codex · **Date** 2026-12-15

[observed] The mutable import in [change.lsrk](oracle/imports/change.lsrk)
now checks on native64 and wasm32. Update 6 supplies the record edit in
sub-RFC A. Explicitly importing TeEndCursor from its defining sibling
also resolved LSR0203 in the paint handoff test. The smaller [field
guard example](BLOCKERS.md#friction) still reports a counterexample.
A fresh Counter, guarded immediately before charge, should satisfy
the upper bound on its steps.

[inferred] Use the proof of a dominating check of a scalar projection
at the entry to a borrowed call. Invalidate it on a write through any
possible alias or a call with unknown effects. Keep the runtime guard
when there is no proof. Test the direct example and a variant that
stores 256 before the call. The first should lose the redundant check.
The second must fail before editing. Compare emitted checks and
runtime cost with an equivalent Rust precondition. For the current
Work implementation u8 already represents the entire valid domain.

### Failed attempts and follow-up checks

[observed] Two faults on lines 15 and 28 of prepared_refs.lsrk first
reported `timeout` at 90 seconds. Both use a disjunction or conjunction.
The identical seed with a 420-second limit refused all five. The
unchanged test alone took 155 seconds on the retry. The original
timeout supplies no evidence of refusal.

The first mutation sample found the following gaps. Keep the original
tests and add the distinguishing cases before repeating the sample.

| Module | Change accepted initially | Additional case |
|---|---|---|
| breaks | Disable the u32 byte bound | Submit 2^32 to an empty table so ordering cannot reject the wrapped byte. |
| item_rows | Refuse flag 1 | Insert an empty inline with that legal flag. |
| balance_poll | Permit equal endpoints in the precondition | Reject empty or reversed requests in the operation before attaching a pending job. The forced-prefix contract stays in place. |
| alignment_map | Allow a lookup at the length | Query an uninitialized group table. |
| piece_map | Allow descent to the length | Present a child link equal to the arena length. Check rejection without growth. |

[observed] The repeated [copy profile](pre-windows-cow-profile.json) compared 271
dirty and 271 clean cases. Eager allocation reduced median time against
the K path by 27.56% on dirty input and increased it by 4.13% on clean
input. The clean peak rose from zero to 6,274 requested bytes. Both
K variants were slower than stock Rust. Keep the lazy path for these
experiments. The laboratory was shared and the control timings vary.
The next integrated trial should hold layout data in K for an entire
poll, then rerun the unchanged ownership checks, role-matched Rust and
the shipping path. The lane rule leaves Astra 6.3, Fable and Neon open.

## Dependency refresh after the 24 publications

[observed] Merge f7dc4617b0 brought snapshot 007 and the layout
owner's updated paragraph allocator and schema. All three base
implementations and the license still match 005, 006 and 007. The
engine carries snapshot 007 unchanged. All 35 vendored K files matched
their owners. The two changed layout files add the accepted-root record
and retain a dense allocation hint with a heap for fragmented storage.
Layout's host shaper operations remain private.

[observed] [The publication builds](shared/checks.tsv) use the sources
available at each commit. Their final entry has 1,402 symbols and
1,373 approved and 829 residual sites per target. After refreshing
dependencies the [joined build](shared/evidence.json) has 1,404 symbols,
1,389 approved and 876 residual sites per target. The native and wasm32
sibling suites each retain 25 tests. This refresh changed no engine K
implementation or sibling test. The engine samples are preserved.
The layout owner maintains its own mutations.

[observed] Repeat the original 27 workloads with the refreshed paragraph
owner. The [earlier run](seams-bench.json) and [refreshed run](pre-windows-bench.json)
agree on all stored output hashes for layout, phase one and preparation.
The output check also compares the stock and integrated 512-place lines
before timing. Load averages at the start and end of the rerun were
128.58 and 133.43.

| Trial | Rust ns | K path ns | Paired change, 5th / median / 17th (%) | Rust control median (%) | Peak requested bytes, Rust / K |
|---|---:|---:|---:|---:|---:|
| 512 places | 103,375 | 166,792 | 29.08 / 60.70 / 66.07 | 0.44 | 145,888 / 145,888 |
| Paint | 6,241,000 | 9,413,583 | 4.59 / 52.29 / 168.80 | -2.84 | 157,280 / 157,330 |
| Full layout | 11,137,875 | 15,679,750 | -24.91 / 52.27 / 117.61 | -13.72 | 292,348 / 317,644 |

[inferred] Noise spans both directions for the full layout and the
control. The extra 25,296 requested bytes persist. The focused result
still shows a time regression, even with equal peaks. There is no
evidence for adopting the port or attributing a speed improvement to
the refreshed allocator.

## Update 7. Native text windows and page transfers

[observed] The old owner accepted one immutable loan and retained
the complete answer before readout. Its binding refuses more than
i32::MAX bytes. A plain slice also has a finite length field. Passing
a usize in place of the cursor alone would still leave a narrow loan
and a narrow buffer holding eight words per opportunity.

[decision] Keep the immutable str alive at the Rust interface and
lend K up to 4,096 bytes from its requested position. Carry absolute
positions in u64. The [K scanner](core/windows.lsrk) owns the
classification pass, scalar cursor, pending work, lookahead, strictness
requests, completion and output counts. It stops before a scalar
that might cross a nonterminal window. Each renewal starts at the
first unconsumed byte. This can repeat at most three undecoded bytes
per renewal. When ASCII preflight spans loans, K requests an explicit
rewind. Work starts after the classification decision. A CR on the
last byte of a chunk suppresses the following LF exactly once.

The token queue keeps two successors and an open last token. A mark
or joiner can change the open token. Each new base closes one token.
At end of input each pass consumes one slot, so three passes suffice.
A CSS strictness response after a suspension reuses the paid scalar.
The adapter lends space for 264 words. It moves complete rows directly
to the return Vec. The only staged result is private to that call.
The [old session](core/scan_owner.lsrk) remains useful as an independent
check of rollback and explicit release. The published immutable-copy
interface remains useful for bounded sources that lack a stable borrow.

[observed] The [repacked vectors](window-replay.json) reuse the
recorded Rust answers without computing a boundary in the harness.
The 1,611 source cases produce 2,479 executions, including 868 extra
line-offset projections for initially empty histories. Every batch runs
on optimized native, ASan/UBSan, Pilot and wasm32. The simulator uses
97 input bytes and 64 output words. The [generator](generated.json)
varies loans from 4 to 20 bytes and fits one opportunity per output
loan. Line scans use a virtual origin of 4,294,967,295. The generated
valid cases cover grapheme offsets, line offsets and history rows.
The CSS comparisons use the recorded token traces. All four modes
reject malformed data. This checks the arithmetic at large positions
without proving the cost of allocating a multi-gigabyte result.

[decision] In [work](core/work.lsrk), keep the number of pages
remaining and the partially paid cost of the next transfer in K.
At a checkpoint the charged prefix survives, even when the final
charge itself crosses 256. The next call can grant a transfer with
zero further charge. Gather includes the tail and discard leaves it
for the normal Rust drop. K reduces the wide chunk charge by 256
before adding the residue. The older count and index representation
for generic Parts still has u32 limits. Only the producer can supply
the typed payloads and destructors needed to remove the Rust pages.

### Failed and inconclusive checks on 3214567e

[observed] The first short-output test tried to take a mutable prefix
and failed with LSR0105. The [working test](oracle/windows.lsrk)
uses an independently sized array. The first word mask needed explicit
parentheses and the binding name out was reserved. The first manual
negative build refreshed the Rust binding but linked a stale scratch
archive. The linker reported an undefined _laser_te_work_due_wide.
Recompiling generated_abi/engine.c and rebuilding libgenerated.a
together with the bindings fixed that build.

A forced scheduled visit survived the initial one-charge unscheduled
case. Charging a full 256 units while disabled exposes the fault.
All 16 sampled work changes then failed. One change to the empty
second-slot predicate made an unbounded drain spin in native code.
That campaign was interrupted and contributes no refusals. The
production drain now has an explicit bound of three iterations.
A subsequent sample missed a truncated ASCII preflight. A four-byte
ASCII prefix and a four-byte non-ASCII suffix exercise the rewind
and checkpoint order. The remaining postcondition changes are
explained in [the survivor ledger](mutation-survivors.tsv).

### Sub-RFC E. Publish a checked initialized prefix

[proposal] Allow an ABI output loan with an initially empty initialized
prefix and a monotonically increasing published length. A write can
extend the prefix only by one complete element or a verified contiguous
range. The return path supplies the length of that prefix. A host
Vec can then expose exactly the rows initialized by K. Scope this
first to plain numeric elements without destructors. Preserve the
exclusive loan until return. On a trap or a cancelled operation,
expose zero additional rows. Never retain a pointer in a suspended job.

[experiment] Compare the current checked staging copy with a compiler
generated, direct-to-spare-capacity binding. Measure cells copied,
peak live bytes and the same paired times. Require identical offsets,
callback order, pauses and release counts. Exercise zero capacity,
interrupted publication, a failed final row, and reuse of an old
length after cancellation. A hand-written unsafe adapter would defeat
the ownership test. Keep the existing portable path until those
obligations can be checked.

[scope] This is the lane author's assessment. The brief prohibits
agents and reviewers. The Astra 6.3, Fable and Neon seats remain open.

### Integrated profiling and repeat

[observed] The [original owner](pre-windows-bench.json) requested
5,272 bytes for the short ASCII grapheme trial. The [first bounded
version](first-windows-bench.json) requested 6,144 and took 9,288,750 ns
at the median for 12,000 calls. The fixed 256-word output missed the
last offset of the 257-byte CRLF input. The Vec grew again for that
offset. Reserving once after ASCII classification, lending 264 words
and grouping CR-free bytes by eight reduced the peak to 2,064 bytes,
equal to shipping Rust. The [first repeat](ascii-bench.json) measured
2,702,250 ns. The [final repeat](pre-inline-bench.json) includes the bounded drain
and page visit changes. Phase one, preparation and all 2,194 lines of
layout retain the same output digests in all four runs.

The following rows each use 21 alternating Rust, K and Rust control
samples after warm-up. Ordered changes 5, 11 and 17 describe paired
uncertainty. The allocation build runs separately. Peaks measure
requested heap bytes and exclude stack pages, code and Unicode tables.
The scan rows compare checked destination slices with an equivalent
Rust loop. The allocated rows compare public Vec results with shipping
Rust. The latter include native dispatch and row conversion. The
line-scan Rust reference keeps sliding lookahead. Shipping Rust creates
the full token and opportunity vectors. The integrated trials retain
the same remaining Rust components on both sides.

| Workload | Rust median ns | K path median ns | Paired changes (%) | Control median (%) | Peak bytes Rust / K |
|---|---:|---:|---:|---:|---:|
| `parts_schedule` | 545,875 | 2,500,542 | +299.14 / +337.34 / +794.90 | -0.22 | 0 / 0 |
| `parts_allocated` | 618,750 | 1,216,792 | +75.57 / +96.23 / +97.79 | -0.10 | 5,220 / 5,244 |
| `ascii_scan` | 2,009,625 | 3,868,875 | -20.36 / +45.51 / +211.32 | +35.31 | 0 / 0 |
| `ascii_allocated` | 775,292 | 2,830,541 | +243.28 / +269.64 / +1030.48 | +3.70 | 2,064 / 2,064 |
| `ascii_line_scan` | 61,128,417 | 122,831,750 | +33.90 / +91.99 / +169.97 | -9.70 | 0 / 0 |
| `ascii_line_allocated` | 63,257,042 | 107,879,625 | +34.14 / +54.32 / +128.10 | -9.89 | 4,368 / 32 |
| `corpus_scan` | 3,212,791 | 4,238,958 | -5.39 / +32.14 / +34.43 | +0.57 | 0 / 0 |
| `corpus_allocated` | 3,427,333 | 3,512,959 | +0.18 / +2.34 / +3.26 | +0.08 | 24,576 / 25,344 |
| `corpus_line_scan` | 4,008,208 | 5,362,625 | +31.61 / +33.15 / +154.92 | -1.38 | 0 / 0 |
| `corpus_line_allocated` | 4,782,916 | 5,328,250 | -4.86 / +3.22 / +89.82 | +1.13 | 149,376 / 12,672 |
| `paint_512_places` | 102,583 | 166,416 | +59.52 / +62.40 / +120.80 | +0.12 | 145,888 / 145,888 |
| `paint_lines` | 7,023,167 | 9,347,792 | +24.13 / +56.49 / +109.18 | -17.12 | 157,280 / 157,330 |
| `layout` | 11,112,042 | 16,852,208 | +5.51 / +47.72 / +202.69 | -10.29 | 292,348 / 323,220 |

[inferred] The lower ASCII allocation cost removes one growth step.
The mixed grapheme peak increased by 768 bytes. The K line path uses
less temporary heap than shipping Rust, but equivalent Rust with a
sliding window remains faster at the median. The corpus comparison
cannot establish parity. The final layout peak is 30,872 bytes higher.
A separate [copy profile](pre-inline-cow-profile.json) measured no allocation
for clean borrowed text and 6,274 bytes with an eager copy. On dirty
text both allocate 6,274 bytes. Keep the borrowing contract. The wide
control ranges and regressions rule out adoption. Keep shipping Rust.

### Verification on the final graph

[observed] The [integrated program](evidence.json) has 998 approved
sites and 728 residual checks on each target. The [joined graph](shared/evidence.json)
has 1,444 approved and 934 residual per target. The previous joined
counts were 1,389 and 876. Both increased as the graph grew.
The shared sibling suite retains 43 approved sites and no residual
checks. No previously recorded approval count fell.

The [default and release suites](evidence.json) matched in all 99
executed cases per implementation. The supplemental observer matched
292 values. The [fault build](skips.json) refused each of 104 early
returns and detected four corrupted results after successful dispatch.
Both implementations of the scan protocol passed eight cancellation
cases. The window harness counted live Rust rows at cancellation and
after releasing the private result. The prior session also exercised
rollback and recreation of an empty owner.

[scope] The root rerun uses scratch copies of each open group. The
separate [group record](group-lean.json) keeps current verification
counts without overwriting the records each group owns. Flow was
repeated against the final core/work.lsrk after the integrated run.
Its 762 input vectors, digests, 223 tests per arm, 33 Wasm tests and
65 targeted refusals matched. The separate paragraph owner now has
285 approved and 202 residual checks, matching the integrated build.
The timed
repository gate expired twice at the reference check. Its four
components passed separately. The [blocker log](BLOCKERS.md#repository-gate-on-3214567e)
preserves the wrapper failures.

## Inline collection on 3214567e

[scope] The lead took flow in 5391afdfd3 after checking the integration
branch for another writer. Five groups depend on flow directly. Its
previously published paths and all 78 shared layouts stay fixed. The
[transport exercise](oracle/row_probe.py) verified 380 fields. Each
record crossed a sibling call as an argument, an editable argument, a
return value and an editable pair of rows. Both targets approved all
838 sites in those tests. The public scalar fields work with explicit
imports of every named result and nested type. See the [minimal cases](BLOCKERS.md#record-imports-on-3214567e)
for sums, transitive names, owner returns and mutable windows.

[observed] K matches an inline close by index and generation, removes
the matching open and any intervening unmatched opens,
and inserts an empty position only for an immediately adjacent match.
Decoration propagates from the enclosing box. The caller lends
initialized rows and keeps only the returned depth live. K asks for
space before the first write to a full stack. A negative answer never
publishes a partial row. This avoids a second mutable borrow of
the active prefix. The public Rust API still owns the allocation,
contiguous clones, payloads and layout release handles.

The [Rust observer](oracle/inline.rs) compared 3,120 operations in
96 separate sequences against the unmodified collector. The K fixtures
also check invalid kinds, invalid depth, short storage, unmatched closes
and a position above the u32 range. All five targeted changes and all
12 sampled changes to the new file were refused. The observation
includes reused node indices, duplicate opens, closes that skip inner
boxes and a decorated ancestor. The separate public check clones a live
stack and reuses its slots across six generations.

### Matched stack and shipping collector

[method] The [shared workload](oracle/inline_bench.rs) repeats 32
nested boxes 64 times. Each block closes in reverse order. Indices
repeat at four generations. Both bounded loops take identical numeric
rows, track a 64-bit position and compare all 4,096 answers. The
[optimized Rust loop](oracle/inline_stack.rs) uses checked inputs and
the same encoded result. Each timed sample repeats it 128 times.
Rows and output space are preallocated for both. The [shipping
comparison](oracle/layout_bench.rs) instead constructs Items with
the real layout values and compares all 4,160 emitted items. Timing
includes four constructions and drops. The separate heap run measures
one construction. The full layout comparison also checks every output
line. All 29 workloads have 21 alternating paired measurements and a
second Rust observation. The bounds below use ordered pairs 5 and 17.

[observed] The first adapter used the active depth as the length of
each loan. Closing a box discarded the initialized suffix. That forced
another short loan on every open even when capacity remained. The
second adapter keeps those slots, passes the depth separately and
dispatches stack work only when K returns its edge code. It can now
reuse all 32 initialized slots for the next block. The [first run](first-inline-bench.json)
and [repeat](pre-edges-bench.json) produced identical nested item digests.

| Comparison | Rust median ns | K path median ns | Paired change | Bounds | Peak bytes Rust / K |
|---|---:|---:|---:|---|---:|
| Bounded stack, first | 884,208 | 1,734,417 | +96.63% | +95.98 to +163.19% | 0 / 0 |
| Bounded stack, repeat | 529,875 | 1,713,792 | +148.74% | +97.49 to +158.18% | 0 / 0 |
| Shipping Items, first | 109,334 | 203,334 | +85.19% | +71.90 to +88.76% | 349,184 / 350,336 |
| Shipping Items, repeat | 114,333 | 173,041 | +58.17% | +13.55 to +60.10% | 349,184 / 350,336 |
| Layout, repeat | 9,765,750 | 15,837,375 | +53.91% | +13.19 to +106.91% | 292,348 / 323,220 |

[assessment] The public item median fell. The two runs are independent
so the difference does not isolate the optimization. Equivalent Rust
can inline the loop and avoid foreign calls. Shipping Rust stores a
smaller stack row. The Rust control interval for layout was −32.98%
to +113.26%, making the size of its regression uncertain. The
[copy profile](pre-edges-cow-profile.json) also found that avoiding clean copies
saved 6,274 peak bytes while the integrated path remained slower than
Rust. There is no evidence for adoption. Keep shipping Rust.

### Sub-RFC F. Typed initialized prefixes on editable loans

[proposal] Extend the checked prefix from sub-RFC E to a borrowed row
table. The owner supplies capacity separately from initialized length.
A successful append extends the readable prefix by exactly one fully
written row. A close can only shorten it. A refusal preserves the
previous prefix. No reference can outlive the loan, and a second loan
must invalidate the first. A private typed result could distinguish
success, capacity and invalid input without packing the insertion flag
into the depth. The current code explicitly converts the nonnegative
result to u64 before shifting. Its generated ABI cannot carry a private
payload sum.

[test] Reject a read at depth, an overlapping writable loan, a partial
row returned as live, a stale generation and a live borrow across
growth. Compare an edge batch with the same error and resume order
against optimized Rust and the shipping collector. Include nonempty
boxes and unmatched closes in the timing mix before drawing a wider
conclusion. A record layout change or unchecked view would break the
existing contract. The brief excluded independent review. Astra 6.3,
Fable and Neon remain open.

### Verification and reuse on the inline graph

[observed] A pre-change snapshot completed its full run with 104
early-return controls. The first inline run reached the isolated
itemize observer and reported `AssertionError: 0` because it required
four extensions when only the itemize adapter was linked. I stopped
that run with exit 143, corrected the probe and reran the combined
check. The isolated path matched 314 values and made zero K stack
requests. The hardware and compiler were unchanged. The machine
reported a one-minute load average of 142.90 at the start of the
repeated timing run.

Each group regenerated its stock vectors in scratch. All eight
matched the hashes in their own evidence files. Compared with the
pre-change integration, flow gained six approvals and four runtime
checks on each target. The remaining groups had unchanged counts.
The [shared graph](shared/evidence.json) and the joined build
produced the same K source digest.

[method] The [targeted ledger](mutation-checks.json) records 73 core
and 202 group refusals. I obtained the original three-arm results
from completed isolated runs on this pin. The flow results came from
the new flow run. Each saved refusal binds the exact submitted K unit,
including embedded vectors, and the preceding positive suites to the
test command, verifier, vendor bytes, both pins and host. Changing
any one of those six identity fields, the positive input, the mutant
or the failure count disabled reuse. Forced refresh did too. A positive
suite always runs, as do the linked Rust and ABI fault controls. The
older kmutate samples are historical. The new [sample manifest](sample-inputs.json)
checks the 12 inline changes against the exact replay, driver, source,
vectors and recorded ledger rows.

[results] The corrected integrated run matched all 99 executed cases
and all 314 supplemental values with four stack extensions. The
fault build caught all 107 skipped entries and five corrupted results.
Changing an undecorated empty box to a decorated one failed the
original shaping-run assertion. Generated comparisons matched on
1,000,137 valid and 31,378 malformed inputs. The [report](REPORT.md)
separates the vector count, per-arm tests, Wasm tests and mutations.
The repository wrapper timed out after 60.10 seconds. Its four
component commands passed separately.

## Borrowed edge queries

[scope] The integration branch remained at aa4e82d684. Flow now
uses [a K cursor](core/edges.lsrk) for the borrowed edge range,
opening and resumption tests, decoration and text continuity. Each
query operates on one immutable borrow. The cursor requests a row
by index. It never owns a pointer to a Rust Item. The typed
public vector can change before the next call. Reusing a private
index across calls would require a new publication contract. Both
implementations assume the edge vector is ordered by byte.

[observed] The [Rust observer](oracle/edges.rs) changes the
vector between 160 searches and records the range, the order of
opening decorations, both predicates and the continuity decision.
A missing key still has a precise insertion point. Equal byte
offsets include ties at the maximum native offset. The K tests
also exercise a maximum u64 count without allocating a table
that large. A query with different styles needs no row.

The [adapter](oracle/adapter/edges.rs) supplies byte offsets
during binary search. Only phase 3 asks for an item kind and
paint flag. The initial version projected both fields on every
request. Both runs returned identical hashes for the [boxed
paragraph, nested item stream and complete layout](before-owners-bench.json).

### Cost of the borrowed view

The [query comparison](oracle/edge_bench.rs) runs 3,101 keys over
4,097 sorted rows and checks every result against Rust before
timing. Eight iterations make a timing sample. The two sides receive
the same borrowed rows and keys. Optimized Rust can reuse bounds
across all three answers. K requests three independent queries to
match the current public call pattern. The comparison includes that
difference in work. It cannot isolate the cost of the search loop
alone. The [shipping comparison](oracle/layout_bench.rs) builds and
lays out a paragraph containing 128 inline boxes. Its input is
outside the measurement. Four preparations and layouts make a
timing sample. One call supplies peak requested heap bytes.

The [first run](first-edges-bench.json) and [repeat](before-owners-bench.json)
each include 21 alternating pairs on 31 workloads. The change is
the median of paired ratios. The bounds are the fifth and seventeenth
ordered changes. The final two columns report a second observation
of Rust and peak requested bytes.

| Case | Rust ns | K path ns | Change | Bounds | Rust control bounds | Peak bytes Rust / K |
|---|---:|---:|---:|---|---|---:|
| Queries, first | 957,625 | 4,607,375 | +381.63% | +365.21 to +544.42% | −26.45 to +1.80% | 0 / 0 |
| Queries, repeat | 952,541 | 4,801,667 | +394.98% | +375.07 to +420.96% | −27.56 to +0.98% | 0 / 0 |
| Boxes, first | 629,875 | 1,087,875 | +81.40% | +68.50 to +122.27% | −3.51 to +27.04% | 161,876 / 161,876 |
| Boxes, repeat | 636,333 | 1,080,834 | +71.05% | +64.74 to +76.38% | −0.86 to +1.22% | 161,876 / 161,876 |
| Complete layout, repeat | 9,730,375 | 14,697,833 | +46.61% | −3.17 to +59.68% | −42.83 to +41.99% | 292,348 / 323,220 |

The [separate profile](before-owners-cow-profile.json) runs the same query cases
with counters compiled only for the untimed binary. It measured 9,303
begins, 74,426 lower-bound requests, 65,472 upper-bound requests,
5,149 tie scans and 2,657 successor checks. Just 3.49% of the 147,704
row requests needed the extra payload. Reducing those reads left
the number of calls unchanged. The repeat did not establish a
speedup. The raw boxed medians were close across runs, and both
remained much slower than shipping Rust. Keep shipping Rust.

### Sub-RFC G. A checked view of a projected field

[proposal] Allow a callee to read the ordered byte column of a
borrowed row table without copying the table or calling the host
per element. The producer would attest the element layout, width,
stride, count and generation. Restrict the first version to numeric
fields with checked alignment and bounds. Reject any view derived
from an unstable Rust enum layout. Today the caller keeps each
typed Item in Rust and lends one requested byte offset at a time.

[test] Refuse offset and stride overflow, escaping a temporary loan,
resizing while borrowed, overlapping writes and use after generation
change. Repeat the tied and missing key cases at full width. Compare
a fused query against both optimized Rust and the three current
calls. The main alternative is to move the caller into the arena
that already owns ordered TeFlowEdge rows. Measure that path too
before proposing an ABI addition. Astra 6.3, Fable and Neon remain
open under the lane's prohibition on independent review.

### Mutation costs and controls

The [sample driver](oracle/mutate.py) and [sibling driver](oracle/shared_mutate.py)
share the same limits and require explicit changed files. A native
development build with Lean runs the fixed answers first. The
[fast runner](oracle/fast_replay.py) reads the previously recorded
K suite. It compiles an owner observer once and links it with the
changed library. The first failed assertion ends the run. A
survivor goes to the full command.

Only flow/edges.lsrk was sampled in this pass. The first 16 changes
gave 13 fast refusals and three survivors after full replay. Separate
checks for each guard and for unnecessary requests caught the
survivors. Extending the recorded answers to cover the exact empty
range yielded 16 fast refusals, zero slow fallbacks and no timeouts.
The ledger counts the final sample once. All 46 distinct unchanged
K test units and four owner observers passed in separate controls.
Two unchanged sample requests and limits of −1, 0 and 41 launched
no mutation processes. Changing a source, replay unit or answer digest
invalidated reuse. The [input manifest](sample-inputs.json) keeps
the original inline launcher hash for provenance and verifies the
unchanged replay function. The new edge row includes both script
hashes and the exact vector, test unit, source, vendor and pin data.

## Joined production build on 3214567e

The fleet's invocation of `./check.sh build` on aa4e82d684f reached
the bench usage error before compilation. The [entry point](check.sh)
now calls the [joined builder](oracle/groups.py) before any Rust
workspace setup. The full check and the sibling check use that same
builder. The owner methods used to appear only in the separate native
binding builds. All four declarations compile in the production unit
on both targets. Their addition accounts for 43 more approvals and
one more runtime check on this lane. The individual binding checks
still exercise storage and destruction.

I applied only dc6c57eaec to aa4e82d684f in two clean clones. One
contained the full Laser repository and the other only this crate.
The source, native object and Wasm module were byte-identical across
clones. Both working trees stayed clean. I also built the lane tree,
which adds flow/inline.lsrk and flow/edges.lsrk. All three runs
started with empty compiler caches, no lane or Rust tree variables
and a guard on the command path. It refused Cargo, rustc and any
Laser command other than verification or building joined.lsrk with
Lean. Each log contains exactly one
verify and one release build per target. Clang produced an arm64
object. The Wasm output had the WebAssembly version 1 header.

| Tree | Production K files | Engine declarations | Joined symbols | Approved / checked per target | Wall seconds |
|---|---:|---:|---:|---:|---:|
| aa4e82d684f plus build fix, full checkout | 64 | 458 | 1,423 | 1,487 / 935 | 17.11 |
| aa4e82d684f plus build fix, crate only | 64 | 458 | 1,423 | 1,487 / 935 | 17.74 |
| Lane at dc6c57eaec | 66 | 465 | 1,430 | 1,496 / 943 | 20.17 |

The file count excludes vendors and test sources. Every top-level
engine declaration occurred once in its joined source, with no
test functions. The [sibling evidence](shared/evidence.json) gives
the lane digest and counts. The [full check](evidence.json) produced
the same lane digest. Wall times measure the build command alone,
after checkout, in individual runs under load. They establish no execution speed or adoption claim.

In disposable copies, removing a scanner owner file, a shared visitor
module or the item owner entry in flow/native.txt each stopped the
build before invoking Laser. A forced process exit of 73 on each
target's build propagated with its diagnostic. The native failure
prevented the Wasm invocation. No K implementation or vector changed,
so no new mutation sample was taken.

## Integrating the flow and bidi owners on 3214567e

The merge from 9103dc16d5 keeps the two group trees unchanged. The
[flow owner](flow/item_owner.lsrk) owns the integrated inline stack
and publishes typed projections. The lead retains its borrowed stack
as an independent comparison. The full-width cursor handles open and
resume queries and public replacements with wide edge keys. An ordered
list with a narrow last key can still use the compact group query.
The supplemental probe replaces the list with one ending at usize::MAX.

The old inline suite placed unrelated flow declarations before the
stack. I verified the SHA-256 of the original program in scratch and
compared its suffix byte for byte after dropping that 466,567-byte
prefix. All 306,664 bytes matched. The edge suite matched in full.
Both regenerated Rust vector files have their previous digests.
No new random sweep was needed. The [lead checks](queries.json)
exercise 96 sequences and 160 edge cases on all three arms and Wasm.
All five directed changes to the stack failed their tests.

The [joined program](shared/evidence.json) contains six owners and
1,504 names. Both targets approved 2,023 sites and kept 1,123 runtime
checks with zero counterexamples. The build-only command took 28.46 s
on the shared machine. The separate sibling run took 52.03 s including
the joined builds. These are build times. Existing performance and
allocation comparisons used the earlier owner graph. Keep shipping Rust
until the new integration has paired timing, uncertainty and memory
results against the corresponding Rust paths and shipping Rust.

The first combined adapter trial passed the stock suites but missed
three returns. CSS now owns its incremental token history. The
[private token test](oracle/token_probe.rs) drives the previous callers
directly and compares their boundaries and terminal state with the
public batch operation after the untouched suites. All 139 declared
calls then returned successfully. A fault in the projected item left
shaping unchanged because the paragraph reads the owner's descriptor
directly. Corrupting these outputs separately tests the real consumers.
The [negative harness](oracle/skip.py) caught 139 skipped calls and all
seven wrong answers in a separate scratch build.

## Clean integration checkout at 31a620780c

In a local clone the integration tip printed `usage: ./check.sh [bench]`
and returned a failure. The build entry from dc6c57eaec was still on
the lead branch. Fast-forwarding that clone to dafdb9d691 incorporated
the group merge and all six owners. With no Rust tree, Cargo target
directory or lane variables, the clean build passed in 14.22 seconds.
The joined source matched the combined check at 1,504 symbols, 2,023
approved sites and 1,123 residual checks per target.

Two scratch probes exposed omissions that name resolution alone could
miss. A new core file left the source digest unchanged. Removing the
edit assignment left a well-formed program with 1,495 symbols. The
builder now checks the source directories independently of the group
list and accounts for the files assembled by the core and release
helpers. It also verifies both core owner declarations. Repeating
the probes rejected the extra core file and identified both edit files.
Each absent core owner failed separately. For native64 and wasm32 the
verifier rejected a failed command result, failed certification and
a nonzero counterexample count. The valid program stayed byte-identical.

The same clean clone fast-forwarded to 0517b3b4e0. A fresh cache and
a command guard permitted only Laser verification and builds of
joined.lsrk with Lean. Cargo and rustc were blocked. The log contains
one verify and one build per target plus Clang compilation of the
native C. The run took 13.70 seconds. The source, native object and
Wasm binary all matched the dafdb9d691 build byte for byte. The clone
stayed clean. The shared check passed 25 tests on each native arm and
Wasm and built the same joined program in 24.68 seconds.

At 31a620780c a second clean clone reproduced the original usage
failure. A local bundle fast-forwarded it to 0cd7d586ed. The guarded
build took 24.18 seconds. After the next fast-forward to 5b3c76990b
the same build took 29.98 seconds. Its source, object and Wasm
binary matched those from both the sibling and combined checks.
Each run used a fresh cache. Only the coordinator can advance the
integration branch from this lane.

The guarded run at 8e2466f5f7 took 20.00 seconds. The final check
at 62589d6ef9 incorporated the Unicode dispatch tests. Its cold
build took 19.48 seconds with the same four Laser commands. A full
`./check.sh` on that checkout took 1,175.16 seconds using the lane
scratch cache. The source under test, the resulting native object
and Wasm binary all matched the guarded build byte for byte. Git
reported no changes in the crate after regenerating the evidence.

## Independent source endpoints

Flow reported two cases where the original source end can precede
the start. The pinned Rust engine collapsed two fragments starting
at 99 and 2 into `a b` with the middle cell mapped to `100..3`.
An explicit tab retained the same pair. A source pair describes
two positions. Treating it as a slice or sorting it changes the
projection. The [joint probe](oracle/call_probe.rs) checks both cases.

The existing checks on byte order, scalar width, decorations,
control values and atomic keys remain important. Under an exclusive
arena edit, [mapped_sources](shared/mapped_sources.lsrk) passes a
point to the checked append, then replaces the new row with its
original fields. Callers cannot see the intermediate point. This
preserves clients and mutation receipts that require the ordered
constructors to reject descending ranges. An explicit edit keeps
the original byte span. The cost is an additional write on successful
append. Whether the optimizer combines the writes is unmeasured.

The [tests](shared/mapped_sources_test.lsrk) include allocation
refusal, invalid bounds, a stale atomic key, an invalid control
scalar and an edit from the largest u32 to zero. The fast sweep
considered the 15 available faults under a limit of 40. All 15
failed the fast check. No unchanged K file needed a new sweep.
See the [input hashes](sample-inputs.json) and [individual
faults](shared/mutation-sample.tsv).

With the module registered in descending order of waiting lines,
the sibling suite passed 27 tests on optimized native, ASan/UBSan,
Pilot and Wasm. Lean approved all 49 sibling sites on both targets.
The joined build has 1,507 names, 2,027 approvals and 1,125 retained
checks per target. The standalone sibling and joined run took 92.20 s.
A scratch copy of that joined source used the two replacements in
[the Flow instructions](LEAD-NOTES.md#flow). The trial drove
te_phase_one followed by te_flow_seal on four cells and used
te_items_virtual to append a tab. Both projections passed on the
same four backends. This trial leaves the group's files, ownership
and coverage unchanged. The new interface remains published.

The ergonomic issue is distinguishing ordered byte spans from
source pairs expressed using the same u32 fields. Named operations
keep the distinction visible at the call site. There is no evidence
here that a language change would improve correctness or performance.
The existing [projected field proposal](#sub-rfc-g-a-checked-view-of-a-projected-field)
covers the broader question of borrowing just the needed fields.

## Cost of the merged owners

The item owner changed how the paragraph binding links to its C
archive. The previous benchmark could no longer build, and linking
the ordinary archive at Rust library creation would bypass the
allocation meter. The [revised harness](oracle/bench.py) stages the
same Rust callers as the combined test. It omits the static store
directive only in the benchmark wrapper. It regenerates the two bidi
bindings without return witnesses and checks that their C files are
byte-identical to the audited versions. The executable chooses the
archives. Timing uses the unmetered release objects. The [separate
meter](oracle/meter.h) records live requested C bytes alongside
Rust heap requests. Its allocation headers do not count as requested
payload. Reallocation replaces the old request on success.

There are 14 direct and 17 public workloads. Each reports 21 paired
samples and another Rust observation. Public paths use stock Rust
from the pin. The bounded inline stack and borrowed query paths
use optimized Rust with matching checks and output conventions.
The integrated layout includes the adapter, its projections and all
remaining Rust operations. Neither comparison isolates compiler speed.
The [first matched run](first-owners-bench.json) and [repeat](six-owners-bench.json)
include a hash of each owner and the engine source. The earlier
[baseline](before-owners-bench.json) used different owners.

The scanner's ordinary timed route borrows windows. A separate,
untimed owner allocation forces growth on 4,096 ASCII bytes. The
standalone and layout executables check participation of all six
allocators between them. Each sample must return to its starting
live byte count. The code also checks the starting balance of each
C owner. The reported peak is incremental above the pre-call baseline.

A separate three-run diagnostic captured each owner's bytes at the
instant the total first hit its maximum. In the single-threaded
metered binary, each increase from Rust or C can set a new high.
The snapshot subtracts the six starting balances. The remainder is
the Rust allocator's share, including K binding objects allocated by
Rust. The profile measures simultaneous live requests. It excludes
allocator overhead, stack, resident pages and retained input allocated
before the call. A zero at that moment does not exclude an earlier
allocation. The [layout benchmark](oracle/layout_bench.py) now keeps
this breakdown under `at_peak` for each public workload.

| Public call | Rust path peak | Integrated peak | Rust heap at integrated peak | C owner at integrated peak |
|---|---:|---:|---:|---|
| Layout | 292,348 | 522,472 | 145,896 | CSS 376,576 |
| Preparation | 289,692 | 522,472 | 145,896 | CSS 376,576 |
| Bidi resolution | 208,036 | 278,960 | 41,520 | Direction 237,440 |
| Text collection | 19,115 | 63,164 | 22,204 | Item store 40,960 |
| Nested Items | 349,184 | 1,385,208 | 991,992 | Item store 393,216 |
| Boxed layout | 161,876 | 233,096 | 102,088 | CSS 131,008 |

The next optimization trials belong with the groups that own these
buffers. In CSS, measure simultaneous lifetimes before changing
the projected columns and segment tables. In collection, measure
the typed projection separately before changing when a public
view is materialized. Reducing the item store alone cannot close the
nested-item gap. The [borrow proposal](#sub-rfc-g-a-checked-view-of-a-projected-field)
remains relevant. The profile provides no justification for dropping
checks, recycling live rows, or relaxing the release protocol.

### Timing repeat and adoption decision

The full check took 1,698.42 seconds. It includes stock and linked
Rust suites, generated cases, the fault harness and replay of every
group. The joined build by itself remained under a minute. The first
measurement with all six sources matched took 182.58 seconds and the
repeat took 122.69 seconds. All five detailed output digests and all
31 sets of 21 memory samples matched across the runs. Each of the
17 recorded owner breakdowns also matched the separate diagnostic.
The clean copy profile retained zero peak requested bytes above its
baseline on both stock and integrated paths. Forcing an eager copy
requested 6,274 bytes.

The figures below are median paired changes against the corresponding
Rust workload. Brackets show the fifth and seventeenth order statistics
of 21 changes, expressed as percentages. The final column compares a
second Rust execution with the first on the repeat.

| Workload | First (%) | Repeat (%) | Rust repeat control (%) |
|---|---:|---:|---:|
| Layout | +24.89 [-24.38, +120.09] | +74.78 [+56.27, +93.71] | +2.78 [-5.16, +32.44] |
| Preparation | +66.62 [+5.46, +169.65] | +72.05 [+40.20, +124.01] | +0.75 [-17.84, +17.42] |
| Direction | +97.95 [+6.49, +242.49] | +89.70 [+57.52, +115.08] | +1.58 [-22.63, +19.92] |
| Text collection | +556.29 [+534.47, +792.38] | +546.89 [+447.98, +664.79] | +1.06 [-7.66, +17.76] |
| Nested Items | +1,481.40 [+1,353.61, +3,010.89] | +1,469.63 [+1,219.82, +1,629.47] | +0.57 [-5.23, +6.21] |
| Walk | +120.14 [+30.02, +261.49] | +104.48 [+59.61, +136.49] | -1.19 [-21.45, +30.66] |
| Edit trace | +146.16 [+89.84, +327.21] | +142.45 [+116.64, +217.67] | +0.77 [-10.46, +28.34] |

The load averages in the raw logs exceed 100. The first layout
interval spans both a speedup and a large slowdown. The second lies
above zero. The nested item and text collection regressions exceed
the control variation in both runs. Do not promote these paths.
Preserve the checked comparison and rerun it after the producers
change their storage. The lane brief excludes reviewers, leaving the
Astra 6.3, Fable and Neon seats open. This is the author's assessment.

## Local Unicode conformance

The prior coverage row recorded only differential segmentation
vectors. The full integration now runs six unmodified tests at the
pin. The stock, integrated and fault builds have identical test
source bytes. The default runs both report six successes and four
ignored external cases. The latter require the complete Unicode
18.0.0 files and their pinned hashes.

The [case-specific fault check](oracle/skip.py) first requires all
six named controls to pass. It then selects exactly one test and
omits one K call before dispatch. The process has to fail, name that
call in its refusal marker and report a failed test.

| Local test | Inputs | Calls individually refused |
|---|---|---|
| grapheme_break | 10 rows | Window open and step |
| line_break | 47 rows | Window open and step |
| bidi_classes | 499 rows and 777 paragraph modes | Direction start, read and line copy |
| bidi_characters | 191 rows | Direction start, read and line copy |
| harness_rejects_seeded_rule_failures | Incorrect segmentations and levels | Direction start, read and line copy |
| bracket_stack_overflow_discards_preceding_pairs | 63 and 64 openers | Direction start and read |

The bracket case inspects paragraph classes directly. Omitting a
line copy had no effect in the exploratory run because that case
never requests a visual line. The other three bidi cases detected
the same omission. All 15 applicable omissions were detected.
These checks reuse entries from the 139-entry audit. They do not
add distinct exports or increase the 99 passing Rust tests. The
row stays partial at rung 3 until the external cases run.

## Seventh owner and joined build

At 2eb275736a the clean [build failed](BLOCKERS.md#joined-build-at-2eb275736a)
because the independent inventory found itemize/buffer.lsrk.
Adding the session to the owner list preserves the source check. The
portable adapter now gets every shared module, including the layout
schema once. The native glyph arena keeps its own host binding. A
temporary clone fast-forwarded to 64126cc3b3 built both targets in
17.46 seconds without a Rust checkout or Cargo target. The invocation
log contains one verification and one release build per target with
Lean. Native C also compiled to an object. The joined source hash is
`fc0b43c2e7b9bf57d34131f2ed9ada4e4e7435a9e37c6e352bdb8ebab459082a`.
Both targets have 1,571 symbols. Each has 2,199 approved sites and
1,225 runtime checks, with zero counterexamples.

### Timing and requested bytes

The [first run](first-buffer-bench.json) and [repeat](bench.json)
took 107.90 and 107.10 seconds. Both used the same seven owner
digests and adapter source. All five output hashes match the
[six-owner run](six-owners-bench.json), including 2,194 lines of
layout. The timing executable uses the uninstrumented archive.
In the allocation build the test wrapper defers linking the glyph
archive to the final executable so every owner uses the same meter.
The public trials must allocate through each of the five public K
owners across the run. The other two allocators have separate checks.
All 31 peak series matched and the 17 public calls had the same
breakdown at peak in both runs.

| Call | First paired change | Repeat paired change | Repeat bounds | Rust / integrated peak bytes |
|---|---:|---:|---:|---:|
| Itemization | +59.34% | +56.35% | +36.01% to +92.13% | 24,213 / 138,376 |
| Preparation | +92.11% | +117.87% | +89.08% to +155.38% | 289,692 / 522,472 |
| Layout | +87.99% | +100.09% | +71.25% to +175.50% | 292,348 / 522,472 |

The [repeat](REPORT.md#cost-and-blockers) includes a second Rust run
for every pair. Its layout control bounds span −24.36% to +32.91%.
Keep Rust. The timings combine several producer changes, host loans
and projections. They cannot isolate the new glyph owner. At the
itemization peak all 138,376 bytes belonged to the Rust allocator,
including allocations made by the adapter. The glyph arena was empty
at that instant. A useful next experiment would measure the lifetimes
of the typed projection and reply buffers separately. The CSS and
Rust shares of the layout peak stayed at 376,576 and 145,896 bytes.

The [copy profile](cow-profile.json) took 25.25 seconds. On 271
clean inputs the borrowed route needed zero copies. Eager copying
added 6,274 bytes and cost 3.85% more with bounds of +3.11% to
+7.22%. For 271 dirty inputs both copied and used 6,274 bytes.
The eager path took 28.19% less time on those cases, with bounds
of −29.95% to −26.57%. Neither path reaches the Rust baseline.
The [previous profile](six-owners-cow-profile.json) remains separate.

### Return coverage with the new producers

The [first combined run](BLOCKERS.md#integration-at-6af607bf61) on
this graph passed both 99-test suites and missed two native returns.
A [supplemental test](oracle/call_probe.rs) now covers an edit across
a full page boundary. In particular, after popping row 256, the tail
is empty, so last returns None even with a full earlier page. The
next pop uses that earlier page. Both implementations agreed.

The [initial negative run](BLOCKERS.md#cancellation-in-drop) took
240.74 seconds and stopped at a cancellation. Session and shape
destructors discard the result on purpose. The [repeat](oracle/skip.py)
took 93.60 seconds in separate scratch. The normal suites and
supplementary Rust cases rejected 160 dispatch omissions. Both
destructors returned safely with their respective skip marker.
Two independent [cancellation tests](oracle/cancel_probe.rs) then
caught the missing state transitions, bringing the total to 162.
The tests also detected seven wrong answers and 15 omissions in
individual Unicode cases. Keep the state tests separate from the
count of unmodified Rust tests. A passing destructor by itself
does not demonstrate that the job was cancelled.
