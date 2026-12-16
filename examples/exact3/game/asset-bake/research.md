# Asset bake experiment

## Measurement rule

The first workload is the exported Adler-32 function over the same 64 KiB
byte stream in both implementations. Measure 128 calls per sample including
result comparison and native K ABI guards. Discard one warmup pair, alternate
order and retain nine pairs plus a Rust repeat for noise. Compare paired
times descriptively. This small standalone run cannot demonstrate parity
for a bake. There is one shared 65,536 byte input, a scalar result, no heap
allocation inside either kernel and no history buffer in this computation.

## First slice

The test encoder's dynamic 1 by 64 image and hostile-stream scanlines,
plus seeded and maximum bytes around the reduction interval, gave 23
matches in Pilot, optimized native, forced checks and wasm32. Mutating the
second accumulator failed replay. Lean kept five runtime checks including
the loop cursor and checked accumulators. The first run linked the rlib
from the ongoing stock cargo test build. The regular check requests that
library explicitly with cargo build.

## WAV and ASTC

The WAV collector calls both upstream test bodies against a recording
forwarder and adds format, truncation, lossy UTF-8, padding, duplicate
chunk and non-finite sample cases. K selects the last matching chunks,
renders the refusal, and requests storage for exactly the interleaved
sample count. i32 loans need twice the final i16 sample bytes and the
adapter narrows them. Round-to-nearest away from zero uses base 005
libm integral. The shared UTF-8 decoder supplies lossy recovery lengths.
The crate-level asset and clips modules and core type declarations are
copied verbatim in vendor/game for subsequent joins. No substitute
dependency functions are in use.

The ASTC path uses byte arrays for the 128-bit block. Quantization levels
are integer ratios rounded to nearest. Block and image comparisons include
clamped mips, alpha, negative covariance, mode refusals, and the exact
canonical fixture generator. The original long mip transcode runs through
the adapter. Its Rust record writer remains outside this claim.

The first WAV mutation matched an earlier 256 in a vendored table and
survived. The replacement now requires exactly one match, including the
sample bias. The first stock test stopped with “Bun 1.3.12 is older than
the pinned Bun 1.4.5”. The adapter runner selects the version specified
by the source tree. No test has been edited in the workspace.

[Paired timings](oracle/bench.txt) show medians of 73.24 ms for Rust and
100.90 ms for K on arm64. The Rust repeats vary from 18.02 to 96.71 ms.
The machine was under load, so this supports no speed claim. Input bytes
are shared. Neither function requests additional heap storage. These are
source-level storage counts, not process memory measurements.

## Inflate

K counts output, checks lengths and verifies back-references during a
sizing pass. Only a complete stream with the requested length and a
trailer can request storage. On the second pass K fills it in order,
including overlapping copies, and checks Adler-32. An empty stream needs
no second pass. Two parses replace incremental allocation, a possible
time regression. The adapter maps the returned code to a static str.
The standalone oracle checks complete errors via ab_zlib_text.

The combined replay reached 202 vectors with four targeted faults
refused. The separate WAV generator matched 337,863 sounds and 662,137
refusals. This does not test slices larger than the portable ABI or
allocation failure. The 128 MiB and larger hostile image claims test
refusal before allocation. The stock suite passed 113 with 3 ignored
after selecting the pinned Bun runtime.

## Images and placement

The PNG reader validates chunk order, dimensions, depth, CRCs, palette,
transparency and filters. It loans concatenated IDAT, inflated and RGBA
storage separately. The passes repeat work. The initial corpus includes
90 generated colour, depth and DEFLATE combinations. All 521 vectors
matched on three K builds and wasm. Nine targeted changes failed replay.
A separate deterministic native comparison checked a million inputs
each for WAV, zlib, PNG dimensions and PNG decoding. These checks compare
complete values and diagnostics for bounded generated inputs.

