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
digest and 005 text. Only indentation is normalized for the scratch join.
The shared record import facility cannot remove that join for Wasm.
No independent timing comparison for this section.

## Publication

The compact keyed store keeps both memberships on one node. A scan
projects by key in node order. This trades logarithmic tree operations
for linear lookup and movement. Removals use stable insertion sort,
including unknown tables before ranked tables. In the replay Rust
performed the original map operations and sorted real Removal values.
The integrated adapter asks K for each cache and traversal step. A
computed type or semantic-tag binding clears the earlier literal. The
first direct cursor wins, even for an empty string. Enclosing arms
advance the plan cursor without consuming a section level. The caller
provides the external clip function and projection's Sites::kind result.
The cache stores a handle for a successful lookup or a cached absence.
The Rust-facing projection exposes three maps to other groups. K emits
point edits against the previous key, old outlet and reverse membership
count. An empty bucket is deleted only on its final removal. Candidate
map storage in K moves whole rows for insertion. There is no independent
publication timing comparison.

## Carried values

The original video test round-trips its Boolean columns through a real
Set. Other differential inputs include 15 keyboard records, 11 sources,
4 native module payloads, 18 policy words, 8 progress fractions, 11 range
cases, 9 material rows, 12 floating values, 6 Markdown inputs and 7 side
table operations. These are 101 rows in addition to video, sites and
publication. The oracle extracts the nine glass inputs from the two
native tests in carried.rs. It uses the original gap closure and group
match with a real layout style and column set. This checks their numeric
policy. It does not exercise the native rendering pipeline.

The 12 floating examples check ordinary and scientific formatting,
signed zero, a subnormal boundary and nonfinite values. They do not
prove Debug formatting on every payload. The parser takes the pinned
base 004 number and 005 text sources. Range snapping uses the unchanged
base/libm integral implementation. The harness compiles the original
sanitizer twice, observing the platform operations and the Rust libm
0.2.16 branch. NaN results are normalized by class. The vectors include
a negative NaN with a nonzero payload and an unsnapped negative zero.
All other numerical results, including both signs of zero, must match
bit for bit. See evidence.json for per-function differences. A zero
span leaves authored state unchanged.

The group uses unchanged helpers from kernel/schema for policy, edge
unpacking and text operations, engine/stdlib for ISO dates, core-plan
for HH:mm and settings shortcuts, scene for effect wire formats and
markdown for the piece builder. Local K implements presentation policy
and press thresholds. K parses the modal target table, resolves the
numbered slot or requests fallback, and projects columns in order.
The Rust adapter holds the current session loan and executes modal
actions. K selects enter and exit lists from four borrowed ranges,
packs stop masks and optional easing curves and writes the scene
document. The wire codec then validates and encodes it. Owned empty
lists, insufficient space, invalid tags, nonfinite paint values and
same-length unequal byte strings have direct K tests. These are
additional tests outside the Rust vector count.

Scene maps have two input forms. The bulk API accepts canonical handles
to row/text pairs from one pool. The adapter instead exposes the fields
of each active schema table. A generator reads only public Rust field
declarations, expands arrays and nested records, and loans typed scalar
words. A missing table breaks Rust's exhaustive pattern. K compares
integer words, float values and text, returning an operation for the
table. The adapter has no raw-layout casts and never reads struct
padding. This replaces the need for the engine to intern comparable
row tuples before calling fields. The bulk implementation has linear
lookup and can be quadratic across a large merge.

## Mutation and performance observations

Each row in oracle/mutations records a trial from kmutate with seed 1,
the group directory as root, and `./check.sh quick NAME` as command.
Publication uses publication_helpers.lsrk and the name publication.
The archived samples contain 40 trials per implementation file. The
first TSV for a file records kmutate output, including survivors.
For a source row with several identical operators, oracle/recheck.py
tries every occurrence because kmutate records the line without a
column number. The separate retest files report those columns. The
driver requires each survivor to fail a K test or have an equivalence
argument in mutation-survivors.tsv. The explicit faults in the full
check independently require failed assertions. Sampling cannot show
that every possible mutation would be rejected.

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
base 004 digest. The lead join now uses base 004 text,
number and digest. Its dependencies.py projects selected declarations
from our join.py, using the two identical libm definitions in state.
The group list therefore includes only the remaining imports and
production modules. This supersedes the excerpts for the previous
assembler. The earlier 94-source build at d45a2a5d3 reported 64
diagnostics. At 57ddbe47c the full assembly stops on the old text
path in windows and, separately, a duplicate in snapshot.

The Markdown snapshot stored 1,682 Unicode alphanumeric boundaries.
Rust 1.100.1 and base 005 agree on 1,710. The active Markdown table in
integration/unicode.lsrk follows the pinned data. The standalone build
uses the unchanged 005 text snapshot. The check regenerates the four
base tables and the Markdown boundaries from all 1,112,064 scalar
values with the pinned toolchain. The lead's base 004 text
supplies its own whitespace predicate. We use no Unicode case mapping.
The native check enables exact_native and exact_host_appkit
on Linux to exercise the extra Rust bodies. It runs no host app.

The K production build requires no Rust tree. The harness alone uses
Cargo's JSON artifact paths, including proc macros and the scene build
output. Both Wasm links reserve a one MiB stack. The standalone join
checks duplicate declarations before build and replay. Numeric f32
arithmetic uses typed constants. The dynamic equality cases include
unequal paths, material names, dialog targets and side-row text. The
projection and mutation tests exercise empty and malformed slices as
well as valid boundary lengths. See REPORT.md for measurements and
BLOCKERS.md for the integration failures.
