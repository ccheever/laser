# FX port study

Division uses the high-word remainder and consumes five more bytes. This keeps
the low quotient and phase without u128. Compare 200,000 alternating quotient
and remainder calls, varying both words and divisor. Alternate order for ten
pairs, including cold calls. Measure the whole loop with black-box inputs
and checked checksum, including the K ABI. Both kernels use scalar temporaries
and zero heap allocation. No integrated performance claim.

The 120 laws tuples plus 64 seeded inputs matched in all three arms for
both answers. Replacing hi with lo failed. All three variable-divisor
checks remain. See oracle/bench.csv for raw samples. Rustc needed Cargo's
per-package output directories. The harness now takes all library locations
from Cargo's compiler-artifact records.

## Shared particle arithmetic and shaders

The full evaluator supersedes the first division kernel. Both shader text
and all 21 K functions now come from shaders/definition.def via the
unchanged game/math K expansion. The checked-in token files preserve
spacing, with typed suffixes restored once from the pin. The build needs
no Rust to emit K. The earlier baseline only describes the short kernel.
Vendor files are the math join and its data dependencies, plus the frozen
core types. Core sampling was missing at first. The final join uses the
upstream definition. The asset Picture is an opaque u64 here.

The first replay matched the scalar, crossover, division, density and
compaction vectors. The check refused 25 individual edits. Wasm produced
all three matched byte sequences. The expander needs labels for builtins
and the generated calls need trailing commas removed. An early Wasm build failed at 32 KiB of
scratch per buffer and passed at 16 KiB. After the audit the K
assembler streams typed tokens, removing both fixed scratch buffers.

## Content

Compiled all pinned corpus definitions at every rate and atlas size.
The differential compares specific refusal messages through the status
dictionary, hashes each accepted payload and checks each reach component.
The integrated tests compare the complete payload bytes. A
mutant allowing cell == cells survived on explicit runs until the added
Cell(1) case. Mutation batches now retain the original definitions and
clone the edited call paths for individual Wasm execution. A passing
mutant or a trap fails the check. The Rust constant sites require a
mechanical expression lowering because rustc rejects foreign calls there.

## Persistent state and boundaries

Each ring or trail has its own K arena. The portable and native joins use
the same index operations. Marker history is distinct from actual values.
An unchanged sample can advance the horizon without materializing another
value. A fill keeps the tick that justified it, so restore can invalidate
a fill even when its own tick survives. A displaced sample can still be
needed as an interpolation anchor. The trail is a circular queue with a
separate visible suffix. The portable checks compare the ordered bytes,
deadlines, horizon and four birth queries after each of 104 commands.
They include a retry, reset, equal ticks, gaps, breaks, unchanged samples,
density-only sampling, a generated high-word sequence and saturation.

Each dynamic table has a separate owner. It validates before appending
each row, rolls back a short allocation and uses the stored tag for lookup.
The native session API takes a mutable borrow even for a read message.
A Rust RefCell broke the panic tests with E0277 (RefUnwindSafe). A Mutex
around the session restored the required unwind boundary. Rust stores
the immutable typed view, names and the caller's frame slices. The
resolver uses a K cursor over opaque typed references. Frame validation,
selection of region mode, relative offsets, record serialization and
installation errors are K. Publication transfers the typed view and
the corresponding packed payloads together.

A compile-time row needs const evaluation in ordinary downstream Rust
macros. The expression lowering consumes frames, effect, builders, minify,
gd_utf8 and gm_matches directly. Its numeric intrinsics map to Rust
operations. Compile-time fixtures and runtime native rows are compared by
the unmodified constant_content tests. Single-field projections, macro
syntax, component registration and construction of the constant arrays
stay in the adapter. The direct minify inclusion goes through native K. The
constant module is retained for game/2d declarations. The two
Compiled methods which return reach and payload have a runtime-only
interface in the adapter. Exact Rust const API parity is unresolved.

## Dependencies and friction

The local upstream merge at a4758abd supplied core/motion/sampling.def.
It matched the earlier stand-in byte for byte. Both expansion and shader
assembly now use the vendored file. An initial stale emitter path gave
ENOENT for shaders/sampling.def and was corrected. Math definitions,
the shader parser, math K and data helpers come from game/math and its vendored data.
The immutable core type catalog and asset/lib.lsrk are included unchanged
for reference. FX borrows the owner's two scope words and instance key
or the entity pair. It transports Picture as an opaque handle. No asset
loader runs in FX. Admission uses base snapshot 006 text.lsrk for byte
ordering. K supplies its own ring, queue, pinned unstable permutation,
saturating tick arithmetic and record layout. The math port supplies
the elementary functions. No external Rust dependency is used for them.