The nearest search compares Unicode scalars with byte ordering for ties.
The placement sort uses index arrays so a name and its handle never
move. K also resolves encoding order and derives WAV statistics. The
remaining layout, settings, facts and orchestration code is Rust.
The first integration with all these replacements passed 113 active
crate tests, with 3 ignored. Two redundant unoptimized dependent runs
were stopped during fuzz while a third proceeded. The initial adapter
run failed limits, linear and look_build in scene-text. Subsequent runs
use the workspace optimization setting.

## Bounded model documents

The glTF JSON reader differs from serde_json. It checks field uniqueness
after decoding, limits a map to 512 fields and exposes the exact decimal
parser's f64 bits. The explicit stack allows empty containers at depth
64 and rejects a value at 65. A six-word preorder tape keeps each key,
payload and exclusive subtree end. The adapter unpacks it into Rust
containers for consumers which still use Rust Json methods. Source and
decoded bytes are separate. A pathological document can require roughly
24 MB of tape plus 32 MiB of decoded storage before Rust projection.
The text form decodes base64 only after checking the URI, size and padding.
GLB returns a checked subrange. The oracle includes the three private Rust
modules byte for byte. Comparisons cover the entire tape and payload on
success, or the adapter's exact error table on refusal.

Base 006 replaces 005 after the coordination merge. The glTF parser uses
base_hex4 to reproduce FromStr radix accepting a leading plus. The
ordinary serde JSON reader has different duplicate and escape semantics.
The join includes fields before number and omits its now redundant import.
The first mutation pruner stopped at an internal blank line in base_inverse,
giving “expected a field name and type”. Keeping intra-function blank lines
fixed that harness defect. 596 cases passed all builds, including the 75
document cases. Twelve seeded faults failed. No claim of complete failure
branch coverage follows from these counts.

## Accessor and sidecar checks

The animation budget driver exposes the original private used counter
after preflight. It compares the last successful charge and error
location even on failure. Sparse binary search overlays each matching
sparse row and preserves zero rows when no base view exists. The first
accessor replay used a reserved identifier in a test helper. It failed
to lower with LSR0002. The renamed helper passed 36 cases, and 29
preflight cases matched including exact budgets and failing offsets.

Sidecar syntax is scanned before interpreting any settings. K retains
both successful line values and ordered semantic diagnostics until
final checks on layer and keeper counts. The adapter converts fixed
fields and row ranges into Rust Settings and Manifest values. The
settings corpus passed 69 comparisons including the exact message,
nearest suggestion and fix. The keeper bound of eight is a local
projection of asset::KEPT.len(). The imported asset K has no KEPT
symbol. The remaining Rust defaults and public string constants do
not yet use generated K bindings.

## Texture work and the mixed bridge

The texture reader uses game/asset model_picture and the preceding
byte helpers from lib. I copied game/data for the digest, plus the
scalar and power routines in game/math for linear light. The module
builder takes the scalar prefix through the last needed primitive.
The first 77 compression replays passed including whole KTX2 levels,
block bytes, transcode failures and the example digest. Full texture
chain checks and the wasm replay are pending. A direct Z1 call currently
uses an intermediate RGBA record. Dual family orchestration remains Rust.

On the earlier document bridge, asset-bake passed 113 active tests,
three ignored. Scene-text passed 210, two ignored. The remaining test,
includes_far_past_their_ceiling_are_refused, failed with “the check
gives a verdict: Timeout”. The scratch dependent needs a physical copy
to make its nested manifests work. The original tests are unchanged.
The optimized K library and both Lean targets built for the subsequent
settings, accessor and budget additions. The 730 native comparisons
passed. The wasm replay failed the Lean gate on two test helpers.
Binding loop lengths locally cleared the accessor failure in isolation.
I split comparison of the successful config, row and fault results.
The risk of oracle drift and these certification failures prevent
raising the recorded evidence until a fresh end-to-end check.

## Publication

