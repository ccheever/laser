# Projection fields study

## Video flags

The test harness executes the video test body with a recording call
around the private Rust function compiled verbatim from the pin. It
links the unmodified engine and uses its actual column dependencies.
The three writes read back as 29, 61 and 29. The 128 seeded inputs also
include missing and wrong-typed columns. K owns the flag computation.
Rust still owns the immutable column set and packs six optional Booleans
for the ABI. No point in either computation allocates heap storage.
The K call takes a four-byte word and a Boolean and writes four bytes.
Both timings include the column lookups. The first run used an optimized
Rust driver and debug dependencies. See bench.tsv for raw samples.
The dependency build and shared host limit performance conclusions.

The K video replay ran with the initial offline build's cached dependency
paths while Cargo compiled stock integration tests. Clean verification
rediscovers the artifacts via Cargo JSON. Multiple versions of serde in
the same build require retaining all search paths including proc macros.

## XST development sites

The reader borrows one immutable byte buffer and owns two offset lists.
The K index uses at most two u32 words per entry plus two counts.
Paths share the backing bytes. Duplicate detection scans earlier entries,
so construction is quadratic in the worst case. The Rust tree scales
better. The adapter retains the full bundle and copies out source strings
for the Rust interface. No native pointer is stored in the index.
An unsuccessful fresh index is discarded. A lookup refused for space
does not change the file list. The same offsets, error bytes and lookup
order were checked in all three arms and Wasm. The initial refusal test
picked a single-path input so it failed to exercise exhaustion. Selecting
the multi-path trace fixed it. SHA-256 and UTF-8 use unchanged base 004
digest and text. Only indentation is normalized for the scratch join.
The shared record import facility cannot remove that join for Wasm.
No independent timing comparison for this section.

## Publication

The compact keyed store keeps both memberships on one node. A scan
projects by key in node order. This trades logarithmic tree operations
for linear lookup and movement. Removals use stable insertion sort,
including unknown tables before ranked tables. In the replay Rust
performed the original map operations and sorted real Removal values.
The header and cache checks are K-only. Resolution of a requested
declaration (Site::with_styles and Sites::kind) and section_header
requires the projection and plan owners. The cache stores opaque
handles for success or absence. It cannot resolve a declaration itself.
The Rust integration still uses its map fields directly. These are
partial results. There is no publication timing comparison.

## Carried values

The original video test round-trips its Boolean columns through a real
Set. Other differential inputs include 15 keyboard records, 11 sources,
4 native module payloads, 18 policy words, 8 progress fractions, 9 range
cases, 9 material rows, 12 floating values, 6 Markdown inputs and 7 side
table operations. These are 99 rows in addition to video, sites and
publication. The oracle extracts the nine glass inputs from the two
native tests in carried.rs. It uses the original gap closure and group
match with a real layout style and column set. This checks their numeric
policy. It does not exercise the native rendering pipeline.

The 12 floating examples check ordinary and scientific formatting,
signed zero, a subnormal boundary and nonfinite values. They do not
prove Debug formatting on every payload. The parser takes the pinned
base 004 number and text sources. Range snapping uses the unchanged
base/libm integral implementation. The harness compiles the original
sanitizer twice, observing the platform operations and the Rust libm
0.2.16 branch. All 9 results, 7 floor operations and 7 rounds matched
bitwise on this host, with maximum difference 0 ULP. Two ranges use
step any. A zero span leaves authored state unchanged.

The group uses unchanged code from kernel/schema for policy, edge
unpacking and text operations, engine/stdlib for ISO dates, scene for
effect wire formats, and markdown for the piece builder. Only the
needed definitions of some modules take part in the join. Four exact
source ranges under integration/ let the lead's file-based assembler
use those definitions. Core-plan helpers for HH:mm, settings shortcuts,
transform activation and press thresholds are local in controls,
carried and effects. Aligned K fields map the flags and ordered rows.
The default product does not expose all of those Rust helpers. Tests
of form state, pointer targets, capacity, mixed strings, generation
selection, row keys, transform pivots and wire errors are extra K checks.
They are not counted as additional differential vectors.