The integer-record import update cannot carry the nested floating-point
pose in FxEntry, nor the record-valued interpolation calls. The join in
order is still required. Arena lacks as_mut_slice. The native join
specializes only the history container. The generated session owns
allocation of the outer handle. Native ownership and cleanup are tested
by integration. Lean checks the portable IR and leaves native lowering
and host loans trusted. Wasm uses caller-provided history storage.

The first Wasm export of the history replay failed Lean's cutpoint check
in test_fx_history. Moving the per-step checks and birth loop into
separate functions kept the assertions and passed. The C header called
a vendored parameter signed. Clang rejected the declaration. The native
reading host takes only its two generated prototypes. The generated C
definitions themselves compiled unmodified.

## Evidence and limits

The default check makes a disposable workspace with the entire FX src
directory removed before installing the adapter. It checks every FX
test file byte for byte against the reference. Private history seeds
load via their original test module and can write the mirrored fields.
The three compile-fail examples are preserved on the adapter declarations.
The test cases themselves supply their complete inputs, generated sequences
and assertions in both runs. The harness compares the sorted per-case
verdicts, accounting for doctest line-number movement. The long model
explored 9,361,425 six-event paths in the explicit run. There is no
flattened trace of all intermediate values of this model for Pilot.
Portable vectors supplement the case drivers. They do not serialize every
internal argument from every Rust test. Fixture payload comparisons in
the portable vectors use 32-bit hashes, with exact comparisons in the
original tests. The full digest is checked against Rust on native K and
Wasm. The two small example frames also run under Pilot.

The 129 targeted K edits exercise clocks, forces, drawing, interval selection,
finite checks, atlas bounds, field packing, shader selection, generation
and history transitions. A false result must come from the same replay
as a passing control. There is no claim of exhaustive mutation coverage.
In particular maximum-length foreign slices and
every combination of competing errors have limited evidence.
The admission port follows the
pinned unstable sort's cyclic partition for Candidate, including tie
permutations. It uses a bounded explicit stack and falls back to
heapsort after twice floor(log2(n)) partition levels. Reverse and
sorted inputs take linear time. Recheck the permutation on a toolchain
change. The history mirror copies capacity-sized
images even on unchanged input. The logical work counters count K
entries and visits, excluding view copies. The public trail constructor also accepts
lifetimes outside the table validator's range.

## Direct constructors and refusal order

Two differences emerged on inputs beyond the normal table path.
The old history layout narrowed trail lifetimes to u32. K now stores
the high word in the trail's unused ring anchor slot. It handles
ceil(life) through the u64 saturation boundary and refuses the inner
addition of one on overflow. The outer tick sum still saturates.
The 48 Rust cases compare retention and deadline after cloning,
including NaN, infinities, subnormal life, both sides of 2^32 and
the last f32 before 2^64. The adapter reproduces the overflow panic
with the original message.

The region writer originally required four records. Rust patches
the last word of the third before invoking the resolver. Zero through
two records panic before the callback. Three and four succeed. The
five cases check callback count, publication, offset and final length
in both the portable replay and native integration. K checks span
arithmetic before indexing and rejects a run longer than u32::MAX.

The corpus includes conflicting errors in clock, shape, spacing,
atlas, slot count and lifetime, plus simultaneous look errors. The
Rust refusal dictionary determines the expected diagnostic. In the
period bound check the interval numerator q is below 2^24. If q
exceeds the required step count there is one group. Otherwise the
period is below twice the required steps, at most 1,843,200. Thus
the final period cap cannot be exceeded by an otherwise valid row.

## Raw baseline

oracle/bench.csv contains ten alternating pairs for each optimized
workload. Both checksums agreed in every pair. Median paired K/Rust
elapsed ratios were 1.245 on 200,000 division calls and 2.788 on the
2,880-slot frame. Frame times ranged from 1.31 to 4.35 ms for Rust
and 2.22 to 8.93 ms for K. The shared benchmark child peaked at
10,752 KiB through getrusage, including possible launcher overhead.
The collector takes Linux KiB directly and converts bytes on macOS.
The measure cannot separate the two languages or workloads.

Median reversed admission times in microseconds on the same host

| Rows | Rust | K |
|---:|---:|---:|
| 1,000 | 5.97 | 7.57 |
| 5,000 | 25.66 | 31.14 |
| 10,000 | 55.44 | 71.31 |

These samples exclude constructing the inputs and verifying the result.
The K call returns a permutation and prefix count. Rust returns a mask
and reorders the actual rows. Rust adapter view reconstruction is outside
this measurement. The checks compare every ordered owner and mask bit.