K tracks the current record, temporary sequence number, lock release,
stale part removal, callback, close and rename. The host keeps descriptors,
enumeration cursors and native paths. The runtime file list is sorted
even if a caller changed the prepared record order. The oracle observes
the public write_dir_between callback with the temporary file already
open, stale files, committed memo, runtime list and counts. Nine cases
passed the three arms including lock contention, failed cleanup, failed
rename after earlier commits and each disk writer seed. Private control
inputs in replay simulate just these filesystem results. Real directory
traversal, live cancellation, model clip serialization and mixed suite
verification remain outstanding.

The configuration comparison helpers now pass the focused wasm32 Lean
check. The first texture build reported a cutpoint failure in ab_block8.
Moving the weight loop and the copy loops to small helpers cleared it.
Ten resampling fixtures matched across the three arms. Native comparison
of 20 complete records from 3 by 7 and 256 by 256 images passed. The
larger case across formats is compared outside Pilot.

## Sheets and facts

Layout uses a ten-word cell with a name digest, rectangle, signed pivot
and origin. The grid path derives cells on demand. K plans the extent,
requests the output bytes, then bleeds and writes the replicated edge.
The color membership check uses game/asset ga_palette. Fifty cases
passed including both grid and named paths, invalid cuts, overflows
and diagnostic seeds. The scratch overlay through this stage passed
all 113 active asset-bake tests, with three ignored.

The asset model and animation readers are the unchanged K implementations
through their validation routines. They use ga_hash from asset/lib and
game/data for the name digest. The fit check emits ordered failure bits,
the pivot distance and the greatest axis. The Rust adapter formats
these values. The normalization pass validates both records. 54 cases
matched, including an indexed animated fixture and rigid transformations.

Traversal holds a K frame per directory. The adapter retains native paths,
file contents and the iterator and carries recursion on its call stack.
An early oracle fixture named two files a and A. On this volume the
second overwrote the first, giving “left: [97] right: [65]”. Distinct
names retain uppercase, lowercase, hidden and non-ASCII inputs. The
six focused vectors now pass. The replay covers ordering and injected
entry failure in one directory. Full cancellation traces are pending.

A stock comparison reproduced the scene-text timeout. The stock
limits target passed 16 tests and failed one. The latest coordination
merge includes compiler 9d7587d8. Counts in evidence.json from earlier
pins describe historical stages only. Verification is in progress.

### From sheets to model imports

The stock sprite fixture drives the Aseprite parser and boundary
calculations. The time and motion probes extract private Rust code
verbatim from the pin. Metadata and time values use a flat buffer so
the reader and all K consumers see the same offsets. Scratch ABI glue
still projects records. The tree traversal uses an explicit stack and
stores both local and world matrices. Motion curves, palette assembly
and the enclosing bake transaction still execute Rust.

A mutation removed model-clips from the publication stream. The first
fixture set lacked clips. The added case carries a genuine clip. The
sheet probes now observe the speculative storage request as well as
the resulting pixels. The previous comparison missed a mutation that
requested allocation even with RefusedAfterHeld disabled.

### Geometry and animation

The rigid importer now consumes descriptor rows and world matrices,
grouping into direct output ranges. The asset lane's unchanged model
writer produces and validates the record. The 34 geometry vectors
include hostile GLBs, winding, normalized colours and relative UV
pictures. The sampler harness extracts the stock curve loop. Its 45
cases compare per-key bits, errors and tangent scaling. The K adapter
still receives typed loans and the animation caller assembles clips
in Rust. These are focused results pending whole-suite verification.

### Motion records and examples

The skin palette compares joint and inverse bind pairs before a stable
node sort. The inverse permutation maps each skin index to its final
palette entry. A four-byte packed joint vector precedes four binary32
weights. The unmodified asset animation writer and skeleton composition,
math vector operations, indexed clips reader and clips interpolation
are joined by the harness. Math definitions come from the indexed
clips lane's generated vendor copy. Rust still projects public records
and gathers the example's input streams, including the arm fixture.

