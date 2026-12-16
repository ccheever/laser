# Vulkan admission findings

## Ownership and arithmetic

The inherited five functions compared 461 Rust vectors in 45 K tests.
The expanded port checks the limits module, typed native command prefixes,
render and compute reflection, and draw state. Local arenas own pass slots,
staged size and sampler overrides, presented IDs and distinct attribute
locations. They drop on return. The device lends space for a reusable
snapshot. K determines usage combinations, row insertion, replacement,
failed-query suppression and lookup. K issues the next query and consumes the previous feature result.
The synchronous host loop invokes the device. Reflection minima are folded
into a sorted prefix of the caller's triples, with a maximum per key.
The runtime adapter exposes the prefix through a borrowed iterator.
The scratch copy of resources.rs accepts that representation. Linear lookups and in-place insertion can
cost quadratic time for large inputs. No large-table bound was measured.

For nonzero z, the saturating product of three u32 axes exceeds a u32
limit exactly when x times y exceeds the limit divided by z. The first
product fits u64. Texture mip budgets decrease after checking each row
product by division. The byte and layer operations model the pinned
64-bit Rust build. Wasm32 replays the same u64 byte limits. That replay
does not establish the usize conversion on a 32-bit Rust host.

Admission reuses the lead's unchanged vendor/device/types.lsrk,
vendor/base/006/radix.lsrk, manifest/hash helpers and core conversion
functions. SHA-256 receives canonical little-endian fields for every
vertex layout. K checks stage names, binding compatibility, interfaces,
locations, workgroup sizes and feature masks. K writes the limit and
texture refusal strings, plus exact pipeline and dispatch messages.
The other command vectors compare
reason classes and prefix length, so different text within a class can
escape detection. No additional external library was introduced.

## Replay and misses

The release oracle links exact-gpu-vulkan and stages the private source
modules in scratch with an inert context. Queries return fixture properties.
The Rust preflight, shared validator and whole-check controls remain
the oracle. The replay compares status and every word of each loan.
The 336 prefix vectors report 2,043 successful native command visits in
total. A shared validation refusal ends the callback stream. Zero from
K in that case means the preceding native checks succeeded.

All 103 generated inputs ran as written. In 98 the source shader refusal
comes before pipeline creation. A second set of 98 inputs substitutes
synthetic reflection with matching entry names and layout digests. These
exercise later render and draw paths without baking or executing shaders.
Additional probes include 14 compute variants, 21 render pipeline variants,
and all four frame literals from the two ASTC tests. Inputs stopped by
shared validation cannot demonstrate a later native check. The comparison
does not observe queue submission, resource publication, pixels or lifetimes
across frames. A direct cast of SampleCount originally supplied the enum
ordinal. The first frame comparison caught that mismatch and the oracle
now uses the original conversion to sample masks.

The first mutation run exposed missing coverage of SPIR-V operands and
module boundaries. The expanded fixtures include a non-capability with
operand 9, malformed sizes, a trailing single word and embedded opcode bits.
A zero-length mutation stalled the original cursor loop for 90 seconds.
The scan now counts bounded ordinals and skips non-instruction positions.
Subsequent survivors led to private tests for binding mismatch, snapshot
replacement, diagnostic output and cached bounds. mutation-survivors.tsv
explains each retained equivalence. The sweep links a native replay driver
to one mutated library at a time. This samples up to 40 mutations per K file.
The unchanged source runs on all three laser test arms plus Wasm32.

## Integration limits

The aggregate stages sibling modules and reconstructs just the schema
and a fixed set of imports. The joined check also compiles a scratch
aggregate with the imports of the standalone admission owner. See NOTES.md. The flat snapshot follows
GvFormatSnapshot order. Private pass records stay inside the join. The
validated input contract includes correct offsets, lengths and enum tags.
The outer frame bounds checks do not validate nested offsets.

The driver-free oracle supplies the resolved layout, shader, group, sampler,
destination and minimum-size inputs. The runtime adapter replaces the limits and pipelines
modules, index check, pass tables and several staged lookups. Rust
still traverses commands, resolves the validation view, handles draws
and retains the staged render and compute minimum tables. The live
queue, registry and object owners have yet to expose the needed views
to a single K owner. A callback with frame-local Rust borrows cannot
retain an arena from a completed K invocation.

The first adapter placement failed unsafe_code_stays_in_the_ffi_module.
Including the generated ABI from ffi.rs fixed confinement. Alternating
two workspace copies in a shared Cargo cache also produced
`rust-lld: error: undefined symbol: laser_gv_admission_image`. The overlay
has its own build-script name and codegen setting. Tests run unchanged.
Unused import and dead code warnings remain in the scratch adapter.

## Baseline