The division kernel uses no heap. The K example uses fixed scratch for
content and reports, while Rust builds a one-row table. Native C uses
-O3 with contraction off. Rustc uses -O and checked overflow. For division and frame, timing
includes the public K call and checksum, excludes clock reporting and
memory sampling, and was collected on a busy shared host. No shipping
change or speedup claim follows from these measurements.

## Checked result on the current pin

Compiler 9d7587d8 verified the portable module with 1,280 Lean-approved
sites and 607 residual sites. All 40 groups matched in optimized native, forced-check
ASan/UBSan, Pilot and freestanding Wasm. They include 184 pairs of
quotient and remainder answers, 36 density, 180 motion, 96 draw, eight
compaction, 2,312 content, 104 state transitions and 80 particle cases,
plus constructor, budget, limit, frame and shader checks. The complete
WGSL text was 11,101 bytes and local was 6,826. The reading digest was
89cfa4cc9ce34682. The original and integrated runs each passed 102 FX
tests, and the integrated Lantern Field run passed 27, including both
ignored timing cases. No failing verdict remains.

Thirty files have rung 3 evidence including two partial rows.
The public minify module has partial rung 2 coverage. The two unchanged Rust examples
run through the adapter. The reading_wasm host cdylib test exercises the
Rust exports. Independent Node execution exercises the actual K Wasm.
The standalone minify inclusion calls the runtime ABI. coverage.csv uses
wc -l for every pinned source. The 31 files have 5,415 newlines,
31 fewer lines than the original inventory reported. Generated code and scaffolding receive no line credit.

## Update 2 audit

The nine flags in SILENT-FINDINGS for game/fx were classified as false
alarms upstream. The new compiler resolves all calls in the joined module,
including the generated particle definitions. Each build now checks that
the committed definition.lsrk matches the expansion exactly. No dynamic
eq_at, i64 slice, duplicated top-level name or nonzero arena budget was
present. The inline arithmetic literals in vendor/math are in f64 paths.
The f32 operands here are typed locals or explicit f64_to_f32 calls.
Use a 1 MiB Wasm stack for the nested shader fixtures. The 14 original
differential groups passed before these changes with compiler 378c10b8.
The portable test now compares the harvested Rust bytes with committed
files in oracle/vectors as well as running the K answers.

## Frame callbacks

The open resolver now uses fx_request and fx_complete. A request
selects a row and frame, patches the offset once and records the
pending record count. A stale completion, wrong byte width or repeat
request is refused. K copies the 48-byte reply and advances the cursor.
Only the opaque user function and Vec storage are on the host. A tail
view of a mutable K slice lost edit permission (LSR0105), so fx_region
takes the byte offset beside the original loan.

## Look value edits

Native fx_generation_edit owns every Emit field update including the presence
bits and the two halves of each tick. The two component tags come from
the K declaration list via Wasm. Rust maps those tags to type names
for the core registration macro and converts the typed value arguments.
The 16 public Emit and Trail::of methods lose const qualification in
this adapter. No generated Rust expression implements these builders.

## Text entry points

The adapter exposes the native compact and text ABI to runtime callers
through runtime_text and the standalone minify.rs inclusion. The public
const-compatible minify module still uses the mechanical K lowering so
the unmodified 2D producer can build its static shader. No shader output
is substituted for a call to compact.

## Static rows and frame storage

The 18 style edits and shape and picture construction have direct K
tests. Their public const builders in the adapter execute generated
Rust expressions. The native table path calls compiled K to materialize
the explicit frame tag. Compiled K chooses fresh versus cached work
during installation. fx_stage increments the cursor and sets the region bit only after
success. A short payload, invalid rate or failed cached installation leaves
the cursor unchanged. The typed adapter exposes the original macro syntax
and supplies the row at that index. Its Rust const expression forms are
generated from the same functions. They run when called, including during
Rust constant evaluation. The precomputed table contains only the rows
that the Rust API itself declares constant. The native installation path
uses fx_stage with cached set and never recompiles an accepted row.

Native probes run both the regular owner and a build with a budget of
320 bytes. The latter must refuse a larger ring, roll back to zero,
then accept an 80-word trail. A two-row table in a separate arena must
undo a partial third append and still have exactly 78 words. A stale
image length must leave the caller's bytes alone. These checks exercise
allocation failure independently of machine memory pressure.

## Dependency snapshots

