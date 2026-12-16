# Vulkan admission findings

## Ownership and arithmetic

The inherited five functions compared 461 Rust vectors in 45 K tests.
The expanded port checks the limits module, typed native command prefixes,
render and compute reflection, and draw state. Local arenas own pass slots,
staged size and sampler overrides, presented IDs and distinct attribute
locations. They drop on return. The device lends space for a reusable
snapshot. K determines usage combinations, row insertion, replacement,
failed-query suppression and lookup. The synchronous host loop still
enumerates formats and invokes the device. Reflection minima are folded
into a sorted prefix of the caller's triples, with a maximum per key.
The runtime adapter materializes that prefix as the concrete BTreeMap
required by src/resources.rs. Linear lookups and in-place insertion can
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
texture refusal strings. Other command and pipeline vectors compare
reason classes and prefix length, so different text within a class can
escape detection. No additional external library was introduced.

## Replay and misses

The release oracle links exact-gpu-vulkan and stages the private source
modules in scratch with an inert context. Queries return fixture properties.
The Rust preflight, shared validator and whole-check controls remain
the oracle. The replay compares status and every word of each loan.
The 316 prefix vectors report 2,029 successful native command visits in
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
to one mutated library at a time. This samples 40 mutations per K file.
The unchanged source runs on all three laser test arms plus Wasm32.

## Integration limits

The aggregate stages sibling modules and reconstructs just the schema
and native_result imports. K supports shared record loans, but the join
currently removes other imports. See NOTES.md. The flat snapshot follows
GvFormatSnapshot order. Private pass records stay inside the join. The
validated input contract includes correct offsets, lengths and enum tags.
The outer frame bounds checks do not validate nested offsets.

The driver-free oracle supplies the resolved layout, shader, group, sampler,
destination and minimum-size inputs. The runtime adapter replaces limits,
texture and index checks. Ordinary Rust still performs command traversal,
pipeline selection, dispatch and draw handling in that adapter. The live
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
