# JS value trial

The [audit response](AUDIT-RESPONSE.md) and [evidence](evidence.json)
describe the current port. Earlier observations below keep their original
compiler, inputs and limitations. The latest results follow them.

The first slice checks RFC 6901 index syntax and target width. On native64
30,011 seeded and boundary tokens matched Rust. Rejecting leading zeroes
only on tokens longer than two made test_jv_array_index fail (0/1).
Lean approved 12 of 15 sites on each width. The host lends a slice. K
requires no heap for this operation. The oracle must use the pinned
Rust toolchain 1.100.1 (the default compiler rejected the rlib with E0514).
Clang 21 searches for wasm-ld-21. The recipe exposes a system or rustup
linker under the name requested by the active Clang version in scratch.

The revised trial calls for a single paired workload. Results are below.

## Shared code and number output

The initial substitution used base snapshot 003. The current copies of
fields, number and text match snapshot 006. The snapshot check compares
all three files before joining them. The standalone build puts
the field declarations before the number implementation and omits that
file's import. It uses the text functions before the Unicode case tables.
These replace the local decimal parser, shortest digit generation,
unsigned decimal rendering, slice comparison and UTF-8 validation. The
parser still needs its own arena validation and position correction for
malformed strings. A slice-based JSON transducer cannot report the full
set of twenty parse errors with the required locations or expose the raw
key arrival order needed by Rows.

The first base substitution produced `pending {} failures 30060`.
For example, `1e-300` requires the full fixed-point expansion. The
snapshot's JSON mode uses exponents and a different halfway rule. The
fixed form plus a trailing .0 on integers passed the original 60,009
formatting fixtures. The audit expanded this set to 60,022. The adapter carries raw float bits through clone and equality.
Only conversion to native JSON maps a nonfinite value to null.

## Parser
The original 20,000 seeded documents and their rewrites, 50,000 damaged
inputs, edge vectors, duplicates and both 50,000-member orders passed
byte comparison against the unmodified crate. The Rust suite reported
1,714 differing float reads in serde_json. K uses base_read_decimal for the lean tree.
The cursor tracks the error byte and a UTF-8 correction. A parent link
replaces recursion. Strictly increasing keys are already linked. Strictly decreasing keys
need one reversal. Mixed keys use heap sort on handles by key and arrival,
then keep the last duplicate. Temporary nodes and erased
members live to the end of the call. The current tree path materializes
discarded subtrees, a memory cost relative to Rust's direct visitor.

## Vector conversion

A scratch copy of each Rust generator observes its public calls. The
reference crate stays intact. The harness serializes arguments, results,
locations, canonical bytes, retained counts and accessor results including
out-of-bounds requests. The integrated build must reproduce the file
byte for byte. The evidence script also compares integration test files
and the suffix containing each original unit-test module.

## IBSL
The native corpus includes 249 layout, encode, decode and view traces.
The width tests cover 0, 1, 63, 64 and 65 fields, with a nullable bit at
position 63. Other probes cover directory mismatch, every column kind,
signed and unsigned number limits, alignment, pool offsets, UTF-16 spans
and split characters. Initial
failure on encode vector 8 returned no answer instead of “TypedSlab row 0
must be a record with 3 fields”. A lower bound of five bytes assumed
the row was a record before validation. A unit value occupies one byte.
The corrected check widened both operands to u64 after the u32 spelling
caused a Lean cutpoint failure in jv_encode_rows. Reusable output uses
a private staging arena, so a refusal preserves all caller bytes but a
successful encode needs a copy. View validation builds its UTF-16 index
once, including a sentinel for each split surrogate.

## Rows
The pre-audit run matched 826 replies on both native builds. Among them 471
immediately repeated windows checked 134,990 retained hits. The
old bounded replay covered 26 operations, including syntax failure,
retry, a duplicate value and a metadata-only envelope. Raw arrival links
preserve overwritten candidates separately from sorted member links.
The private Rust unit test forces a collision through thread-local state.
An external build cannot set it. The oracle carries the original input,
uses the test's assertion of eight for the retained count, and sets the K
collision switch. The public Rust answer still supplies the value bytes.
The ordinary native replay also exercises the bucket cap.

Within one call K compacts surviving raw and canonical ranges in store
order. Across calls the opaque image carries raw bytes and identities.
K sends each new canonical value once and identifies old handles by
index. The adapter materializes public Values and clones exactly the
selected handles. This lets the unchanged Rust tests observe Items
pointer identity. Returning only canonical bytes on every hit would
break that test. Parsing still materializes the incoming tree, including
hits, so this design can pay more for unchanged windows.