The paired transfer-footprint run in oracle/footprint.csv included FFI
and used one process. Nine pairs of 250,000 evaluations returned checksum
445564996179040. Median batch times were 1,556,486 ns for optimized Rust
and 4,510,803 ns for release K. Linux reported 11,520 KiB peak RSS for the
combined child. This early baseline covers the unchanged footprint function.
It cannot isolate allocator costs or predict whole-frame performance.

## Update 7 follow-up, preflight.rs

The K ABI now edits a six-word-per-row persistent storage loan. A call
reconstitutes the current table with GvObjectEntry or GvPassBinding
from the shared sibling modules. The table owns assignment, readback,
changed generation and offset detection, replacement and duplicate
presents. The scratch Rust callback uses these operations for its
modules, sizes, samplers, presented set and three binding namespaces.
The original queue still owns the live object payloads. Shader lookup
compares the complete 256-bit key and returns a one-based borrow into
the immutable registry. The presentation check imports GvSurfaceEntry
and GvOffscreenTarget and preserves the priority of a live surface.

The first sweep missed the storage-error return from the position helper
and a live-only destination table. A wide key and a table with no
offscreen rows now expose those paths. The repeat sweep rejected all
40 maps.lsrk seeds. The earlier seven files keep their recorded runs
and pin. Their original test and vector digests are checked separately
from the new probes. The initial rerun on this pin still passed 161
K tests with the original 1,573 vectors.

The release generator takes the SPIR-V decision from the pinned manifest,
the key answer from a Rust BTreeMap and the viewport block from the
original preflight source. One million inputs per path cover malformed
word counts, every key byte position and viewport bit patterns including
both signed zeros, infinities, a NaN and a subnormal. Each compares
the exact integer disposition. Viewports additionally compare the
unchanged input bits and progress word. No floating result is returned.

The negative controls enumerate the compiler's generated bridge functions.
The first returns early. The second runs K under a reversible change to
the return value and substitutes the pinned Rust result before undoing
the change. An unmodified call must pass the challenge and a substitution
must fail it for every exported function. These controls cover the ABI
oracle. Device-dependent branches of the Rust integration still need
execution on a host with Vulkan.

## Limits and host requests

The original host API is synchronous. K enumerates format probes,
consumes feature masks, and orders the optional image queries. The
adapter executes one request at a time and publishes raw fields and
success. Unsupported queries grant no samples. GvFormatSnapshot lacks
the native max_extent.depth member, unused by these 2D checks. The
storage loan covers the full set of 22 format queries and at most
34 usages for each of the 16 image formats. The resource overlay now
uses the same sorted K triples throughout. A second driver compiles the
installed adapter fragments against an inert device, compares them to
the Rust functions, then changes one K answer at a time.

Large SPIR-V modules are no longer packed together. Each module streams
through a window of 65,536 words. K advances to the next opcode and
uses one word of lookahead to preserve Rust's handling of a one-word
OpCapability instruction. The generator uses shorter windows and checks
one million modules against spirv_uses_f16. A private guard checks a
continuation above 2^32. Mutations of the exact header length, cursor
at end and lookahead bound led to empty and final-word vectors.

Layout totals and minimums still pack whole structured inputs as pairs
or triples into a u32-length word loan. Its length is checked by the
generated bindings. A very large input can exceed that limit even when
the source entry count fits u32. This is a remaining R12 gap. The
32-bit host conversion and Rust's checked versus wrapping behavior for
billions of descriptors have no corresponding integration result here.

## Pipeline selection and dispatch

The K decision exposes the selected entry offsets on success and the
first failure's operands on error. K collects reflected GvMinimum rows,
coalesces repeated keys and writes a sorted output. Error cases compare
the public message byte by byte. The original methods supply 156 pipeline
and 29 dispatch results. The image key probe compares 112 combinations
of format, presentation, sample count and usage with the Rust converters
and the original framebuffer selector.

The release generator also calls the original compute pipeline method
on one million names. It varies offset, length, byte values, valid and
unknown names, zero bytes and invalid UTF-8. The live comparison compiles
the original and installed pipeline methods side by side. It covers
valid and invalid compute and image inputs, dispatch caching and render
failure order. The three render refusal buffers in oracle/refusals
are rebuilt from the adapter inputs and the original Rust messages.
The check compares them with the saved data before the mutation step.

The first pipeline sweep missed the absence of a fragment stage and the
case of two distinct attribute locations. Dispatch also needed the
wrong slot, a nonbuffer and an exact-size match. A repeated group now
shares one list across consecutive sorted minimums. A subsequent seed
removed the framebuffer diagnostic. The three render refusals now test
that branch, missing shader and independent blending. Selection still
accepts a view collected in Rust. Eager lookup can change precedence
if the view itself fails before K gets an earlier descriptor failure.
The view and large nested reflection loans keep this row partial.

The shared scratch volume filled during one mutation run and the census
build. The log reported "No space left on device" for both. After clearing
old lane build outputs the same checks could proceed.
