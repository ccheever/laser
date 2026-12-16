# Engine cost study

## Result

With Laser 3214567e and Rust 1.100.1 the counter and resident files
are complete at rung 2 (240 Rust lines). The drive and Rows modules
are partial there (560 lines). Missing Scene and Contract operations
are identified below. All five test files stay at rung 0. Each has a
path that fails before the virtualized case reaches an engine.
The dependent passed 35 tests with 17 ignored and zero failures.
Rung 3 also requires the unmodified crate suite to pass. The comparison
gate separately requires identical named stock and adapter outcomes for
ordinary and ignored runs. It preserves each raw exit and error.
See [evidence](evidence.json) for commands, source digests, counts
and panic excerpts.

The reference at fa6a2bcc and the native adapter each report 13 passed,
four failed and eight ignored in release. All 111 native records match. The
failures start at wide_tests.rs line 144.
The test expects a line ending in column before the nested loop.
In fixtures/rows.contract a colon ends that line. A second literal in
row_refusal_plan omits the colon after height=32. Neither source nor
test was edited. Six ignored cases hit the same first assertion when
selected separately. The seeded quadratic command deliberately trips a
law. Positioned press also exceeded 1.25 on the unmodified engine.
The reference failed at 1.280387 for the middle row. The adapter
failed at 1.291957 for the first. Instruction ratios vary with the
machine and instrument. Neither clears the law.

## Evidence and omissions

The Rust example uses the pinned crate and the real CoreEngine.
The workspace extracts 17 calls from the seeded acceptance test.
The window fixture supplies the first sample sequence. Additional
vectors include boundary values and an LCG seeded with 0xc05e5eed.
There are 111 records. The observer keeps exact errors, phase labels,
ordered requests, bodies, tagged revision keys, bytes, publications,
probe counts, text and URL witnesses, and journal names. All seven Notes
turns run with and without the blocked probe. All four Rows turns run
with ten items. The adapter must match the full observation stream.
Actual instruction counts and elapsed time cannot be replayed.
The phase traces keep their order. A separate deterministic host
substitutes process readings and a clock around the Rust counter body.
Ten pool traces start with the five layouts from the resident test.
The stock allocator also supplies four normalized slab addresses and
three empty-pool counts near the last class. The observer uses a real
aligned slab and subtracts the load address before recording each cursor.

The portable checks replay the requests and K-owned projections of the
129 records. They also compare five full JSON summaries and five reply
payloads, check twelve phase labels and run 37 private tests. All
185 pass on optimized native, ASan/UBSan, Pilot and Wasm. Wasm probes
entry refusals for an empty median, short pool and bad ratio index.
Only the native adapter drives the real engine. The frame projection in
the observer includes texts and URLs. Equality on arbitrary scene tables
remains in Rust. The observer cannot cover the missing fixture paths,
all side types, clock rollback in the kernel, physical page aging,
failed mlock or arbitrary concurrent allocator histories.

## Audit and mutations

The joined replay has 401 distinct declarations. The largest sum of
fixed arrays including records in any one function is 5,048 bytes. This is a
source count and excludes call depth and compiler temporaries. The
compiler resolved all function calls. The audit found no variable
eq_at needle, duplicate declaration, Slice[i64], arena use or direct
arithmetic on f32 literals in this implementation. No finding in
SILENT-FINDINGS named engine/cost. The check enforces the name,
needle, slice, arena and local array guards before replay.

All 129 targeted mutations failed a named Wasm test. A missing test,
link error or timeout cannot serve as a targeted witness. Separately
kmutate runs each local module in a copy, rebuilds the join, regenerates
tests from the committed records and runs every transitively affected
replay on Wasm. The text module also has a three-arm fuel check on a
short destination and a million requested rows. Deferring refusal
until after all rows would produce the same code but spend the credit.
Ten modules had 40 mutations each. The types file had no sites.
Of 400 seeded changes, 387 were refused. The remaining 13 have
[case-specific explanations](mutation-survivors.tsv), including ties,
a zero offset and a private write overwritten before publication.
The check requires an exact match with the ledger and no timeouts.
It samples faults and cannot establish exhaustive parity.

The first Update 7 run at ffbf1e9d54 recorded 898 approvals in
1,419 sites on the earlier program. Subsequent tests isolated a nested
Z at the phase boundary and a malformed phase count. This audit also
exposed two statistics changes accepted by the initial sweep. One
short scratch buffer now varies independently of valid rows and output.
The test checks the private sift result as well as the heap contents.