### Update 5 compatibility

The indexed sampler carries its own version of the clips cursor.
Use that whole dependency set for this graph. A direct join to current
clips produced LSR0105, since its window fields have widened. The
vendored snapshot directories are unmodified. The asset record and
facts sources were refreshed from the coordination merge. Compiler
91ed8193 failed the Lean gate on base_scale10, gm_large_angle and
gci_curve. The graph bypasses the two unused angle constructors.
proof_fallback.lsrk holds two local stand-ins for the decimal
scaler and the cursor read loop. The rest of the indexed sampler,
its interpolation, and the decimal arithmetic remain upstream.
The direct examples passed four cases with the upstream bodies.
Run the complete check to measure the replacement bodies.

### Catalogue and families

The adapter flattens each record into a fifteen-word descriptor with
path and group spans, kind, digest, byte range, whole mode, keeper
count, grid, source size and joint-key range. K builds ordered groups,
placement requests, array heights, shared model layers and a cumulative
budget per group. It writes ordered catalogue records with the asset
writer. It also merges declarations into one row per handle, sorts
physical records by digest, and writes the ledger and path text.
Rust still supplies the held records, marshals settings and renders
diagnostics. The bundle driver asks K to allocate two catalogues and
produce family record ranges, then uses the asset encoder and decoder.
The oracle checks corrupted catalogues and missing or reordered records,
and compares a two-family textured model against stock Rust natively.
The latter comparison and all twenty complete texture chains passed.

### Admission, layer matching and binding

Inputs for collisions include both FNV collision pairs from names.rs,
a repeated second declaration and a deliberately missing independent
picture. Without that missing picture, the IdsUnchecked mutation
reaches a stock writer assertion E0831 rather than returning refusals.
The ordinary integration tests still use the original inputs. The
layer vectors call the original private join with a pair of real
Aseprite sheets, including missing channels and changed tag bounds.
The layer transfer mask, conflict class and first disagreeing row are
compared. K binds the chosen mesh to one skin per mesh and reads the
accessors in node and primitive order. The mixed workspace including
these changes passed 113 tests, 3 ignored. This still uses Rust clip
drafts, projected trees, owned Rust containers and error messages.
Mixed runs of all active cases are distinguished from differential
coverage. For example linked.rs inspects Cargo edges only, and the
ignored external model and Brotli cases did not run.

### Cache transaction

The path work queue uses the last hash separator for rectangle
declarations and removes duplicate requests before decoding. Memo
keys use a legacy Rust Debug tuple of settings. K emits the complete
tuple, including UTF-8 names and negative pivot formatting. The fixed
escape table is generated once by oracle/escape.rs on the pinned Rust
toolchain. It contains 917 ranges. It is committed as K. No Rust
generation step is needed for a K build. The three-arm comparison
passed 36 cases covering tuple spelling, bundle workspace sizing and
output byte ranges. Channel and transaction tests are separate.
The latter use cold, partial and warm memos with duplicate requests
and a code-only declaration.

### Memory and diagnostics

The new picture path held 764640 bytes on the 2 by 1 PNG memory test.
The largest downsampled level was still live alongside both complete
chains. K now asks for zero intermediate chain bytes in RGBA mode and
writes after the header. Compressed output still requests both.
The glTF consumer no longer builds a second Rust JSON tree. It passes
tape offsets to K for each lookup, child list and scalar conversion.
Simulation clip bytes for disk and clip comparisons share the same K
writer. The 60-case getter, timeline and palette replay and the
47-case transaction, disk, simulation and channel replay passed.
Fit text uses a local four-place binary32 formatter. After multiplying
the significand by 10000 it rounds ties to even, or doubles in decimal
for large integers. The 37 fit and formatting cases include negative
zero, subnormal, non-finite and near-integral values.

### Record construction and repeated builds