The adapter owns temporary Vec storage and conversions between Rust and
the K scalar ABI. It exposes only a subset of the candidate-building
paths. A complete engine must provide epoch-valid inputs and recheck
liveness before publishing them. A side handle must identify the whole
tuple including text, with exact equality across both projections.
The side trace uses real text rows and their canonical labels. The K
store linearly scans, so a large merge can be quadratic. This does not
establish equality for every scene row type or the performance of a
full scene engine. See BLOCKERS.md for the interfaces still in Rust.

## Mutation and performance observations

Each row in oracle/mutations records a trial from kmutate with seed 1,
the group directory as root, and `./check.sh quick NAME` as command.
Publication uses publication_helpers.lsrk and the name publication.
Limits were 40 for video, 16 for publication, 12 each for sites and
sides, and 5 each for the other five files. Final runs rejected all 105
sampled faults. This samples the possible faults. The separate full
check also requires a failed K assertion on each of its explicit edits.

Earlier survivors exposed missing negative cases for short indexes,
mixed tables, omitted policy and transforms, setting shortcuts, full
buffers, malformed UTF-8 and zero spans. After an injected shortcut
loop stopped advancing, I ended the affected trial, made the first
non-space byte advance unconditional and reran the file. Only the
fresh run counts. The libm change altered the sampled range mutations
and exposed a missing short bounds slice test. The additional case
caught that fault.

In the eight checked batches of 128,000 calls, median elapsed time was
70.54 ms for Rust and 91.99 ms for K including packing and the FFI.
The mean times were 74.50 and 92.30 ms. Each checksum was 2,614,000.
Both inner loops read the same 128 immutable inputs with zero per-call
heap allocations by inspection. K uses one u32 input word, a bundled
Boolean, a u32 result and scalar locals. No caller scratch buffer is
required. This is a working-storage baseline. It excludes runtime,
stack frames, process RSS and the shared column objects. K was slower
on this run. The repeated column lookups use the same Cargo dev
dependencies. The two compared bodies ran with rustc -O and Laser
--release. Shared-machine timings varied substantially.

## Build findings

The native import improvement helps independent record users. This
group needs one explicit-target source on both targets and calls
private helpers across files. It keeps all shared declarations in
the lead's types.lsrk. A standalone scratch join normalizes spaces in
base 004 digest. The lead join accepts base 003 digest and the lead's
base 002 text and number definitions. Whole extra modules pulled in
unrelated schema generator calls. The four exact excerpts avoid
those transitive requirements. See NOTES.md and oracle/combined.log
for results of the larger production assembly.

The unmodified contract build fails on both sides with E0063 before
execution. Compiler and integration failures are recorded in
BLOCKERS.md. No rung 3 claim is made for any of these rows.

The final fields-only checks ran 184 test functions per arm and again
in Wasm on 343 vectors. All 29 explicit edits produced failed tests.
The 62-file paint, fields and engine join passed 187 functions per arm
and again in Wasm. It contains four schema tests and excludes the
separate instrumented libm test. Its 2,978 approved and 4,979 residual
sites per target are recorded separately in lead.json.

The source copies in vendor/ match their Exact3 paths at integration
ff3c572c6 except for scene/types.lsrk, which matches cd4ee57c3.
SceneProducer acquired a walked counter after that snapshot. The fields
wire code does not construct it. Four Markdown files changed upstream
in the next merge. The measurements use the original vendored copies.

The whitespace scan of the branch reports trailing tabs on three
vectors (empty TSV fields for keyboard, payload and Markdown) and the
original EOF blank line of vendor/scene/bytes.lsrk. The vector bytes
are required for exact Rust comparisons. Vendor bytes are unchanged.

The Rust oracle target requires a separate Lean toolchain via Lake.
Ten tests in that target passed and four failed because the helper
could not start lake. The driver records the failure, then runs the
unattempted targets with Cargo's no-fail-fast option. It keeps the
original engine and contract commands as the integration gate.
The last nine targets contributed 36 passes and two upstream ignores.
Across all executed engine commands 244 tests passed, 4 failed and
6 were ignored. The 41 dependent tests passed separately. The
contract cases could not run. These results exercise selected bindings
in a Rust engine and do not imply a complete engine port.