## Projection and representation
The local exact-plan subset covers tagged value bytes, memoized shape
construction, field access, shape equality, list maxima and string enums.
Both height and construction count survive repeated queries. Tests now
include unknown type IDs, cycles and missing element types. The compact
spec carries names and ranges inline. It uses sentinels for absent
string-table entries and invalid field ranges. The K builder reports
these failures on traversal. Four additional Rust queries cover both
failures in each source mode. The reader in native.lsrk accumulates a
u64 and applies
a rounded decimal power to match serde_json. Ordinary module text uses
the exact reader. The projection probes include both body modes,
a numeric rounding difference, overflow, missing members, an enum miss
and ordered GraphQL error handling. Early diagnostics
used JSON string escaping. K now renders the first 40 scalar values,
an ellipsis for a longer input and Rust-style control and grapheme
escapes. The first Unicode table used Node's Unicode 17 data.
An interval boundary case at U+208F exposed a wrong diagnostic when
Rust 1.100.1 used Unicode 18. The committed unicode.lsrk now comes
from oracle/unicode.rs, which checks the formatter on each scalar.
The full check compares the regenerated data with that snapshot.
The standalone build needs only the static table. K performs
all classification, truncation and formatting. Probes include combining
marks, an astral character at the cut and nonprinting characters.

The transfer module marshals a sorted tree into the public Rust return
types. It leaves error choice, key resolution, scalar conversion, slab
validation and offsets in K. The earlier adapter reopened the slab on
each call. The current view carries the offset table across reads. The final encoder sends the typed tree directly in
preorder. This preserves tagged float values without another parse.
The adapter translates keys and native tree layouts. The slot and
operation selected by K determine insertion, replacement, removal or
borrowing. The earlier protocol serialized every key on each lookup.
The current search in K borrows one key per pivot. Bulk assembly sorts once. K owns the
shape height memo and publishes handles child-first. Shared record
pointers become IDs during marshalling to avoid expanding a DAG into
a tree. The exact-plan subset remains local because the merged plan
directory has no numbered snapshot for this interface.

## Early compiler and proof results

At dc92ac9b the public integer-only record import worked for a subset
of the declarations. Shared functions here also exchange records, arena
loans, a target-sized value and booleans. An attempted import with
`--target` gave `--target requires a standalone K or Beam source file`.
With 2f0700f0 the
compiler supports multi-file targets and more record arguments. The
existing join keeps private declarations and their probes together. A pop before child
iteration failed Lean's cutpoint check in both equality helpers. Using
an append-only queue and cursor increased peak live entries and passed.
Binding the quotient in the row image loop to a local also fixed a
cutpoint failure. Checks cover duplicate and missing names, risky byte
comparisons, single-precision arithmetic, signed 64-bit slices, nonzero
arena budgets and large local arrays. The initial scan had no hits.
The largest fixed arrays total 1,920 bytes in any one function.

The compiler changed to 378c10b8 during the first expanded run. The
coordinator's silent findings report has no entry for js/value. The
new checker rejects unresolved calls. The local preflight still checks
the entire joined unit, including the ABI probes, before compilation.
The module also built in a fresh output directory with an absent Rust
tree. The native build approved 1,109 of 1,786 sites with 677 residual sites.
These figures are compiler reports under entry assumptions. The full
Wasm build then lacked an arena runtime. The index-only driver in Node
uses the address of the slice descriptor as its first argument.

## Evidence boundaries before review

The reviewed workload had 185,960 operations. The three-arm workload
used 185,158 intact operations plus bounded probes. Pilot then had a
fixed five-million-step budget and copied slice arguments. Splitting
two 50,000-member inputs into 400 objects preserves all keys, values
and order within each chunk. A correct concatenation of chunk results
cannot establish that the whole-object sort is correct. The randomized
800-call trace supplies 2,949 byte-distinct rows. The widest 38,164-byte
window also runs twice with a required hit for every retained row.
These checks leave long-range replacement and ordering to both complete
native runs and the unchanged Rust suite over the adapter. The private
handle test checks shape address changes, metadata preservation and
failure reset. The 32 named mutations require a successful Lean build followed
by an ordinary false result. Traps and compiler errors fail the harness.
An earlier run reported `graphql False 0` because adding a missing-type
case made the substring [ {} ] ambiguous. Selecting the expected
GraphQL fallback message instead made that mutation observable again.

## Independent audit preparation