The small PNG test now passes, with 113 asset tests passing overall,
none failing and three ignored. That mixed run predates make.lsrk.
ab_make_pcm and ab_make_sheet own the decoder and record-writer
sequence. Sheet storage is borrowed across requests for IDAT, raw
rows, pixels, optional border pixels and the final record. A stage
word keeps rectangle sorting and coordinate transfer from being
applied twice on retry. 81 focused records passed on update 6.
A mutation of the failed joint accessor check survived the valid
arm fixture. The extended replay compares that fixture and two
missing accessor failures from the stock reader.

A batch mutation build copies the function with the fault and all
transitive callers under a private prefix per seed. Each exported
test must detect disagreement with at least one stock vector. The
same vectors run without faults first. Reusing identical callees
avoids recompiling the same parsers dozens of times. If the build
or tests fail the driver tries every mutation on its own.

### Index and geometry

The source index uses the first duplicate for a raw file read and
the last for an asset. It retains sidecar input order and sorts notes
after formatting. Test paths include a prefix pair whose lexical order
changes with the suffix. Image references sort by path then colour.
Nine file index and exact-capacity simulation cases passed together.
The source index mixed adapter compiled as Rust metadata. The
geometry driver now owns mesh validation before node admission,
resource sizes, vertex conversion and EXAR writing. Fifty-five
geometry and fit cases passed. The fit test refuses a destination
one byte shorter than the published capacity.

kmutate also missed the fast uncompressed path and the last mip
count check when only KTX cases were selected. oracle/textures.rs
now compares the complete PNG request sequence against stock output,
including the loan size for direct RGBA and the return code for Z1.

### Reading animations

K validates unused samplers before looking at individual channels.
Each channel writes a span in the arena of fourteen-word keys. The
root span is transferred to simulation storage without modifying
subsequent channels. Equal-time markers keep their original order.
The fixture module calls the original private reader with an identity
root and one translation, including two simultaneous markers. Twenty-one
variants passed, including bad targets, a repeated channel, bad marker
times, unused bad sampler data and missing or inconsistent output.
Rust still constructs the private Clip from those checked values,
counts debug allocations, and translates the error locations.

The earlier 1601-vector differential passed all three arms on 335a4d45.
Of 62 mutations, 61 produced an ordinary mismatch. The remaining
mutation changed a publication ID and trapped in the grouped check
(slice.set(12) out of bounds with length 12). Its isolated run failed
eight out of ten publication cases. The runner now isolates just the
inconclusive probes after a complete batch report. If the summary is
missing, it isolates every probe.

### Counts after compiler update 6

The 1601-vector snapshot at 3e87a8e1e was measured in stages under
335a4d45. The joined source has the same SHA-256 in the proof,
three-arm, mutation and supplemental harness directories. The optimized
collector linked to the stock debug rlib regenerated all 1601 rows
unchanged. Both Lean targets reported 689 functions, 4180 approved
sites and 4738 residual sites. Four million generated comparisons and
twenty complete texture chains plus the dual-family bundle passed.
The extended native texture driver also checked direct record loans,
the unencoded pyramid and every full PNG encoder including Z1. The
newer 54-case diagnostic comparison covers the KTX2 refusals, format
mismatches, invalid size, truncated chains and transcode failures.
The 1680-vector development corpus includes those comparisons.

The 1601-case wasm suite failed four test helper cutpoints after
6101/11506 sites. The joined library itself passed on both targets.
I split the byte loads and transaction search out of these replay
helpers. The mixed 1626-vector generation passed all 113 active
asset-bake tests with three ignored. The development corpus now has
1707 cases. K requests the walk and preparation operations separately
from publication, emits the simulation Clip bytes directly from
the parsed channels or sprite timeline and handles the texture
messages. 11 directory cases and a separate 95-case set including
tag and motion wire comparisons passed all three arms. The Rust
projection still handles storage, public Clip decoding and mapping
some error payloads onto Rust strings.

