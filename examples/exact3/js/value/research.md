# JS value trial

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

The merged tree supplied base snapshot 003. The copies of fields, number
and text under vendor/base/003 are unchanged. The standalone build puts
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
All 826 optimized and instrumented native replies matched. Among them 471
immediately repeated windows checked 134,990 retained hits. The
bounded replay covers 26 operations, including syntax failure,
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
validation and offsets in K. Reopening a slab across adapter calls
is an extra cost. The final encoder sends the typed tree directly in
preorder. This preserves tagged float values without another parse.
The adapter translates keys and native tree layouts. The slot and
operation selected by K determine insertion, replacement, removal or
borrowing. Reserializing names per lookup costs linear time. The original
Rust object uses binary search. K bulk assembly sorts once. K owns the
shape height memo and publishes handles child-first. Shared record
pointers become IDs during marshalling to avoid expanding a DAG into
a tree. The exact-plan subset remains local because the merged plan
directory has no numbered snapshot for this interface.

## Compiler and proof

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
Wasm build still needs an arena runtime. The index-only driver in Node
uses the address of the slice descriptor as its first argument.

## Evidence boundaries

The full native workload has 185,960 operations. The three-arm workload
uses 185,158 intact operations plus bounded probes. Pilot's per-test
budget is five million steps and slice arguments are copied. Splitting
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
against a fresh Rust sample. The two ledgers record the earlier sweeps.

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

## Integrated result at 2f0700f0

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
integration result. The bounded Pilot coverage above still applies.
Four index checks passed in Node. The full Wasm build reported
`<stdin>:1561:29: error: unknown type name 'LaserArena'`.
