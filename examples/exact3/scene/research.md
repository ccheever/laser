# Scene experiment

The pinned Rust source is fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f.
I started on compiler af0e038d40604495d1dd9d5f1d0fccee0baa4487 and
tested update 1 at dc92ac9bdf9c69cb80b57c2959c232341494323a. An earlier
run used 378c10b84def2dd2baa2c8a5c6f9fd7d15c7f5fe with rustc 1.100.1.
The current pins and measured counts are in evidence.json.
The ledger distinguishes behavior in a file from completion of that file.

## What the evidence covers

The recorder produces 30 groups with 3,160 records and 1,244,786 bytes.
These are records, including resets, requests and operations in traces.
A single Rust test can produce many records. Each generated
K test reconstructs its inputs and checks the corresponding Rust results.
The group hashes and command results are in evidence.json.

| Group | Records | Compared |
|---|---:|---|
| navigation | 44 | Portable and native navigation updates |
| keys | 39 | Node key and saturated table mask |
| payload | 87 | Reorder rejection, optional key and four strings |
| roles | 99 | Core and image ordinal, absence and original error string |
| styles | 64 | Presence and all 18 words of ImageStyle |
| trace | 208 | Publication, take, refusal, base, content, effects and loan retries |
| frames | 36 | Physical frame coordinates by bit pattern |
| tabs | 4 | Native tab fixtures and pressable variants including 12 target results |
| exgl | 97 | Versions 1 to 3, raw and Base64, full documents and error text |
| layouts | 37 | 201 fields and four padding spans against rustc |
| apply | 105 | 17 resets, 59 applies, 29 resolves and 34 refusals |
| wire | 129 | 49 shadow and 80 motion operations, including 88 refusals |
| pairs | 57 | 59 replacements, 19 lookup requests, four seeds and five work traces |
| traits | 261 | Native commands and four UIKit input vocabularies |
| tiers | 347 | Tier decisions, 34 raising scopes and seven Swift source checks |
| catalogue | 51 | Vector and reader selections on the stock, permuted and empty tables |
| publication | 96 | 32 apply headers, 32 drawing headers and 32 ordered membership checks |
| visits | 4 | Observed hit and preorder counts with the sheet open and with coverage bypassed |
| measure | 32 | no_std run order, style, text, axis offers and raw metric bits |
| image_pairs | 57 | Image catalogue with the same four seeds and five work traces |
| positions | 4 | 360 stack selections and visit counts |
| placements | 1,200 | 28 updates, 1,169 frames, two removals and a reset |
| rich | 18 | Hosted paragraphs, styles, ordered runs and metric completion |
| emit | 18 | Layout and catalogue source, padding names and two unknown-type errors |
| features | 32 | Selection with and without Refresh for every feature mask |
| refresh | 4 | Native flag validation including one refusal |
| ui | 6 | Paired Rust and Swift source for native commands, fields and events |
| motion_source | 6 | Three specifications, two targets |
| shadow_source | 9 | Three specifications, three targets |
| exgl_source | 9 | Three specifications, three targets |

The pair recorder compiles the original private fault-injection functions
from row_pairs.rs for the original assertions. It queries the public
unmodified Rust rlib for the production answer on each input, including
the inputs of the negative controls. The K mutants change field
eligibility, focus promotion, fallback matching, role filtering and
move detection. The live callback recorder supplies its observed sorted
positions and expects the same number of lookups in order. K compares
its held visits against the private Rust counter. The direct search can
still do more work per reported visit. Resuming a lookup replays the
prefix internally. The host sees only the next outstanding request. K scans arrays when comparing rows
and uses bounded stacks. This trades the Rust bucket performance for
a direct equality check. There is no claim of matching asymptotic work.

The supplementary native comparison checks 1,000,022 reorder cases, 400 grid
updates and 13,200 frame projections, 2,000,600 role queries, 1,024 image
styles, 10,000 producer transitions and 10,130 mask and node-key pairs.
All matched. These are additional runs. Some inputs overlap the K vectors.

## Ownership and limits

K validates reorder JSON including escapes and surrogate pairs. The
decoded tuple cannot exceed its 1,024-byte source. It stages the result
before copying bytes and publishing four ends and a before-key flag.
Status 0 rejects, 1 succeeds and 2 requests more storage. Invalid UTF-8
requires a direct K test because a Rust str cannot carry it.