### Clip bytes, variants and error text

The first reduced wasm replay after the 1601-case failure cleared
bundle, publish and sheet construction. The file index and transaction
output comparisons still failed. Extracting both loops from the loan
setup left 72/72 cases passing in the reduced wasm replay. No assertion
was removed. The new corpus has 1821 rows. A separate 143-case
three-arm replay compares fact masks, memo collision order and six
variant configurations (including the stock catalogue trailer) and
requires the sheet planning allocation event under RefusedAfterHeld.
The next 155 cases passed on all three arms and compare sprite and
model refusal text, binding, layer, timing and WAV messages. The
normalization error uses base_display from the unchanged snapshot.
The tagged clip writer compares each step and track as encoded by
the Rust Clip writer. The new K memo projection keeps the last update
for each key. The adapter now supplies Rc and public map storage.

### Dispatch and physical allocation

The source and image loops now consume requests from ab_next_job. A
model-reference failure ends that phase only after the remaining
models have been inspected. Variant failure skips the rest of one
picture, preserving errors for the next picture. A new set of 56
focused comparisons passed across the three builds. The next 172
comparisons include these plus the failure text for sheet layout,
bundle checks and facts. kmutate found a short-buffer return in
ab_fact_error could change to true undetected. The helper now probes
each of its three short loans independently. The animation debug
meter charges the capacity that the host actually obtained.

### Whole-name admission

ab_admit_names scans declarations and references together, skipping
code-only names. It borrows the sorted input index, the setting for
each file slot and an offset tape of rectangle names. It returns
ordered diagnostic rows including the name split and the conflicting
rectangle. The adapter projects the original locations and passes
candidates to the existing K suggestion search. New comparisons use
the unmodified bake with its NearestNone seed so that the suggested
name cannot obscure a change to the underlying fix.

The 1821 case suite exposed a limit in the replay helper. The real
skinned arm was 35955 bytes and the normalization fixture only
allowed 2048. All arms returned false before the call. Allowing
36000 bytes retained both length and byte comparisons. That test
and the new declaration cases passed in a 71-case run after correcting
argument order in the new admission probe. The working corpus has
1887 cases. The base files used by the join are identical in snapshots
006 and 007. The new clips-generated math definitions also contain
shader sources. The join leaves those unused functions out.

### Rig storage and additional checks

ab_rig keeps the source-node offsets in a local Arena[u32]. It writes
the rest pose, root sampling rows, name bytes, parents and original
node indices directly into loans consumed by the palette builder,
animation reader and record encoder. This removes both the Rust
hierarchy and the second RigNode vector. Only the original private
unit tests need a RigNode input projection. ab_rig_charge accounts for
the base record before preflight. A 74-case focused replay passed,
including the skinned pose inputs, absent animation list, sampler
fault ID and missing textured bundle record. The last three improve
observations that kmutate previously missed.

The scratch bridge has a negative control. Setting AB_ORACLE_SKIP_K
in a fresh test process returns a dedicated failure from every
generated Rust entry before it reaches the C ABI. The ordinary tests
run first with the variable removed. The harness requires an actual
failed Rust test and that specific failure in each selected binary.

For the per-file mutation sample, oracle/mutations.tsv preserves the
last recorded run for each file. The compiler windows are reconstructed
from the run timestamps and the updates observed in this lane. Over a
rollout, the recorded interval names both possible compilers. kmutate
does not emit the pin per fault. Two samples per source do not cover
all possible mutations. A follow-up column describes added observations
and does not recategorize a previous survivor as a rejection.

### Five additional generated inputs per iteration

A second seeded driver in oracle/grammar.rs linked the same native
library as the 1887-case build. Each series has one million inputs.
The fixture packer preserves the reference JSON tree order, field
names and binary64 bits. The manifest comparison includes group order,
settings compare the complete Rust structs, and the KTX2 comparison
includes the output bytes or the full public fault. A prefix-heavy
KTX2 distribution exercises relatively few successful decodes.

