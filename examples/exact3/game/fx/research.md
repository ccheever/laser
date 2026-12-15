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
per-package output directories here in addition to release/deps.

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
and the generated calls need trailing commas removed. A 32 KiB pair of
shader buffers returned zero on Wasm. A 16 KiB pair passed. These sizes
bound generation of the pinned shaders, not general token compaction.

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
resolver loop and array traversal remain host code. Frame validation,
selection of region mode, relative offsets, record serialization and
installation errors are K. Publication transfers the typed view and
the corresponding packed payloads together.

A compile-time row needs const evaluation in ordinary downstream Rust
macros. The expression lowering consumes frames, effect, builders, minify,
gd_utf8 and gm_matches directly. Its numeric intrinsics map to Rust
operations. Compile-time fixtures and runtime native rows are compared by
the unmodified constant_content tests. Single-field projections, macro
syntax, component registration and construction of the constant arrays
stay in the adapter. The generated Rust const path for minify also runs
when called from the test's direct source inclusion. Its portable K
implementation has separate three-arm and Wasm evidence. The two
Compiled methods which return reach and payload have a runtime-only
interface in the adapter. Exact Rust const API parity is unresolved.

## Dependencies and friction

The local upstream merge at a4758abd supplied core/motion/sampling.def.
It matched the earlier stand-in byte for byte. Both expansion and shader
assembly now use the vendored file. An initial stale emitter path gave
ENOENT for shaders/sampling.def and was corrected. Math definitions,
expander, math K and data helpers match game/math and its vendored data.
The immutable core type catalog and asset/lib.lsrk are included unchanged
for reference. FX borrows the owner's two scope words and instance key
or the entity pair. It transports Picture as an opaque handle. No asset
loader runs in FX. Admission uses base snapshot 003 text.lsrk for byte
ordering. K supplies its own ring, queue, stable insertion permutation,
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

The 121 K edits exercise clocks, forces, drawing, interval selection,
finite checks, atlas bounds, field packing, shader selection, generation
and history transitions. A false result must come from the same replay
as a passing control. There is no claim of exhaustive mutation coverage.
In particular allocator exhaustion, maximum-length foreign slices and
every combination of competing errors have limited evidence. Reference
admission uses an unstable sort. Exact tie order for duplicate owner and
part is unspecified and may differ. The portable insertion permutation
is quadratic on reverse input. The history mirror copies capacity-sized
images even on unchanged input. The logical work counters count K
entries and visits, excluding view copies. The trail constructor assumes
a validated lifetime, as the public interface documents.

## Raw baseline

oracle/bench.csv contains ten alternating pairs for each optimized
workload. Both checksums agreed in every pair. The division loop varied
from 3.18 to 5.57 ms for Rust and 3.17 to 4.03 ms for K. Median paired
K/Rust elapsed time was 1.005. For the common 2,880-slot frame the ranges
were 0.93–1.27 ms and 1.80–2.22 ms, respectively. Median paired K/Rust
was 1.75, a regression. The process high water reached 2,428 KiB for
both kernels together. It cannot attribute RSS to either language.
The division kernel uses no heap. The K example uses fixed scratch for
content and reports, while Rust builds a one-row table. Native C uses
-O3 with contraction off. Rustc uses -O and checked overflow. Timing
includes the public K call and checksum, excludes clock reporting and
memory sampling, and was collected on a busy shared host. No shipping
change or speedup claim follows from these measurements.

## Checked result

The portable module verified with 1,095 Lean-approved sites and 464
residual sites. Fourteen groups matched in optimized native, forced-check
ASan/UBSan, Pilot and freestanding Wasm. They include 184 pairs of
quotient and remainder answers, 36 density, 180 motion, 96 draw, eight
compaction, 2,128 content, 104 state transitions and 78 particle cases,
plus constructor, budget, limit, frame and shader checks. The complete
WGSL text was 11,101 bytes and local was 6,826. The reading digest was
89cfa4cc9ce34682. The original and integrated runs each passed 102 FX
tests, and the integrated Lantern Field run passed 27, including both
ignored timing cases. No failing verdict remains.

The highest integrated evidence applies to 27 rows. The example pair
and the two minification rows remain at rung 2. Minification has an
independent portable replay, but the Rust-facing const functions use
expression lowering. Three integrated rows retain partial ownership
for the Rust-specific surfaces described above. coverage.csv uses the
brief's counts, including the final empty segment after each newline-
terminated file. Generated code and scaffolding receive no line credit.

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

fx_generation_edit owns every Emit field update including the presence
bits and the two halves of each tick. The two component tags come from
the K declaration list via Wasm. Rust maps those tags to type names
for the core registration macro and converts the typed value arguments.

## Text entry points

The adapter exposes the native compact and text ABI to runtime callers
through runtime_text and the standalone minify.rs inclusion. The public
const-compatible minify module still uses the mechanical K lowering so
the unmodified 2D producer can build its static shader. No shader output
is substituted for a call to compact.