The original inventory counted an extra terminal line in each file.
`wc -l` counts 3,027 source lines and 1,723 replayed test lines.
The full check verifies these counts against Rust.
Its adapter keeps public data layouts and lifetime glue. Scalar equality,
object promotion and the refusal for indexing a scalar now call K. A
manually constructed positive `NegInt` exposed an unwanted minus sign
that ordinary parsing could never generate.

In a plan, `Some(TypesId(u32::MAX))` and a missing element need distinct
encodings. A child at depth 65 takes the depth error even if that child
is absent. Eager validation also changed observable results when syntax
or GraphQL errors preceded an invalid index, or a matching field or enum
made a later bad entry irrelevant. The adapter now carries invalid IDs
and table lengths as data. K selects the first result and formats the
panic payload. Subprocess probes compare stdout, stderr and whether the
process failed. Slab probes cover metadata count priority, section limits,
short writes and retries. Other private probes bound arena capacity to
exercise allocation refusals on the updated compiler.

The independent `kmutate` runs used a 4,898-call sample from Rust and the
private probes. Across 28 files, two declaration files had no mutation
sites. The sweeps rejected 878 of 1,039 faults. Reapplying survivors
after adding probes rejected 93 more. The remaining 68 have individual
explanations, including 23 changes after the cut in vendored text.lsrk.
The mutation tool counts any command failure as a rejection, including
a trap or build error. Only the 32 named mutations above require
an ordinary false result. The full run checks the decompressed fixture
against a fresh Rust sample. The post-review sweep below supersedes these counts in both ledgers.

An additional reachability check used Clang coverage on the archive.
I joined the same K and ABI probes as oracle/fault.py, emitted C with
`--dev --lean --force-all-checks`, compiled it with oracle/fault.c using
`-O0 -ffp-contract=off -fprofile-instr-generate -fcoverage-mapping` and
fed it the decompressed sample. After `llvm-profdata merge`, the counts
from `llvm-cov export` were positive for all 151 functions whose names
start with jv_ in the top-level K files. This measures function entry
only. The regular check does not require LLVM coverage tools.

## Single timing observation
One invocation of ./check.sh bench on the shared host parsed a fixed
mixed document and wrote compact JSON 10,000 times per sample. Each
iteration checked against the same expected bytes. The order alternated.
This run preceded the monotone-key fast path and expanded enum diagnostics. It also predates the snapshot substitution. The samples describe that earlier build.
The Rust path allocates the returned String. The K path stages output
then copies it to a reusable 512-byte loan. These results have no
statistical or release significance.

| Pair | Rust ns | K ns |
|---|---:|---:|
| 1 | 6941558 | 6318717 |
| 2 | 6892546 | 6319629 |
| 3 | 6860496 | 6371917 |

GNU time reported 138,332 KiB maximum RSS across the whole command,
including compilation. This observation cannot separate runtime memory
by implementation.

## Historical integration at 2f0700f0

The first audit archive at 32ed29428 ran across a compiler rollout.
The final provenance guard stopped it with `Compiler, toolchain or
reference changed during check`. The independent sweeps above used
378c10b8. After merging the update I copied the new compiler into
scratch and matched its SHA-256 to the distributed executable. The
rerun used the coordinated pin and a fresh git archive of 9a723f226
on Linux x86-64. Checksums of every file in the archived crate matched
before and after the run. The standalone build used an output path
containing a space with RUST_TREE unset.
The joined K was byte-identical to the full build and to the adapter
module. The Darwin sanitizer and linker branches have no macOS arm64
run here.

All 1,518 three-arm tests passed. Both native runs and the adapter
matched all 185,960 vectors. All 12 panic and priority probes matched.
The tests refused all 32 named mutations. Lean reported 600 emitted checks on the optimized module and
958 when checks were forced. The same module backs all six files in the
scratch build. The 32 unchanged crate tests, all 11 exact-core-fetch
tests and the exact-js-ibex slab parity test passed. The latter covers
both UTF-8 byte and UTF-16 code-unit offsets. Rung 3 records this native
integration result. Pilot still had the omissions described above in this run.
Four index checks passed in Node. The full Wasm build reported
`<stdin>:1561:29: error: unknown type name 'LaserArena'`.

## After independent review

The auditor found no mismatch in unmodified K. The missed regression
was an eighth retained hit. A single pass over colliding rows exercises
insertion. The second pass exercises hit retention and the third exposes
eviction. A new payload arriving before the eight old hits makes the
opposite off-by-one observable. Ordinary prefixes give these tests the
same collisions through the public Rust API and K. The original forced
collision test remains.