| Entry | Accepted | Refused |
|---|---:|---:|
| settings | 371255 | 628745 |
| manifest | 330204 | 669796 |
| JSON | 480336 | 519664 |
| glTF document | 146004 | 853996 |
| KTX2 | 6957 | 993043 |

The check also regenerates every debug escape boundary on the pinned
Rust toolchain. Its output matched escape.lsrk. The native K library
can still be built without any Rust source.

### Admission and budget refusals

The 1887-vector snapshot passed the three-arm test and the wasm run.
Both Lean targets checked 761 functions, 4889 approved sites and 5178
remaining dynamic checks. All 82 seeded changes were detected. One
publication change trapped in the batch. Running its original positive
assertions against the mutated implementation also failed. Nine
million generated native comparisons, 20 full texture chains and a
complete textured dual bundle matched. The generators use bounded
distributions and do not imply full input coverage.

The next rig build passed all 113 active asset-bake tests with the
mixed adapter. Three tests stayed ignored. Compiler update 7 provides
a JSON status for each test. The runner now rejects incomplete entries,
missing tests, extra tests, wrong counts and fuel exhaustion even on a
negative control. The numeric-name mutation of ab_rig survived ordinary
importer inputs. A new direct check mutates the private tape after
node validation so this branch is observable.

The sidecar driver now takes its load, retain or refuse decision from
ab_import_action. ab_bake_issue supplies fault IDs and messages for
those choices, collisions, manifest limits and model references. The
first 31-case run passed 29. The pool branch wrote "layers of the"
where both the nearest and linear errors required "layers for the".
The group message still needs "of". Changed the pool branch alone.
ab_deliveries checks the whole asset set first, then every manifest
group in order, including duplicates. Its lookup preserves the
reference's repeated prefix and trailing delimiter removal while the
rendered message retains the declared spelling. Integrated behavior
is still subject to the typed loan and control limitations below.

### Ownership limits

The closest direct translation of the bake cache would have a record
holding a digest and a Slice[u8]. Laser reports LSR1001 for the stored
view. A function returning an Arena[u32] builds a native library but
the binding generator writes "C only. No Rust ABI for take_rows." The
reduced programs and diagnostics are in the lane's BLOCKERS.md.
Temporary arenas and numeric tables work inside a call. Anonymous
offsets alone cannot preserve the identities of separately allocated
records across memo hits.

The scratch driver therefore retains Rust objects by slot. A complete
replacement still needs a K session that can retain, reborrow and
release independently held buffers, including error and allocation
failure paths. The native library contains the ported passes, not a
single autonomous replacement for the public bake. An integration
success would still leave this ownership gap. Host work includes
recursive walk state, allocating and projecting sheets, explicit
reserve failures, some scene locations and yielding the original Rc
objects on hits. The two examples still need a Rust producer for the
record stream. Neither the limits on returning an arena nor the view
restriction explains all of the remaining Rust. Some transitions and
diagnostic formatting simply remain in the adapter.

The math definitions used in this run match the unchanged indexed
clips dependency in 2c61c77f0c. A subsequent sync, 304802b2f6, changed
two math guards in that upstream copy. Keeping this run pinned makes
its source hash reproducible. No shared type was edited.

### Checking compound conditions

A sample mutation report identifies a changed operator by line and
spelling. A single line can have more than one occurrence. For example
ab_motion_id accepts codes 13 and 17 as sampler faults. Comparing the
ID returned for 13 exposed a change to the first equality alone. The
new private tests cover 17 and the next ID as well. The bundle entry
now has a misuse test that changes only one of five valid arguments
at a time. The two added checks run together with two original vectors
for list absence and a missing bundle record under ./check.sh internal.
They passed on all three arms and do not add four cases to the corpus.

### Verification on compiler 3214567e