All eleven sweep records name 3214567e. The five old compiler records
were recomputed. Updating the shared vendored sources, host vectors
and replay and mutation scripts invalidated the rest. The final run
reused only records with matching inputs. A separate negative test
changes each input class and requires a cache miss. The physical root
of the checkout is passed to kmutate even under a symlink.

The first three-arm trace had three mismatches. The observer conflated
row-1 and refresh. Separate opcodes fixed the observation. Two initial
mutations survived because two different key sets had equal sizes and
two positions tied. Collision and distinct-cost cases expose them.
An invalid class index also appeared to terminate correctly when the
following cursor was zero. A nonzero slab cursor distinguishes it.
Additional cases cover truncated plans, short output, exact table
capacities, invalid phase and trial indices, lock contention, callback
reentry and frame mismatch.
The final library has 1,011 Lean approvals and 563 residual sites on
native and Wasm. These counts include the joined vendor code. They do
not prove the host adapter, termination, timing or emitted instructions.

The extra checks on styled metrics include output bounds in ec_metrics,
the integer increment after truncation and byte and scalar additions.
The callers guard three result slots, and the increment occurs only
below 2^23. Lengths are checked against the remaining slice before
advancing. Lean did not recover all those facts across calls or loop
iterations, so runtime checks remain.

## Independent audit

[The response](AUDIT-RESPONSE.md) records the first failing signed-zero
cases, the earlier mutation gaps and the subsequent five audit findings. A pair of repeat
counts near 2^63 showed that even the sticky bit can change a public
calibration decision. The unsigned conversion was already correct.

The comparison example runs one million seeded iterations through
whole and split plain and styled measurement, JSON reports, equality, names, raw UTF-8,
row text and text-column witnesses, change projection and publication,
law errors, calibration, work matching and phase parsing. The latter format is
internal to this port. For it an independent Rust recognizer checks
the status and every cursor word. Other checks use the stock API or
the original Rust primitives, including str::from_utf8 on arbitrary
bytes. A zero tie uses the negative sign on arm64 and the offered width
on x86-64, per the two observed release implementations. All other
non-NaN bits must agree as well. This is not a promise about future
compiler choices for f32::min. The local run covers macOS arm64.

The separate challenge hooks observe native returns and detect a Rust
substitute even when it computes the correct output. Drive probes check the scheduling or text search call as well.
These observations cannot rule out redundant Rust work elsewhere. The original release suites have no instrumentation.

## Ownership

K owns the in-place selection heap, phase aggregation, JSON writer,
font arithmetic, names, errors, acceptance laws and calibration.
Large medians use eight most-significant-byte radix passes in K.
The host lends bounded slices and the 260-word workspace. K tracks
the prefix, remaining rank, scan progress and histogram. The challenge
compares eight lengths through 1,048,577 values with Rust.

The host materializes the Rust Sample and lends run records. Each
record holds a size, a byte count and the run's text. K validates each
run independently, selects the first style, interprets width offers
and counts scalars or bytes as the original does. Even a split UTF-8
sequence that would become valid on concatenation is refused.
The adapter splits larger inputs at scalar boundaries. K counts into
u64 and rounds the totals to f32, preserving the sticky bit. Large text
cases cross a one MiB loan boundary with a four-byte scalar. A private
test crosses 2^32 by starting with nonzero counters. This run did not
allocate a four GiB string or 2^32 median elements. Cost folding and
equality also use bounded loans. Whole packed summary columns, revision
buffers, names and list bodies in the drive still have u32 limits.

The adapter converts K constructors to the required serde_json Value.
ec_values_report runs aggregation, serialization and decoding in K.
The second pass costs a scan but keeps a single schema and checks the
same JSON that the byte vectors cover. ec_values uses base_pull for
structure and numbers and base_unquote for strings. Report nesting is
bounded by the schema, with one object, an array and a phase object.
The caller lends one EcValue slot per field name and per value.
The manifest lists toml. No source in this crate calls it.

The Rust visitor only transports node, side and removal facts. ec_project
selects the node sides and truncates keys. ec_drain owns the deduplication
step, counters, termination and publication slots. At most 64 iterations
can publish two counts apiece. The last empty take is included. Scratch
is discarded if apply, the blocked probe or acknowledgement fails.

