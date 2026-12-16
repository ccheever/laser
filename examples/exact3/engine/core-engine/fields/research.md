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
Paths share the backing bytes. The reader builds a max heap over
offsets and drains it in place. After each extraction the largest
remaining key must strictly precede the last extracted key. The compare
includes both kind and the entire u64 ID. A duplicate therefore fails
before publication. This costs O(bytes + n log n) time and constant
space beyond the caller's index. Lookup uses a binary search for
(0, declaration). Path interning still uses the same linear first-use
order as Rust. The adapter retains the full bundle and copies out source strings
for the Rust interface. No native pointer is stored in the index.
An unsuccessful fresh index is discarded. A lookup refused for space
does not change the file list. The same offsets, error bytes and lookup
order were checked in all three arms and Wasm. The initial refusal test
picked a single-path input so it failed to exercise exhaustion. Selecting
the multi-path trace fixed it. SHA-256 and UTF-8 use base 007.
The join normalizes indentation in scratch. See the read samples in
evidence.json for scaling and exact checks on reverse-ordered inputs.

The second reader handles inputs whose byte offsets exceed one loan.
The SHA-256 compression and padding functions are the same ones used
by the shared base. Intermediate pages are multiples of 64 bytes. The
last page pads using the whole length. Two passes over the headers
size an open-addressed table for the actual record count. A slot
stores five u64 words including the complete ID and path offset.
Tag zero marks vacancy. K chooses each slot and compares both key
parts before accepting a row. The path length is a u32 in the file,
so the path itself fits a loan even when its header and suffix would
push a record over the limit. Every generated XST input goes through
both readers and the pinned implementation.

## Publication

The compact store keeps both memberships on one node. Node lookup
uses binary search and a key scan visits nodes in order. The overlay
keeps separate flat columns for the public backs set and the reverse
buckets. These also use K binary search. Insertion and deletion move
a suffix, costing linear time in the worst case. Rust retains payload
views because other groups borrow tuple and set references and index
the nodes directly. An external back edit calls the same K set code.

The stable sort recognizes monotone input in one pass. Equal rows
prevent reversal. For mixed rows, two K arenas hold 12 bytes per row
and a 256-bin histogram locates the next free position for each byte.
Only varying bytes of the key and then the schema rank need passes.
With a fixed schema this is linear in the number of rows. If the
temporary rows cannot be allocated, binary partitions use a stack
of 32 zero counts and rotate subranges with three reversals. This
fallback costs O(n log n) time. It consumes the final stack entry
before leaving the loop. No shift past bit 31 is needed. The Rust
adapter lends bounded pages and stores the left run while K merges
pages. The input, output and transport storage remain host-owned.

The integrated adapter asks K for each cache and traversal step. A
computed type or semantic-tag binding clears the earlier literal. The
first direct cursor wins, even for an empty string. Enclosing arms
advance the plan cursor without consuming a section level. The caller
provides the external clip function and projection's Sites::kind result.
The cache stores a handle for a successful lookup or a cached absence.
The sort samples in evidence.json include descending keys in one
table and seeded random keys with ties between unknown tables.
Timings exclude input construction. The check compares every sorted
pair and repeats the random sort with one-row or 137-row loans.

## Carried values

The original video test round-trips its Boolean columns through a real
Set. Other differential inputs include 15 keyboard records, 11 sources,
4 native module payloads, 18 policy words, 10 progress fractions, 15 range
cases, 20 material rows, 15 floating values, 26 Markdown inputs,
five gap ordinals, three window keys and seven side table operations.
These are 149 rows in addition to video, sites and publication.
The oracle extracts the nine glass inputs from the two native tests
in carried.rs. It uses the original gap closure and group
match with a real layout style and column set. This checks their numeric
policy. It does not exercise the native rendering pipeline.

A second harvest uses an extra stock unit test on Linux with
exact_native and exact_host_appkit. Its 53 rows include a site for
publication and 52 more carried examples. The projection checks use
the real numbered slot and retained string order. The journal fixture
has no entries. Positive journal order and section matches also have
handwritten K tests. The stock side and keyed traces now drive both
the compact stores and the per-entry operations used by the adapter.
For keyed patches the old key is checked separately. Only an insertion
publishes a destination and key. A first test incorrectly checked the
unused slots after removal and failed. The corrected test checks the
operation mask and every published word against the Rust trace.

The 15 floating examples check ordinary and scientific formatting,
signed zero, a subnormal boundary and nonfinite values. They do not
prove Debug formatting on every payload. The parser takes the pinned
base 007 number and text sources. Range snapping uses the unchanged
base/libm integral implementation. The harness compiles the original
sanitizer twice, observing the platform operations and the Rust libm
0.2.16 branch. NaN results are normalized by class. The vectors include
a negative NaN with a nonzero payload and an unsnapped negative zero.
All other numerical results, including both signs of zero, must match
bit for bit. See evidence.json for per-function differences. A zero
span leaves authored state unchanged.