The grid uses stable slots within each update and reverse sibling links. Invalidating
overlapping dirty subtrees does not duplicate changed nodes. Calling
code supplies storage. K maps sparse IDs, tracks removals and manages
dirty seeds. The three early pixel tests include 96 absolute edges across
three scales and four offsets. The placements recorder also exercises
the private removals and the retained update paths.

The producer owns a pending identity, an outbox and an acknowledged
base. Nonzero identities in this experiment represent distinct text
fixtures. Equality does not depend on hashing. The trace compares six
words per step. The producer still needs storage for arbitrary tables
and an incremental differ. The snapshot projection separately owns
validation of session, generation, base, child and text ranges, UTF-8,
replacement, parent uniqueness, movement and cycles. Only successful
staging swaps the buffers. The oracle compares every held ID, generation,
flag word, parent, sibling position and text after acceptance or refusal.
It retains the original refusal text in the recording and checks the
reason code in K. The snapshot ABI lacks full error text and most sides.
A complete apply must account for growth, copies and the touched subset.
The rebuilding implementation cannot meet those work bounds.

K implements EXGL, shadow and motion binary and Base64 runtime behavior.
K also emits the original readers for the typed wire specifications.
Source templates are committed K byte literals. They are compared with
the original code generators on both stock and modified inputs.
A separate overlay removes the generated Rust codec implementations and
calls K at run time, with the same flat document representation as the
recorder. EXGL requires
canonical padding. The effect formats allow unused low bits in the last
quartet, so they reuse the base alphabet with a different final-quartet
rule. A seeded negative zero exposed a real mismatch. K preserved the
sign of the blur while Rust's max with zero cleared it. Clearing only
the blur's sign on zero fixed the mismatch. Negative zero on offsets
remains intact. All float payloads travel as raw words.

The typed schema selector preserves input handles for untouched payloads.
A returned suffix applies the declared typography fields. Rust still
parses the source JSON, lends counted raw spellings and materializes emitted
artifacts. The record-layout comparison reads type declarations separately
from rustc's offset and size answers. It checks offset and width of
padding. An additional byte comparison covers the emitted padding names.
The adapter supplies stored field types and references to prior layouts.
A separate comparison of all 12 vector mode and flavor combinations
matched the fully materialized Rust JSON values at the pin.
The local role and native field lists come from scene/tables/scene.json
at this pin. Changes to the schema require new comparisons. K formats
the original authored-role diagnostic. Native command and field errors
are compared by rejection only.

The no_std measurement boundary represents loans with checked byte
offsets. An observer in the Rust harness logs the request and returns
supplied metric bits. It does no shaping. Cancellation, stale replies
and a retry are K protocol checks. Hosted requests use the ScMeasure,
ScRun and ScStyle declarations vendored from exact-schema at the
revision in vendor/schema/SNAPSHOT. The ABI uses offsets for UTF-8,
raw float bits, ordered tag pairs and a tagged inline box. The platform
still measures. No shipping Rust file changed.

## Historical compiler findings

The port moved from an unnumbered base snapshot to 002 and then 003.
The present files match snapshot 007. base_validate
replaced the local UTF-8 validator. base_encode64 and base_decode64
supply the shared standard codec. The JSON tuple reader, whitespace and
token handling, array-based maps, field placement, checked byte cursors,
shape matching and typed catalogue selection are local K.

Update 1 permits importing public integer-only records on native builds.
There was already a single declaration of each type. It cannot remove the
join for SceneDelta passed into the side decoder, for checked private
state, for bool and f64 fields or for the two targets together. Shared
definitions remain in types.lsrk. The compiler team has reproducers in
the lane BLOCKERS.md. In particular the field name `out` consumed memory
during parsing. I terminated the affected tools and used `written`.
Repeating a u64 field width caused a Wasm link failure for __multi3.
Repeated checked addition respects the schema's maximum repeat of 32.
Moving loop bounds from expressions or fields into local integers and
separating token comparison restored Lean cutpoint checking. Residual
sites keep dynamic checks. Lean approval concerns portable safety claims.
It provides no functional equivalence proof.

## One paired workload