The math expander is the unchanged snapshot at ac9080144. The shader
parser matches game/math/shader_fns.lsrk at f871cbfb9. A decimal literal
at byte zero is refused. The complete asset file matches upstream at
f426f6ccb. It is included for the handle boundary only. The three data
files are the unmodified game/math dependencies at the game/data
revision in vendor/data/SNAPSHOT. The build compares these files to
their sources in this checkout and records their SHA-256 digests. The core
sampling and type files match the integrated checkout. Base 006 supplies
base_compare. The check compares the exported base_case
on the entire Unicode scalar range with pinned Rust, including the 41
mappings missing in the previous snapshot. The field, history,
text and region adapters check external span lengths before narrowing
to u32. Tick halves intentionally use truncation and a shift.

## Compiler update 3 and audit controls

The compiler changed from 378c10b8 to 2f0700f0 during the audit. The
new run passes the Wasm stack budget in one linker argument. The same
typed f32 locals work on both pins. Floats in shared records still
require the existing join. The numerical oracle uses the vendored
game/math implementation, with no platform math calls added here.

A seeded native test composes the names recognized by the minifier,
near matches, split operators, Unicode, whitespace, controls, empty
strings and full buffers. Rust supplies compact and text directly from
the unmodified module. Both output length and all bytes must agree.
Short outputs and malformed prefixes compare K's refusal to a caught
Rust panic. An additional 50,000 malformed UTF-8 compact calls must
leave the destination untouched. The generator reports the first mismatch. A separate
negative control in the disposable workspace returns neutral scalars
from generated K bindings, leaving constants and integration tests in
place. The check requires a verdict for every FX test and specifically
rejects a bypass that still passes the emitter history test.

## Compiler update 4 and the second audit

The original switch regression allows equal consecutive values. A
neutral implementation therefore passed it. The portable probe reads
the exact 136 original phase results in motion.bin, checks each bit
pattern and requires each 17-reading interval to advance. The scratch
attribution example separately checks 180 readings against the native
entry counter, including a run with the actual Rust implementation
substituted behind the same public function.

The three sort mutations the native comparator already detected now fail
the portable test as well. Ten lists in sort_edges.bin preserve every
original index, including those past the accepted prefix. The 217-row failure tests
the recursion depth limit. The limit controls when heapsort takes over.

The public const boundary remains partial. The additional declaration
probe compiles constants with unmodified Rust, then builds the same
values through native K. It compares style and trail words, seven
metadata words, all 192 packed bytes, three reach components, both
emitter generations and Trail::of. The text generator checks the
generated const adapter on the same inputs as the native K comparison.
The const translator now follows calls from the adapter so unused
region, lookup and restore-depth functions are absent.

## File mutation audit

The 14 local implementation files were each checked with kmutate,
seed 1, using the default 40-edit sample. The declaration file types.lsrk
had no eligible edits. Every unchanged control passed. The command
joins the copy, replays the committed vectors and runs native forced
checks. For reading it also compares the digest. For owner it uses the
generated Session, boundary vector and the limited-arena test.

The first bypass experiment returned success from fx_stage without
moving the cursor. The constant frame test did not terminate. The
current control returns the invalid-clock status there and zero values
elsewhere. It runs the whole suite and requires that the emitter
history test fails. The harness restores both generated modules.

Update 4 used the expanded probes from the start. Of 520 seed-1
mutations, 509 failed without a timeout, two hung and nine returned
the same answers. No outer kmutate timeout occurred. I reconstructed
the two hangs separately and verified both 20-second inner timeouts.
Disabling the pivot stack’s first child selection at admission.lsrk
line 46 prevents progress. Changing the owner rollback condition at
owner.lsrk line 18 keeps it popping from an empty arena.

Each survivor recheck reconstructed the edit from the seed and source,
verified the file, line, original bytes and replacement, and reran
the control and mutant. All nine results reproduced. The raw edits and
explanations are in oracle/sweeps, oracle/rechecked.tsv and
mutation-survivors.tsv. types.lsrk has a header-only report.

## Clean archive verification on 9d7587d8

On Linux x86-64, a git archive of 721d518a2 passed the check with
RUSTUP_TOOLCHAIN=1.100.1, FX_SERIAL=1 and the lane variables removed.
All 130 files in the archived crate retained their SHA-256 hashes and
modification times. The check writes evidence to the work directory.
The standalone reading build also ran inside this archive with
RUST_TREE unset. Both native and Wasm returned 89cfa4cc9ce34682.
No macOS host was available for verification.

Both native owner probes passed. The generated differential matched
one million cases per text entry, including 3,210 short output and
15,268 invalid prefix refusals. It also checked 50,000 malformed
compact inputs. Bypassing the 161 scalar and five owner bindings
produced 81 failed tests across the full 102-test suite. The adapter
workspace deletes the original FX src directory before installing the
typed boundary and generated bindings.