The third audit exposed two target-dependent ties. Assigning the
second operand to both ties reproduced the first x86-64 run but
missed the arm64 range maximum and grid minimum. The four independent
probe bits in README.md allow both operand orders to be tested locally
without a CPU-name switch. The differential still compares the raw
bounds, the grid spacing, the range value and the projected f32 row.
The generated sanitizer checks include steps of 1e-10, small enough
to make the ninth decimal place observable.

For the animation wire, validating the easing first can conceal a
bad offset. The shared scene encoder now validates offsets before
the stop easing. The stock harness constructs the same typed animation
as the reviewer, with one stop, then varies the offset and the easing
at both the animation and stop levels. Success rows compare the wire
and flags. Errors compare the whole node-prefixed message.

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
lookup and can be quadratic across a large merge. The overlay passes
a whole table through on transfer into an empty destination. For a
nonempty destination it passes one candidate per key, with two transient
payload handles. Rust supplies a lower bound and writes the selected
payload back to the typed table. The same lower-bound loan lets K
reject a nonmatching successor on an erase. These are logarithmic
lookups per entry on the shared BTreeMaps. Other groups access those
scene maps directly. The navigation indexes are separate from those
scene payloads and use K-managed columns throughout.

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
argument in mutation-survivors.tsv at the exact file, line and column. The explicit faults in the full
check independently require failed assertions. Sampling cannot show
that every possible mutation would be rejected.

For update 7 I resampled controls, effects, projection and sites.
The other five samples retain their original compiler pins in REPORT.md.
The new tests cover absent and non-finite press options, negative opacity,
short rows and document headers, a partial shadow layer, truncated
keyframe diagnostics, invalid stop ranges and the extra three words
of a four-component stop. One accepted comparison on the diagnostic
prefix has no effect because a decimal node ID needs at least one byte
after the prefix. The recheck uses entry status and the failed test
names to distinguish rejection of a mutation from a failed compilation.

Earlier survivors exposed missing negative cases for short indexes,
mixed tables, omitted policy and transforms, setting shortcuts, full
buffers, malformed UTF-8 and zero spans. After an injected shortcut
loop stopped advancing, I ended the affected trial, made the first
non-space byte advance unconditional and reran the file. Only the
fresh run counts. The libm change altered the sampled range mutations
and exposed a missing short bounds slice test. The additional case
caught that fault.

In the eight checked batches of 128,000 calls, median elapsed time was
39.96 ms for Rust and 38.83 ms for K including packing and the FFI.
The mean times were 39.26 and 40.09 ms. Each checksum was 2,614,000.
Both inner loops read the same 128 immutable inputs with zero per-call
heap allocations by inspection. K uses one u32 input word, a bundled
Boolean, a u32 result and scalar locals. No caller scratch buffer is
required. This is a working-storage baseline. It excludes runtime,
stack frames, process RSS and the shared column objects. K had a lower
median and a higher mean on this run. The repeated column lookups use the same Cargo dev
dependencies. The two compared bodies ran with rustc -O and Laser
--release. Shared-machine timings varied substantially.

## Build findings

The native import improvement helps independent record users. This
group needs one explicit-target source on both targets and calls
private helpers across files. It keeps all shared declarations in
the lead's types.lsrk. Both builds normalize indentation. The standalone
build uses unchanged base snapshot 007 files. The lead assembler selects
its own common number and text providers. Its dependencies.py obtains
the fields provider list through join.py with two shared libm functions
from state. See lead.json for the order.

The Markdown reader includes the upstream stream and entry modules
from b6a8643bd7.
The previous private table had 1,682 Unicode alphanumeric boundaries.
The current table and pinned Rust agree on 1,710. The checker compares
the four shared base tables and Markdown boundaries over all 1,112,064
scalar values. The generated comparison also checks every scalar's
whitespace treatment via the exported shortcut function.

The private copies of native words, schema common, scene types and
reorder payload now match their providers at 49a000de2. The old words
file compared ASCII inline. The new file uses base_ascii_eq from
snapshot 006. The standalone and lead joins include the two ASCII
functions needed from that file. All vendored base files, including the
license, are compared with the latest numbered snapshot.

The prior Markdown workspace used 640 bytes per input byte plus
16,384 bytes. The binding rejected a 4,294,967,424-byte slice for
6,710,861 bytes of text. A u32 word slice now lets the reader report
its own minimum. K copies ASCII alphanumeric words directly. The
full reader handles the same byte count with an emphasis pair around
the text. New retries replace the old storage and grow only the short
loan. This avoids doubling the output on every scratch retry. Complex
documents remain memory intensive. The structured minimum and ABI
ceiling are in README.md.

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