I ran `./check.sh bench` once after the rules changed. Each pair times
one million numbers modulo 128 from a fixed LCG seeded at 41. The two
implementations use the same four-million-byte u32 input and compare
wrapping sums. They alternate first position. Both kernels use scalar
temporaries and allocate zero heap inside the measured loop. K includes
an ABI status check per value. Rust may inline. This measures a scalar
boundary on a shared machine and gives no estimate of full apply cost.

| Round | Rust ns | K ns |
|---:|---:|---:|
| 0 | 818307 | 1347931 |
| 1 | 791768 | 1607721 |
| 2 | 793440 | 1346699 |
| 3 | 796284 | 1874561 |
| 4 | 795502 | 1607722 |
| 5 | 793390 | 1899038 |
| 6 | 801121 | 1340851 |
| 7 | 795032 | 1873049 |
| 8 | 799529 | 1601152 |
| 9 | 798577 | 1866880 |

Excluding the first pair, medians were 795,502 ns in Rust and
1,607,722 ns in K. An earlier thin-slice run predating the rule
change had medians of 789,513 and 1,854,301 ns. I made no tuning
decisions from the timing.

## Historical checks before the independent audits

I checked all 46 paths against the reference using the brief's terminal
newline convention and compared all 20 test files byte for byte with the
scratch overlay. The unmodified adapter tests exercise several Rust
bodies outside the bypass. A passing case there proves no additional
row by itself. The platform build and private work-counter cases still
depend on the Rust implementation. For the row-pair production path
the ABI packer supplies parent and child arrays, removal IDs and
role ordinals. The K collector decides eligibility and match order.
Packing an entire held window may itself cost linear work.

The joined replay passed 48 tests across optimized native, ASan/UBSan
and Pilot. The Wasm replay ran all 45 exported scene tests including
each of the 27 recorded groups. Verification on each target approved
1,558 of 2,636 sites. The remaining 1,078 retain checks. The release
archive was 293,610 bytes and production Wasm was 287,815 bytes. The
replay Wasm including vectors was 1,175,278 bytes. These sizes include
bundled checks and helpers and do not measure peak run-time memory.

The stock scene unit suite yielded 53 passed, two failed and two
ignored. AppKit switch presentation and the expected generated Swift
switch spelling failed. The stock painted pixel target yielded three
passed and one failed because both hidden cases no longer need their
expected-failure entries. The iOS matrix explicitly refuses the missing
aarch64-apple-ios target. The lane cannot install it. No Rust expectation
or platform source was changed to obtain a pass. The shell check
propagates the integration failure after saving the results.

All 101 seeded changes failed their assigned checks. Each mutant was built
in scratch from its own production module and dependencies. For vector
mutants the runner reuses the recorded group and replay function. It
requires a scene test failure with sanitizer output. The dedicated
misuse tests can catch an out-of-bounds trap as well as a wrong value.
The check driver validates the ledger and links each rung 2 row to
its replay groups and tested modules before invoking Cargo integration.

## Historical audit after compiler update 2

Scanned both joins for unknown calls, duplicate names, eq_at, f32, arena
construction and Slice[i64]. The only f32 declarations are data fields
in the vendored schema. There were no f32 computations or other hits. oracle/audit.py checks the
restricted vocabulary on every run. The pair replay alone has a 28,000
byte local plus two shape buffers and traversal scratch in callees. Reserve
1 MiB in both Wasm builds. Run the entire recorded replay on Wasm including
the large row-pair fixture. Snapshot 006 supplies codec, Unicode whitespace and scalar emission,
with the earlier base smoke tests retained separately in the oracle.

The sparse grid recorder uses stock Snapshot::apply and PixelGrid with
all three pixel_grid_tests fixtures. A second instance of the original
source observes the two private removals. An explicit reset separates
the extra sparse fixture from the last 96-node trace. The first run
omitted this boundary, so all three arms correctly refused it. Lean
rejected the initial monolithic replay step even with local range ends.
Moving the independent array reads to helpers restored certification.


The JSON string reader keeps the reorder tuple grammar and its fixed
output buffer. Schema parsing and the complete generated row catalogue
remain open. Native command and field alternatives now use Rust string
Debug quoting. The scalar table is regenerated in the check and the
K-only build uses the committed copy.

