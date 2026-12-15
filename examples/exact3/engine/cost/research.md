# Engine cost study

## Result

The four source files have differential evidence for the K portions.
The five test files stay at rung 0. Each contains a path that fails
before the virtualized case reaches an engine. The dependent passed 35 tests with 17 ignored and zero failures. No rung 3 claim follows
from running the dependent alone. See [evidence](evidence.json) for
the commands, source digests, counts and panic excerpts.

The reference at fa6a2bcc and the native adapter each report 13 passed,
four failed and eight ignored in release. All 88 native records match. The failures start at wide_tests.rs line 144.
The test expects a line ending in column before the nested loop.
The Rows fixture ends that line with a colon. A second literal in
row_refusal_plan omits the colon after height=32. Neither source nor
test was edited. Six ignored cases hit the same first assertion when
selected separately. The seeded quadratic command deliberately trips a
law. Positioned press also exceeded 1.25 on the unmodified engine.
The reference failed at 1.279052 for the middle row. The adapter
failed at 1.272531 for the first. Instruction ratios vary with the
machine and instrument. Neither clears the law.

## Evidence and omissions

The Rust example uses the pinned crate and the real CoreEngine.
The workspace extracts 17 calls from the seeded acceptance test.
The window fixture supplies the first sample sequence. Additional
vectors include boundary values and an LCG seeded with 0xc05e5eed.
There are 88 records. The observer keeps exact errors, phase labels,
ordered requests, bodies, tagged revision keys, bytes, publications,
probe counts, text and URL witnesses, and journal names. All seven Notes
turns run with and without the blocked probe. All four Rows turns run
with ten items. The adapter must match the full observation stream.
Actual instruction counts and elapsed time cannot be replayed.
The phase traces keep their order. A separate deterministic host
substitutes process readings and a clock around the Rust counter body.
Ten pool traces start with the five layouts from the resident test.

The portable checks replay the requests and K-owned projections of the
99 records. They also compare five full JSON summaries and five reply
payloads and exercise twelve private protocol and boundary checks.
Only the native adapter drives the real engine. The frame projection in
the observer includes texts and URLs. Equality on arbitrary scene tables
remains in Rust. The observer cannot cover the missing fixture paths,
all side types, clock rollback in the kernel, physical page aging,
failed mlock or arbitrary concurrent allocator histories. A mutation
counts only on an executed failing test. Each mutant builds the tested
functions and their transitive dependencies without ABI annotations.
The final suite refused all 92 mutations. These checks sample boundaries. They do not establish exhaustive parity.

The first three-arm trace had three mismatches. The observer conflated
row-1 and refresh. Separate opcodes fixed the observation. Two initial
mutations survived because two different key sets had equal sizes and
two positions tied. Collision and distinct-cost cases expose them.
An invalid class index also appeared to terminate correctly when the
following cursor was zero. A nonzero slab cursor distinguishes it.
The final library has 726 Lean approvals and 430 residual sites on
native and Wasm. These counts include the joined vendor code. They do
not prove the host adapter, termination, timing or emitted instructions.

## Ownership

K owns the in-place selection heap, phase aggregation, JSON writer,
font arithmetic, names, errors, acceptance laws and calibration.
The host materializes the Rust Sample, borrows the caller's arrays,
concatenates styled runs and supplies the first style. K interprets
width offers and counts scalars or bytes as the original does.
The adapter converts K output to the required serde_json Value.
The manifest lists toml. No source in this crate calls it.

K emits the request order for setup, actions, publication and cleanup.
A blocked publication probes once before acknowledgement. The frame is
taken afterward. Per-drive state still includes an opaque Engine,
a Snapshot, a generic capability, host vectors and measured closures.
The host decodes instructions, marshals events and HTTP responses,
checks returned Rust variants, and appends ordered values. It still
chooses how to issue the four positioned measurement callbacks.
K supplies their 42 trials, positions, identifiers, minima and ratios.
The adapter overhead enters instruction brackets, so agreement of
decisions cannot establish agreement of performance.

The resident state uses 47 u64 words, including 44 free heads, two
cursors and a high-water mark. K chooses size class, alignment, refill,
reuse, copy length, release sequence and wiring. Null slab and move
responses preserve old state. The host owns the global instance, spin
lock, WIRED atomic, raw link loads and stores, copies, system allocator
and mlock. A pooled slab stays resident for the process lifetime.
Over-aligned requests also acquire the adapter lock. Layouts beyond the
44 classes return refusal in K. The original indexes outside its array.
The counter requests two process records and one timed closure in
between. Host code holds the readings and return value. K checks the
records, computes deltas and refuses decreasing records. Release Rust
subtraction could wrap in that synthetic case.

## Shared dependencies and build

The a4758abd merge supplied snapshot 003. The unchanged base files under
vendor provide UTF-8, integer and float output, JSON quoting and map64.
The new map replaced local probing. A scratch bucket now takes two u64
words. Median needs only the input vector, so the stable permutation
sort that needs a second vector would change its storage contract.
Local helpers write into bounded slices, pack fixed-width fields,
convert unsigned charges to f64 and compute the font's positive ceil.
The unchanged Engine API model supplies verdict tags. The vendored
Scene snapshot covers Node and Text. Rust still applies revisions for
the full catalogue, and projects tagged rows for K.

Contract CLI has a shared schema and rendering functions. Its lib.rs
driver is untouched. The stand-in in fixture.lsrk specializes the one
rows.contract input. Its lowered pools, bytecode, schema identifiers
and logical table rows come from the pin. K serializes the Format 7
directory and fields on each request. All 1,581 bytes agree. It cannot
compile a different source. Replace it when the CLI driver lands.
No build step generates K from Rust.

The native compiler accepts a separate fixed-width record declaration,
but the Wasm build rejects the graph with “--target requires a standalone
K or Beam source file”. One ordered join keeps the same K on all paths.
The host accepts only scalar and slice loans. Callback and pointer
types were rejected, so explicit effect codes cross the ABI. All C
builds disable FP contraction. The native test linker required the 26
SDK because lld 21 rejected the macOS 27 arm64e.x1 stubs.

The root workspace required an unrelated ibex3 Git checkout in offline
mode. The two-package workspace uses the pin's profiles and a lock
pruned offline. It resolves dependencies back to the supplied tree.
The adapter overlay copies original test files and the inline Rust
tests, retains public declarations and the test engine constructor,
and replaces all four source modules in scratch. The dependent also
includes resident.rs by path. A relink initially reused an older Cargo
search path and missed three newly added row symbols. The build script
now tracks the library directory and archive. Cargo still treated
the previous build script itself as fresh. I retired the generated
script and the four scratch build directories that referred to it.
The observer checks the exact archive directory Cargo reports for the
adapter. It also refuses a reference linked against the K archive.

## Upper median baseline

The workload alternates Rust and K order on identical nine-element
vectors for ten rounds, dropping the warmup. Each arm copies the
input, selects the upper median, accumulates a checksum and releases
the buffer 10,000 times. A second Rust arm tracks variation. The K
heap removes the largest elements until the middle one is the root.
Rust uses sort_unstable. Both use one disposable Vec with 72 payload
bytes per call. K allocates no extra heap. This is a storage count,
excluding stack, allocator metadata, shared input and process RSS.

The [nine pairs](oracle/bench.csv) have median times of 195,667 ns
for Rust and 392,292 ns for K. The Rust control took 198,375 ns.
The median paired K/Rust ratio was 1.997, ranging from 1.854 to 2.450.
All checksums matched. These shared-machine observations cover only
median selection and include ABI overhead.
