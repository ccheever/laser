# Apple haptics port study

## Reading a pattern

The first thin slice harvested five press inputs at both universal
settings and four prefix choices. These exposed a useful ownership rule.
The K decision can return a slot even when the original Rust function
returns a static string. No intern table or leaked strings are needed.

The AHAP reader uses an ordered token tape with subtree end indices.
Flattened dictionaries need pending keys, duplicates and unknown fields
until their type is known. A map that silently coalesces keys would lose
observable errors. The decoder saves raw integer bits for diagnostics and
also computes the f64 value used for timing. It checks the playback f32
conversion and ordered control points. Normalization blanks a trailing
comma at the same offset only outside quoted strings. The original file
bytes are retained for staging.

A byte sweep initially gave a control-character error inside an array
where Rust had already rejected the root sequence. The decoder now stops
on the opening token of a non-object root. The wider replay also found
wrong ordering of field and variant errors and rounded large integer
diagnostics. The fixes separate structural parsing, typed checks and
semantic validation. Wasm case 16 once read a detached result view after
memory growth. The runner now reacquires the view after every call.

The reusable dependencies are the unchanged pull, JSON, fields, radix,
number and text units of base snapshot 006, the plan types and semantic
source tables, and the stamp confinement code with its shim. The stamp
join selects AstWriter, ast_eq and ast_put with the confined module.
Local helpers implement the flattened AHAP schema and error order, Rust
debug string escaping, little-endian frames, byte-sorted insertion,
Unicode path checks and Swift case conversion. The Unicode interval
table is committed K data. The oracle recomputes it over every scalar for
the pinned Rust toolchain and checks byte equality. No Rust generation
is required to build production K.

## Selection and playback

K reads the manifest, resolves impact aliases and uses sorted cue and
file rows. Each read completion carries its log offset and name. The
adapter executes one operation per request, holds opaque bytes across
calls and discards the job on failure. Replaying a growing log repeats
parsing and validation. Many reads can therefore cost quadratic work,
although no filesystem read is repeated on resume. A pattern naming
itself as a waveform exposed a publication-order discrepancy when the
second read returned different bytes. A regression test now requires
the original pattern to win, matching the final Rust map insertion.

Staging keeps the selection immutable, advances a cursor after each
successful operation and stops at the first error. The host lends plan
predicates owned by other groups and executes the selected filesystem
and process calls. This group does not implement the plan owners, the
outer scheduler, the Swift runtime or device haptics. The unmodified
Swift tests compile their own probes. A separate runner retains both
Rust test bodies and asks K for the arguments, checks every argument
and runs the same Swift programs.

## Evidence and limits

The [recorded checks](evidence.json) include 297 oracle vectors (162 AHAP,
67 selection steps, 29 manifests, 25 links, ten press hooks and four prefix
slots), eight private tests, and two harvested Swift command lines. The
native arms are optimized, checked with ASan/UBSan, and Pilot. Wasm runs
the exported tests in Node. The direct generated comparisons use native
optimized K. They cover 1,000,521 AHAP inputs and 1,000,000 manifests.
Generated manifests exercise the empty and refusal paths before I/O.
Successful reads, symlinks, missing resources, aliases, shared files and
complete staging use the smaller fixture set. The log vectors normalize
the unpredictable temporary directory to $APP.

Early mutation survivors exposed gaps in short output windows, whitespace,
explicit null, short operation storage and truncated file rows. Additional
checks cover each. The retained survey uses seed 41 and a maximum of four
faults per implementation file. The data-only escape table has no mutation
candidates. Explicit faults also exercise timing, path handling, aliasing,
admission, staging, generated source and compiler arguments. This sample
does not prove all malformed inputs, resource exhaustion or every branch.
The shim assumes the caller preserves immutable buffers and returns only
the issued cursor. No claim extends beyond the u32 frame limits.

The [joined build](joined.json) used the lead's combined.build over six
groups and 209 files. The plan projection omits the cue constant. A
byte-checked local alias keeps the same declaration available in the
standalone and combined graphs. See NOTES.md for its proposed retirement.

## Mixed transient and custom audio baseline

Each optimized implementation validates the same pattern 20,000 times
per process and compares the complete result bytes on every iteration.
Seven pairs alternate order. The [raw samples](baseline.json) give medians
of 28.99 ms for Rust and 37.90 ms for K. K took longer in six pairs.
Paired K minus Rust times ranged from -6.23 to +19.70 ms. The high-water
RSS maxima were 2,375,680 and 2,211,840 bytes respectively. Both functions
are linked in the executable, and RSS includes the runtime and allocator.
K pays for the output window and the token and text arenas. The reference
also materializes its output frame. The [Rust/Rust control](noise.json)
had a 19.01 ms median absolute difference on this shared host. That exceeds
the observed median gap. These timings cannot establish a reliable speed
difference or isolate allocation costs. Keep the shipping Rust.