Version 1 of native record imports cannot pass scene records with bool
fields across files. The portable builds also require an explicit target.
The join keeps private checked records in one unit. The audit checks
270 production declarations and 336 in the replay. The early test
filename base-role produced invalid C symbols. Using an underscore
fixed the focused build. Renaming a field named short to too_small
also avoided a generated C keyword collision.

The retained consumer supports a narrower data model than Rust. Removing
a Label stops at the unsupported-table status, and a covered input needs
coverage that the core resolve packet cannot carry. The entry-aware reader handles that case.
The producer trace now models loans, missing projections and restoration.
It cannot validate a walked table set before publication because its
input contains only identities.
The old ordered entry path rebuilt all effects. The retained index below
now updates individual entries. The remaining scaling gaps and affected
line ranges are recorded in the lane report.

The Kotlin layout test imports build.rs, and the core-plan build script
imports vector_build.rs. Both also need the K library. The first
attempts reported E0433. The next comparison exposed an adapter unwrap
when a field referred to an unknown type. K now returns -3 and formats
the original field-specific diagnostic. The two oracle cases run their
invalid schema in a child because the release rlibs require panic=abort.
The child must fail and name Header.session. The diagnostics match on
both pointer-sized inputs. An earlier catch_unwind approach failed to
link with the release panic strategy.

The standalone K-only build omits the Rust tree input. Its production
Wasm and static archive match the full run byte for byte. The runtime adapter uses
the original Rust generated type declarations, a byte conversion in each
direction and a static pool of K diagnostic literals. The native inert
adapter materializes all current nodes and entry rows. This has a linear
packing cost before the K coverage computation. Integration covers a
subset of the runtime surface and earns no rung 3 credit.

Compiler update 2 arrived before the final replay. The binary and
compiler-pin file advanced before the shared K_PIN environment value.
The check driver records the binary SHA-256, compiler revision and
rustc version. Rechecking the undefined host names now produces LSR0102.
The shared silent-findings list has no scene entry. The local scan
continues to disallow eq_at and unknown calls throughout this join.

Integration on the updated compiler passed 180 tests including the
four selected native cases. Five were ignored and five failed. The
five failures are the two switch assertions, the painted pixel
expectation and the two iOS checks described above. All 20 test files
matched the reference and all 27 vector files matched their recorded
SHA-256 digests. The additional Kotlin layout failure on the earlier
adapter is resolved. No test was removed.

## Retained entry relations

The retained index now uses a single ordered triple buffer in K. The
first call consumes changes and records exactly which visits need a
row lookup. The second consumes replies and emits external set changes.
This supersedes the earlier entry_delta limitation. The Rust recorder
compiles the original private index with a read-only key dump and an
instrumented row lookup. Its 44 transitions include shared node IDs,
equal stack orders, a maximum visit, unplaced rows, selected stacks,
pending tops, changes across modal groups and the seeded stale top.
The two builds produced different keys as expected. All key words and
lookup orders agreed with K. Four seeded mutations changed the maximum
visit boundary, selected modal range, top replacement and last-reference
removal. All failed the new replay. A plain local for each quotient
loop bound cleared two Lean cutpoint failures. Moves inside the ordered
buffer and the adapter's staging copy remain linear in the retained size.

## Earlier independent fault sample

I used kmutate on the 28 authored implementation modules. Each pass
sampled four faults per selected file with seed 1 and one worker per
file. The first run used two workers across files and the next runs
used one. I retested affected files as guards and tests changed.
The candidate set includes conditions inside tests. Its indices can
therefore change when a test is added. I also replayed the original
surviving changes against the new tests.

The earlier sample had 130 distinct changes
including three new changes on the updated version guard module. Of
these, 102 failed immediately. Another 24 failed with the added tests.
Three changes inside fixed tests and one equivalent length comparison
remain in mutation-survivors.tsv with reasons. The line numbers refer
to each sampled revision and the source column disambiguates edits.
A refusal here includes a failed compilation or a trap. The fixed
mutations in check.sh have their own stricter failure checks.

Two first attempts to repeat a mutation substituted the first matching
line in place of the second. Both copies now have a boundary check and
both corresponding changes fail. Checking only the first matching line
can miss a guard with the same spelling in a second function.

## Update 3 results

