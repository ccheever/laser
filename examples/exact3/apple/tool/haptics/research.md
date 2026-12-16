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
number and text units of base snapshot 007, the plan types and semantic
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

## Adapter ownership

The coverage table already contained two complete bodies and one replayed
test. The remaining adapter costs were avoidable. Serializing an existing
Value as JSON formatted unrelated data and made K parse it again. The new
adapter lends typed object events and a string window. K checks the spans,
stores the open-object stack, resolves the two keys and orders rows with
the same code used by the document reader. The view collapses numbers,
booleans, null and arrays to the same opaque type. None can be an object
or a path. The host still walks the supplied Value to expose its fields.

Original tests used to receive a second ordered Rust map. They now query
the K frame by name and borrow only the returned path. Rust's Index
trait needs a reference to a type comparable with &str. The test-only
transparent str wrapper uses one documented pointer cast after the
selection bounds and UTF-8 checks. Production code has no such cast.

Private token and file rows remain in the joined unit with the plan
helpers. The join gives access to private checked constructors. No
cross-module record copies, Rust-owned row tables or stored callbacks
were needed. A scratch trace checks that each required foreign call
actually returns before its Rust test completes. This complements the
early-return mutations.

## Evidence and limits

The [recorded checks](evidence.json) include 383 results from Rust
(234 AHAP, 77 selection steps, 33 manifests, 25 links, ten press hooks
and four prefix slots). The 565 core tests add 33 typed replays, 132
precision cases and 17 private checks. Two Swift command lines have
their own native and Wasm entries. Native means optimized, ASan/UBSan
and Pilot. The checker requires three arms and every named test in
each Update 7 report to complete. Node executes the Wasm exports.

The precision oracle calls the original private valid_timing and
Control::validate. It covers both zero signs, both infinities, NaN, f64
and f32 subnormals and finite overflow for start, offset and value.
It compares the rounded f32 parameter and f32 time sum by bits, using
class equality for NaN. It also checks timing acceptance and the full
control error. The public reader takes bytes and exposes no float result.

Generated comparisons use native optimized K on 1,000,525 AHAP inputs
and 1,000,000 manifests. Both the JSON and typed readers check each
manifest. Generated manifests exercise empty and refusal paths before
I/O. Successful reads, symlinks, missing resources, aliases, shared
files and staging use the smaller fixture set. The log vectors replace
the unpredictable temporary directory with $APP.

The independent review found five undetected edits. New cases reject
all five. An expanded sweep also found gaps in duplicate and missing
fields, nested arrays, empty keys, corrupt stage spans and non-object
lookups. The checker now runs kmutate afresh with seed 41 and at most
40 faults per file. Each candidate that passes the fixed cases also
faces sampled Rust results from both generators. The escape table has
no automatic candidates. Rebuilding it from Rust and changing its first
interval independently test the data. See [AUDIT-RESPONSE.md](AUDIT-RESPONSE.md)
for the surviving edits and [storage.json](storage.json) for simulated
storage failures. The host must preserve immutable buffers and return
only the issued cursor. The tests do not cover physical memory exhaustion
or frames above the u32 length limit.

The [combined builds](joined.json) record the six-group archive, the
current full join failure, and the controls described in [NOTES.md](NOTES.md).
Haptics now reads the lead's projected cue constant directly.

## Mixed transient and custom audio baseline

Each optimized implementation validates the same pattern 20,000 times
per process and compares complete result bytes on every iteration.
Seven pairs alternate order. The [raw samples](baseline.json) give
medians of 20.96 ms for Rust and 14.43 ms for K. K took 4.95 to 10.85 ms
less in each pair. Peak RSS maxima were 2,375,680 and 2,179,072 bytes
respectively. Both functions are linked in the executable. RSS includes
the runtime and allocator. The [Rust/Rust control](noise.json) had a
0.25 ms median absolute difference. These samples measure validation
and frame allocation on one shared host. They do not predict staging time.

## Long strings and repeated events

The parser used to unquote each token after the pull reader had already
validated it. Normalization now tracks whether any quoted string contains
an escape. On the plain path, every string refers to the bytes between
its quotes in the normalized arena. Escaped inputs still use a separate
decoded arena. A private test forces an undersized decode window.

Each cell shows median milliseconds for five optimized calls, including
frame allocation. Each returned frame was checked against Rust. Sizes
are path payload bytes, combining marks or custom audio events. See
[before](scaling-before.json) and [after](scaling.json). The earlier
run used tape.lsrk and ahap.lsrk from e8e8008207 with the same compiler.

| Input | Size | K before | K after | Rust in second run |
| --- | ---: | ---: | ---: | ---: |
| Path | 65,536 | 0.602 | 0.235 | 0.044 |
| Path | 262,144 | 1.908 | 0.926 | 0.171 |
| Path | 1,048,576 | 7.906 | 3.730 | 0.700 |
| Marks | 12,500 | 1.086 | 0.883 | 0.184 |
| Marks | 50,000 | 4.948 | 3.635 | 0.712 |
| Marks | 200,000 | 19.651 | 18.113 | 2.943 |
| Events | 3,125 | 1.592 | 0.853 | 1.197 |
| Events | 12,500 | 6.749 | 3.531 | 4.721 |
| Events | 50,000 | 30.784 | 14.707 | 19.533 |

A sixteenfold increase in size took about 16 times as long for paths,
21 times for marks and 17 times for events in the second K run. The
megabyte path and largest diagnostic still took 5.3 and 6.2 times the
Rust median. Rendering the diagnostic expands 400,061 input bytes to
1,400,104 output bytes, including an exact-size retry. The timings vary
with host load and do not establish a general complexity bound.