K emits the request order for setup, actions, publication and cleanup.
A blocked publication probes once before acknowledgement. The frame is
taken afterward. Per-drive state still includes an opaque Engine,
a Snapshot, a generic capability, host vectors and measured closures.
The host decodes instructions, marshals events and HTTP responses,
checks returned Rust variants and appends ordered values. K chooses
methods and replies, checks the phase cursor and compares frame counts,
URLs and table equality responses. K now issues the four positioned
measurement operations and selects the 42 trials, positions, identifiers,
cell publication, minima, labels and ratios. ec_witness walks the text
column for both drives. ec_press_report takes all 168 measured EcCost
records, retains the 24 first winners in its own array and writes the
phase lines, keys and EcFact results. Rust prints the prepared bytes.
The oracle also feeds generated measurements to the reduction from
the original rows.rs, redirecting println! to a string for comparison.
The adapter overhead enters instruction brackets, so agreement of
decisions cannot establish agreement of performance.

The resident state uses 47 u64 words, including 44 free heads, two
cursors and a high-water mark. K chooses size class, alignment, refill,
reuse, copy length, release sequence and wiring. Null slab and move
responses preserve old state. The host owns the global instance, spin
lock, WIRED atomic, raw link loads and stores, copies, system allocator
and mlock. The pool retains each slab for the process lifetime.
Over-aligned requests bypass the lock. An invalid class leaves a
waiting cursor unpublished and the adapter panics after unlocking.
The reference indexes beyond its array under the lock. The allocator
aborts on an invalid class. No successful allocation is claimed there.

An early adapter on Update 2 failed an extra ordinary law at
tests.rs:566. Three isolated adapter runs reproduced the failure and
three reference runs passed. Asking K after every successful lock
operation added enough instructions to change the decoder measurement.
ec_access now requests acquire, loan and release together. A failed
compare-exchange still asks ec_lock for spin and retry. The original
decoder assertion passed on rebuild, in three further isolated runs
and in the final release suite. No thresholds changed.

The counter owns a four-word state borrowed across requests. It checks
two process records around a single timed closure. K publishes the
deltas. When K reports underflow, the compiler applies the profile's
subtraction policy at the boundary. A wrapping build resumes K with
the original readings and pre-finish state. The profile comparison covers
both settings independently of debug assertions.
A failed read closes the bracket, even if the callback already ran.
The host reads the process and clock and retains the opaque result.

## Shared dependencies and build

The e8e8008207 merge supplied snapshot 007. The unchanged base files under
vendor provide UTF-8, integer and float output, JSON quoting and map64.
The new map replaced local probing. A scratch bucket now takes two u64
words. Median needs only the input vector, so the stable permutation
sort that needs a second vector would change its storage contract.
Local helpers write into bounded slices, pack fixed-width fields,
convert unsigned charges to f64 and compute the font's positive ceil.
The unchanged Engine API model supplies verdict tags. The vendored
Scene snapshot covers Node, Text and Refresh. Rust still applies
revisions for the full catalogue, lends raw Scene facts and
compares concrete Tables. The missing snapshot operations affect ten
of 404 lines in lib.rs. The 61 vendored K files match their owners.

Contract CLI has a shared schema and rendering functions. Its lib.rs
driver is untouched. The stand-in in fixture.lsrk specializes the one
src/rows.contract input. Its lowered pools, bytecode, schema identifiers
and logical table rows come from the pin. K serializes the Format 7
directory and fields on each request. All 1,581 bytes agree. It cannot
compile a different source. This affects lines 2–6 of 156 in rows.rs.
Replace it when the CLI driver lands.
No build step generates K from Rust.

Update 7 supplies shared numeric records for EcCost, EcSample, EcDrain,
EcChange, EcFact and EcValue. The Rust public Cost now aliases the
generated type. Each K consumer names its imported types. Native and
Wasm still use the ordered join to include vendor-private constants.
In the dc92ac9b trial the native compiler accepted a separate record
declaration. The Wasm build rejected that graph with “--target requires
a standalone K or Beam source file”. One ordered join keeps the same
K on all paths.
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

The [nine baseline pairs](oracle/bench.csv) on 3214567e have median
times of 245,625 ns for Rust and 433,042 ns for K. The Rust control took
216,458 ns. The median paired K/Rust ratio was 1.920, ranging from 0.445
to 3.521. All checksums matched. Shared-machine noise is visible in
both directions. This benchmark measures the small heap path and its
ABI overhead. It does not measure the larger radix path or engine drives.