The new check read both pins and the compiler hash from its environment
and queried rustc in the reference workspace. It compared 2,981 records
in 28 groups with the committed bytes. All 67 native three-arm checks,
64 Wasm exports, 105 fixed mutations and 19 early-return probes passed.
The native and Wasm joins each certified 1,706 of 2,892 sites with Lean.
Both production artifacts matched a second build with RUST_TREE unset.
The direct comparison now includes 44 retained index transitions,
1,000,022 reorder inputs, 2,000,600 role queries, every Unicode scalar
for whitespace, and one million cases per raw and base64 decoder for
EXGL, shadow and motion. The Android EXGL reader used in the replay
matches the checked-in 6,327-byte source. The Swift driver did not run.

The retained navigation adapter passed the unchanged growth, refusal,
split-column, modal and unbound-tab checks. The complete integration
command still returned 101 with 180 passes, five failures and five
ignored tests. The two Switch assertions and the painted pixel test
also failed on stock Rust. Both iOS checks need the absent target.
The evidence preserves all five failures and grants no integrated rung.

## Updates 5 and 6 and the two independent audits

The production and replay joins contain 315 and 397 declarations. The
native three-arm replay passed 72 tests. The Wasm runner checks all
67 exported scene tests. Five base smoke tests run in the native join.
Lean approved 1,740 of 2,973 production sites on both targets, with
1,233 remaining runtime checks. The production library and Wasm module
are 361,292 and 354,872 bytes. They matched the files built separately
with RUST_TREE unset. Release artifacts include the generated Rust
string Debug data. The replay Wasm with fixtures was 1,364,000 bytes.

The full standalone run rejected all 121 fixed mutations, including
the 16 independent audit examples. It rejected 50 binding skips. The
112 mutations from an independent kmutate pass are recorded separately
in mutation-audit.tsv. See AUDIT-RESPONSE.md for the guard tests,
the single equivalent test edit and the remaining ownership and
scaling gaps. No timing baseline was rerun for this update.

Update 6 arrived while the Update 5 integration was running. The K
stages of that first pass had already finished. The Update 5 evidence
is preserved at 993fe425d. Rebuilding with the new compiler in an
independent cache produced byte-identical K source, static archive
and production Wasm. The full replay, raw and base64 comparisons,
Unicode comparisons, skip controls and Lean counts also match. The
private source join remains useful for checked records and both target
builds. Shared-record support alone does not provide the retained side
tables, incremental transactions or callback state that remain in Rust.


## Sparse pixel placements after the third review

The native comparison constructs a real Rust snapshot and changes it
through the stock producer. Each size uses four updates with reordered
ID loans, interior removal and replacement, changed coordinates and a
scale change. On the focused Linux run the old repeated scans took 5.42,
93.71 and 1,884.21 ms for four updates at 1,024, 4,096 and 16,384 IDs.
The sorted K index took 1.13, 5.09 and 23.11 ms on those inputs. These
are single-run observations, excluding the adapter and the frame loop.

The persistent state is a sorted range of keys and origin triples in
caller-provided storage. Sorting uses an in-place heap. Binary search
bounds each sparse lookup by the number of bits in the slot count.
The constructor, compaction, invalidation, order of returned IDs,
ancestry restoration and snapping are K operations. Rebuilding the
snapshot links for every change still costs a full traversal. A raw
unindexed origin loan supports linear lookup until first publication.

## Update 7 verification

The final joins contain 323 production and 406 replay declarations.
Both targets verified 1,816 of 3,087 sites. The remaining 1,271 sites
keep run-time checks. The production library and Wasm module are 365,490
and 360,857 bytes. Both matched an independent K-only build byte for byte.
The Wasm replay with embedded fixtures is 1,374,182 bytes. The JSON test
report named the complete joined source and all 74 tests on the three
arms. Wasm ran 69 exported scene tests. The native comparison includes
105,009 strided visit lookups as well as the sparse placement workloads.
The timings in evidence.json are observations on a shared host.
The check rejected 130 fixed faults and 50 early returns. The integrated
result remains below rung 3. See AUDIT-RESPONSE.md for the failed targets.

## Ownership pass on compiler 3214567e

The baseline after merging port/exact3 retained 46 rows. Both targets
approved 1,816 of 3,087 sites. The stock and integration suites had the
same five failures by name. The old gate returned 101 even with parity.
The current driver compares the named outcomes, suite count, error
status and successful binding trace. Compile failures and additional
test failures still stop the run. The two suite logs retain their
original results.