The final independent mutation sweep used 9d7587d8 and 4,914 sampled
calls. It rejected 976 of 1,039 changes across 28 files. The explanations
for the 63 remaining cases include 21 outside the text prefix used by
the join. The u32 pool-offset sum in slab.lsrk cannot overflow native64
usize. In the Wasm32 limit vectors it must report overflow. The private
probes now include offset-table retries, bounded publication, cache
allocation refusal and split, ASCII and UTF-8 boundaries in snapshot 006.

The previous view protocol rebuilt its UTF-16 map for each read. K now
fills a caller-owned table tied to the validated slab. A non-ASCII UTF-16
open can scan the pool twice to size and fill the table. A read checks
the header, layout and requested cell. The table stays immutable until
the view is dropped. An attempted arena slice conversion failed for u32,
so the view lends an explicit Slice[u32]. The edit loan never escapes.

Binary search over a native sorted object now takes one FFI round trip
per key comparison. The row cache builds one head per parsed node and
a link per materialized row. The chain selects candidate handles, then
K compares the raw bytes. Constructing new cache entries uses a helper
with its own arena. Reusing an outer moved arena across loop iterations
failed the compiler's ownership check. Cache hits still parse the input,
and a poor hash distribution can lengthen chains.

The scaling probe counts completed comparisons. At 200, 800 and 3,200
successful lookups it observed 1,353, 6,987 and 34,317 respectively. At
each size all string reads used the original open view. The two-reply
check also compares returned bytes and the number retained. Instrumented
adapter timings include counter and ABI costs. They are unsuitable for
extrapolating the single earlier mixed-document timing observation.

The grammar driver compares a million iterations on each of 19 entries
in one process with the original Rust library. It exercises malformed
inputs and error order alongside positive cases. Known nonfinite
numeric inputs can produce NaNs with different payloads across targets.
The numeric observation canonicalizes NaNs and keeps every other bit.
A nonfinite slab cell yields the public error. Generated inputs and
the fixed replay serve different purposes. The former compare through
the public adapter. The latter run on both native arms, Pilot and Wasm.

### Verification on compiler 9d7587d8

The joined module passed verification and certification. The new native
and adapter builds report 1,135 Lean approvals out of 1,828 sites and
693 residual sites. The earlier module had 677 residual sites. The
modules differ in both compiler and code, including the new cache and
loan paths. The optimized module emits 611 checks and elides 359.
Forcing checks emits all 970. These counts describe different compiler
stages. Verification leaves runtime checks and relies on lowering,
the ABI and the native toolchain. The forced ASan, UBSan and Linux
leak check replayed the entire Rust corpus without an error.

All 1,539 tests passed across optimized native, sanitized native and
Pilot. The main module contributed 1,102, the writer 4, reader 22,
shapes 408 and ordered trace 3. Imported unit probes run again in each
module. This is a count of test executions per arm. The vector count is
185,976 on each arm, with no fuel exhaustion. The large shape and trace
tests use separate budgets. The two native replays each checked 135,044
retained hits in 478 repeated windows. M5 and the other 32 named
mutations all built and returned an ordinary false result. One earlier
archive stopped before executing these mutants because the driver
looked for a sequence name in binary data. It now selects cache cases
from the named K functions.

The adapter produced the exact vector stream. All 25 individual skips
and a Rust fallback with identical output were rejected. The unchanged
suite passed 32 tests against each implementation. The integrated
workspace passed 11 exact-core-fetch tests and the exact-js-ibex slab
parity test. All eight panic messages and four earlier outcomes matched.
The generator seed and per-entry results are in evidence.json.

Node ran four Wasm32 index checks and all 185,976 operations in the
245,108-byte freestanding module. In the first trial, limit vector
30,511 reached a pool overflow before the native section bounds error.
The driver now accounts for 10,976 out-of-range array indices and six
slab additions whose checked sum exceeds 32-bit usize. These are modeled
width differences from native64 Rust. The comparison did not run a
separate Rust Wasm build.

The final run used a clean git archive of 7e2f40c8c on Linux x86-64.
Both the standalone build without RUST_TREE and the full check returned
success. The standalone output directory contained a space. The crate
file hashes before and after agreed. The combined interval was about
286 seconds with warm Cargo and compiler caches. The writer took 33.1
seconds and the ordered trace 177.5 seconds. The batches overlap each
other and the integration build. Host load, compiler changes and cache
state all affect these times. This run cannot establish a cold-build
time or isolate a speedup from any one change.