The same joined K on native64 and wasm32 verified with Lean. Each
target has 772 functions, 5016 approved sites and 5253 remaining
dynamic checks. The 1919 cases matched on native O3, ASan/UBSan, Pilot
and wasm32. Of the 88 seeded mutations, 87 gave a mismatch in the
batch. The publication ID mutation trapped on a 12-byte slice at
offset 12. Eight of ten original assertions failed on that mutation
in isolation. A trap cannot serve as a passing batch result.

The pinned Rust rlib regenerated the corpus byte for byte. The nine
million generated comparisons, 20 full texture chains and the one
textured dual-family bundle all matched. The four repeated mutation
samples for animation_text and bundle_text now fail. Since the
per-file sampler only records a line and token, we also probe each
possible column on selected older lines with repeated operators.
The sampled per-file results retain their own historical counts.

The sync at c8715c1732 added eight clips modules. The new modules
are copied unchanged and outside the build list. Named draft,
directory, sampling and walking are distinct from the low-level
indexed curve operation in proof_fallback. The underlying stand-ins
are still required for this join.

### Repeated operator positions

The snapshot of 130 sampled faults across 65 implementation files
records 109 refusals and 21 historical survivors. Four are equivalent
for the reasons in mutation-survivors.tsv. The native driver checks all
20 full chains including direct RGBA and ASTC transcode. Two additional
private checks target picture_bake. The PNG loan test checks that the
plain RGBA request does not reserve a second mip chain. A one-block
test observes the terminal size check. Both cases passed and the same
two picture_bake mutations were rejected on repeat.

For the remaining 17 lines, oracle/followup.py tries every column
with the same token, 30 in all. The batch detected 22. Two more
trapped. Removing the output offset guard failed 3/3 original tests,
and removing the reversed file span check failed 3/4 in isolation.
The first isolation script stopped at "assert src.count(guard)==1"
because a second file used the same expression. Scoping the edit to
sources.lsrk fixed the harness.

Six substitutions produced the original answers on public vectors.
Three involved the inventory workspace guard. Two used <= instead of
< for exactly sized order and scratch arrays. The last wrote a KTX2
prefix before returning false for reserved status 100. The additional
private checks require an early refusal on each individual short
workspace, accept exact schedule storage and observe the first byte
of the reserved-code scratch buffer. All three positive checks passed.
All six isolated substitutions failed those checks. The public error
for the reserved status was unchanged. This last observation concerns
a private write, not a change to what callers can publish.

The check was run in stages to share the machine. The diagnostic
programs regenerated by the committed runner were byte-compared with
the actual inputs to laser test. The build and comparison commands
are recorded in evidence.json. Counts from these follow-ups overlap
the historical sample and must not be added to it.

### Integrated result and scope

The stock and integrated asset-bake suites each passed 113 tests with
3 ignored. The updated bridge also passed 211 dependent scene-text
tests with 2 ignored. Only the dependent package's test optimization
level was raised to 3. The watchdog, stack, assertions and source
files were unchanged. The previously timing-out million-include test
passed. The generated binding control substituted failure 771901
before the FFI call. All six selected asset test binaries failed with
that sentinel, with 36 reported occurrences. This checks participation
by K in these binaries. It cannot establish that all behavior is K.

The result is 24 rows at rung 2 and 22 at zero. The former include
9 complete source files, 14 partial source or example files and one
replayed test file. Twelve other test files ran through a mixed
adapter. Ten have no independent runtime evidence, include skipped
cases or supply fixtures. The assignment covers 46 files and 13581
lines. The reference test sources, vendor copies and generated
bindings are excluded from implementation size.

The repository check wrapper initially reported 5 failed checks in
61.98 seconds. Its repeat completed the caps and issue checks but
reported "LLP references and metadata: spawnSync python3 ETIMEDOUT"
and "2 check(s) failed in 60.05s." All four component checks passed
individually. The last ref-check processed 337 LLP documents and
2371 references in 66345 files with zero errors and zero unchecked.