The new replay has 78 three-arm tests. Lean approved 1,911 sites and
left 1,338 residuals per target. The build with no Rust tree reproduced
the joined source, native archive and production Wasm byte for byte.

### Snapshot publication

The adapter previously made all of the decisions before decoding a
revision. K now checks the schema, ordering, sessions, removal mask
and empty delta. It also checks the separate drawing-only path. The
private oracle bodies come from the pinned snapshot source. The
recorder stops the ordinary apply comparison at the decode boundary.
When comparing membership, Rust supplies the original held generation
for each lookup. K packs the node ID with its removal position, sorts
the pairs, and recovers the first invalid position even when sorting
places a later duplicate first. The same array supports binary lookup
for generation checks. It is staged until validation succeeds. One
million inputs for each operation matched, including exact diagnostic
bytes. These comparisons do not exercise subsequent rollback across
all side maps. That remains Rust work.

### Ordered catalogue projection

A name lookup in the adapter used to scan all schema rows to assign a
number before calling K. The new input supplies UTF-8 bytes and offsets.
K compares names directly, preserves the first replacement on a tie
and identifies feature strings. The runtime projections cover optional
typography, native and admission versions and image observations.
One million generated schema selections matched the original selectors.
The selected objects still borrow Rust-managed JSON payloads. Handling
arbitrary JSON and retaining unknown fields are open work.

### Counted visits

The module named authored_inert_work.rs is listed as src in the brief.
It is included only by the test configuration of read.rs. The recorder
runs that exact Cargo test with output capture disabled, extracts the
reported counts and reads the asserted hit target. K represents equal
leaves by an ID range, tests each visited box individually and calls
the existing K entry coverage classifier. Both 10 and 10,000 rows
require four visits with coverage. Clearing coverage gives 14 and
10,004 respectively, for both hit and preorder. The visit stack has
eight slots for these three-deep test trees. Arbitrary host offsets,
paint ordering, obscured native nodes and floating-point geometry
are outside this test.

### Boundary findings

The original grid forced a positive quiet NaN on an infinite edge.
Computing the invalid difference and retaining the first invalid
coordinate when two NaNs meet fixed the discrepancy on this host.
The check compares 567 additional frames by bits. It also generates
negative zero, infinities, a NaN and a subnormal for geometry and the
wire fields. These results have only been measured on x86-64.
The sole zero tie in the codecs is blur.max(+0). The Rust probe checked
both orders of the two zero signs. For the actual positive second
operand K and Rust both returned positive zero.

The first unchecked counter experiment trapped in K on usize::MAX.
K now handles u64 wrap explicitly. The Rust bridge uses the caller's
arithmetic overflow setting on the wrap edge before publishing the
Cell. A checked build with debug assertions off and an unchecked build
with assertions on both matched Rust, including the state following a
caught panic. Output buffers grow to the final legal u32 capacity.
The arithmetic probe does not allocate those huge buffers. Fields
requiring more than one foreign slice still need segmentation.

The five new mutation samples tried 40 faults apiece. The first
visit-stack sweep found a nonterminating re-entry after a corrupt
cursor write. Its replacement checks a bound on visits derived from
the last addressable ID. The final five sweeps had no timeouts. The
fixed runner compared the generated seed sources with their saved
baseline copies before importing existing failures. Of 136 final
controls, 33 were run on changed or new inputs and 103 came from
identical prior mutant programs. The full check validates the cache.
The overlay preflight tests a restored Rust route and a discarded K
answer at each site. A preflight rejection does not establish that
a replacement would compile. Runtime early-return controls separately
cover all 52 exported scene bindings.

### Final integration result

The stock and forwarded runs each executed 17 suites. They agree by
name on 180 passes, five failures and five ignored tests. Both exited
101. The parity check passed and observed 37 distinct successful K
bindings. The five failures cover the Appkit switch expectation, the
generated Swift switch case, the hidden-pixel expectations in painted
and two iOS configuration checks without the aarch64-apple-ios target.
All 20 files classified as tests in the brief, plus the test-only visit
module, were byte-identical to their stock sources. No row was raised
to rung 3. The 60-line covered-page module is the only newly replayed
file. This leaves 29 rows at rung 2 and 17 at rung 0.
