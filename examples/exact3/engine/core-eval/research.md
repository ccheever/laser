# Core evaluator study

Strings started with UTF-16 ordering. Valid UTF-8 orders supplementary
scalars together. Moving lead bytes EE and EF after those scalars handles
the BMP exception. Validation precedes comparison, an extra scan over
Rust str. No allocation. The six original comparisons and invalid UTF-8
ran on three arms. A seed of 41 gave 4096 matching Rust comparisons.
Lean approved 20 of 27 sites in this slice. This proves no sort order.
The initial test missed ld.lld and the Wasm build missed wasm-ld-21.
oracle/env.sh uses the existing Rust toolchain linkers.

The full workspace build failed with "can't checkout from
'https://github.com/expo/ibex3': you are in the offline mode (--offline)".
The isolated manifest initially missed exact_stdlib (E0433), then all
13 unchanged integration tests passed with the dependency declared.
Benchmark rule fixed before measurement. Alternate optimized Rust and K
on identical UTF-8 pairs, check result sums and retain raw elapsed times,
a Rust repeat and memory costs. No shipping or integrated parity inference.

The UTF-16 cursor carries the low surrogate when a substitution splits
a pair. Clamping uses saturating conversion for truncation including NaN.
Five three-arm and Wasm tests cover the small vectors. The 10,000 byte
quadratic case runs in the native oracle with a full MiB destination.
2,048 seeded tuples matched including split endpoints and replacement
failures. All five edits in oracle/mutate.py failed. The portable writer
uses no heap and returns a separate space refusal. Matching rescans each
candidate and templates are read at each occurrence. No speed claim.

The exact-num substitute in numbers.lsrk scales a binary significand
with powers of five and two. It checks both adjacent decimal candidates
using a prefixed local copy of examples/decimal, retaining more exponent
range for long input. The three rounding rules differ at ties.
4,105 inputs times four modes matched Rust including subnormals.
This spends stack and repeated conversions to avoid a host float printer.

After merging the revised parallel rules the Rust harness collects test
inputs by inserting observation calls in scratch copies of the test
callers. Assertions stay active. Public results come from the unmodified
path dependency. HTML is private so a scratch include compiles the same
pinned helper. The original remainder test uses Rust % as its oracle.
The deliberately unchecked string test catches three expected panics.
Rows carry operand bits, length-delimited bytes and exact output or error.
The first observer compile lacked Ordering (E0433), fixed by re-exporting it.

The first quadratic replay spent over a minute under Pilot, stopped by
PID. A lower bound for $ prefix or suffix copies now refuses before
materializing a known oversize substitution. Every retained UTF-16 unit
contributes at least one output byte. The same Rust 1 MiB rejection runs
under all three arms. The larger native differential still uses 1 MiB.
Remainder uses scaled binary subtraction, including signed zero.
The first report covers 1,138 vectors, seven rejected edits and 400 of
570 sites approved. This is section evidence only.

The local exact-plan value codec uses counts on aggregates, a tag on
options and little-endian numeric bits. Depth-limited positional output
and typed records walk a K stack. Schema parsing validates first, then
rescans requested keys, respecting last-key wins. All 9,226 original
record calls and 12 extra calls matched in a 239-test replay. Stable
merge keeps two runs of pairs in caller workspace. Join publishes the
separator even on type rejection. The list-only replay passed nine
three-arm tests including six extra sets and 32 seeded sorts.

[observed] Locale inputs come from Plan format records, with an English
constant from contract/lower/cldr/formats.json for empty locale. Local K
ports cover exact-num civil dates and exact-stdlib wall clipping. Lean
rejected 13 cutpoint checks until ranges over record fields used local
bounds. The first native formatter comparison found 2,956 differences.
The nested floor conversion silently produced day zero. A minimized case
is in lane BLOCKERS.md. Truncating then adjusting negatives left 64
mismatches, all percent zeros or negative zeros shifted to three digits.
Skipping that shift for zero yielded 14,252 matching native answers.
The formatter-only replay passed 134 tests including the 13,376 fixture
rows and original day-key cases. Compiler table-generation assertions
remain Rust dependency tests. K consumes the records as data.

The first English compact mutation changed the condition from shown
less than m+1 to shown less than m. All 13 tests passed because the
English table never moves exactly one digit. Retained a fault moving
every scaled magnitude one extra place. The initial joined Lean failure
reported “function 88 failed Lean cutpoint check” and the range
reproducer is in BLOCKERS.md. Compiler update 1 permits integer record
declarations in sibling modules. This crate passes records across
helper calls and still needs the fixed join.

The wire replay passed twelve tests with 201 executions, 199 linked
sources or link failures and 66 expanded size boundaries. The program
uses the plan format's opcodes with packed u64 operands. A K frame
partitions stack, local and callback words and yields scope requests.
Predicate calls are observed across two runs. A rejected attempt loses
unpublished storage. The frame needs more memory than Rust for large
temporary values because the backing buffer keeps all intermediates.

## Final differential and integration

The two modules contain 5,013 local K lines including tests. The
base Unicode table and case mapper come from snapshot 002. The shared
route value, codec and URL files came from c26088e8. The local codec
restores the JSON depth invariant as described below. The core-route
declarations and location sources came from f751932a. The build
joins the latter in their published order, removing the individual
import and export directives as the upstream harness does. Local additions cover Exact3's plan type and opcode
projections, core value budgets and NaN policy, core-route positional
records, route matching and transitions, stdlib text, number and calendar
helpers, exact-num decimal conversion and motion's pinned libm sine and
cosine. trig.lsrk uses the fdlibm kernels with a local large argument
reduction over the 1,584-bit 2/pi table. The 214 trig traces are a sample.
Bit equality on every large input remains unproved.

The reference produces 26,824 rows across 46 files, 7,749,884 bytes
excluding the locale data files. Of these, 615 exercise calls, mapping
and arithmetic, 82 exercise routes and 160 exercise error messages.
The 896 link comparisons include 880 successful Rust literals, each
also type-checked against the adapter. All 436 tests in the full replay
passed on the three arms. The evaluator exports 35 embedded
tests and the redirect module has three. Their Wasm builds occupied
357,555 and 158,023 bytes. All 38 passed on native, ASan/UBSan, Pilot
and Wasm. Lean approved 2,630 of 4,058 evaluator sites and 2,220 of
2,561 redirect sites. The 1,769 residual checks stay in the generated
code. Verification covers the declared portable claims. Functional equivalence requires separate
evidence.

The depth fault on the inner walk survived (11/11 passed) because the
outer container rejected that same depth. The replacement at parent
aggregation failed at row 64. All 39 retained mutations were rejected.
The list and results are in oracle/mutate.py and evidence.json. The focused compiler input
removes unreachable helper functions
and unrelated cases of the test interpreter. The unmodified run always
executes the complete interpreter. Earlier strings tests predate the
change in replay policy. Later K tests target private bookkeeping.

The isolated workspace uses the original integration tests by path and
the inline test modules verbatim. The reference's host trait declarations
and enum layouts come from the pinned file. The first adapter build
failed with E0425 for escape_html. Adding its K forwarding function
restored all six assertions. The adapter passed 12 inline and
13 integration cases plus ten core-data cases. Eleven additional ABI
tests passed in both the reference and adapter. Actual scope implementations
and host effects remain external. The Rust side contains the signatures
and symbol table for generated code. Every selected opcode runs in K.

The shared workaround catalogue clarified the f64_floor failure.
An unresolved call can return zero even in a successful build. A scan
of the joined unit found only declared functions, constructors and
the expected primitive conversions, bit, array and slice operations.
No dynamic eq_at calls or duplicate top-level names appeared. The
route copy uses the same explicit scratch discipline. Scoping a view
inside an if true block ends its read loan before buffer reuse.

## Completing calls and evaluation

The initial E0616 result reflected private data in exact-core-route.
The test workspace now builds a separate copy of that dependency with
visibility widened on the stored route data. This keeps the original
oracle intact. The projection uses the actual scope even for a frame
running a different plan. The optional fifth field selects K request
167. K performs typed canonicalization before the verb, falls back to
the raw URL on refusal and consumes the reply once. The first Wasm
fixture lacked the id=id parameter mapping. It failed with
“Error: laser_test_ce_redirect 0”. Adding the mapping from the compiled
route declaration exercises both the successful and rejected path.

Generic callable parameters still fail with LSR0005. The closed
handler table and events 161 and 168 let a host-defined handler
delegate one instruction at a time to its live frame. A regression
loads a slot, invokes length, pushes a number, adds and finishes
through this path. The exception representation now stores one row
per nested context. The K formatter walks these rows iteratively,
including question placement and the debug cause in request failures.

The host lends variable-capacity buffers. K owns offsets, growth
requests and relocation. Only the live word ranges need saving before
a pure interval. The byte cursor rolls back over unpublished writes.
A regression forces both kinds of growth after a marked read and
checks that the effect count stays one. This avoids portable Arena
support. Storage still scales with expanded occurrences and the sum
of intermediate values. The u32 ABI requires addressable buffers.

K records the source and destination interval of a clone. ce_origin
follows the ordered intervals backwards. The adapter uses these
offsets to recover Rust allocations, including equal but distinct
children in a stable sort. A check already underway when the adapter
changed failed with E0425 for ce_origin and ce_list_handles against
the previous generated bindings. A fresh build regenerated both.
A release build that selected only the oracle crate exposed E0463
for exact_core_eval and exact_plan. Cargo placed dependencies in
separate build directories. The harness now passes rustc all output
directories from Cargo's JSON records. The native comparison then
matched all formatter, number, string and order samples. A standalone
archive of this crate passed check.sh build from a different directory
with RUST_TREE and all lane variables unset. It produced both Wasm
modules and ran the 14 exported tests.
The two vendored location files codec.lsrk and model.lsrk have a
trailing blank line in their published versions. They remain byte
identical to their sources.

oracle/audit.py checks both joined programs for unresolved calls,
duplicate declarations, eq_at, Slice[i64], suffixed float literals
and fixed arrays. The f32 round trip uses two typed conversion
operations. The Wasm linker reserves one MiB for the stack.
Tests cover boundaries in the pinned programs and selected extra
inputs. Unseen URL grammars, Unicode diagnostic escaping and extreme
floating point inputs still merit independent differential testing.

## Pre-audit checks on compiler 378c10b8

The old `while h[5]==0` in the vendored route writer lost its invariant
during lowering. A plain loop now checks the depth invariant before an
explicit break. The test constructs 128 nested lists and checks the
256-byte result, then adds one more list and expects refusal. Decimal
arithmetic already uses local f32 conversions. There are no f32 literals.

A git archive at 6d846d952 passed both the build without the Rust
source tree and the full check on Linux x86-64. Hashes and membership
of all 93 archived crate files were unchanged afterward. macOS arm64
remains untested here. The linked K adapter reproduced all 26,824
reference rows at runtime.

The toolchain is Rust 1.100.1. The adapter re-executes the harvested
workload with freshly linked K functions. Table lookup and dynamic
handler selection cross the ABI at runtime. The Rust symbol table still
supplies addresses for generated literals. A first link in a reused
Cargo target failed with an undefined reference to laser_ce_handler.
The build script now tracks the output directory and both generated
libraries and bindings. The adapter workspace uses an explicit build
script path to avoid Cargo reusing one from an earlier scratch package.

K checks the full host index before conversion. The adapter translates
a bad table access into the panic expected by the reference. The
counter tests also observe failed additions. The parent retains updated
counts when its depth and size both overflow, with depth taking priority.
A failed child measurement returns before touching the parent. Tests
cover exact capacity, malformed inputs at exhausted capacity, invalid
field ranges, callback stack discipline and missing output storage.

For fault isolation, the native runner in `oracle/km.py` builds the
actual copied K sources. The harness can run without Rust inputs.
`oracle/corpus.py` compares the committed corpus with fresh reference
output during the full check. The only normalization is the NaN result
of a floating remainder. The route projection uses a separate module,
so its tests contain their own tables and expected URLs.

Comparing marker dispatch against the unmodified reference exposed two
assumptions. A 15-bit packed index had limited the size of the marker
list and the scan had assumed increasing PCs. The pinned toolchain uses
the last equal index in a sorted slice. K now searches per step and
reserves the final index code for a full lookup by PC. The additional
shared test covers a 32,769-element table, duplicate entries and
out-of-order steps. Repeating kmutate after this edit rejected all eight
wire faults. The results table counts that file once.

The first seed sample left 68 surviving changes. The expanded tests
cover private counters, status precedence, UTF-8, copy origins, typed
JSON, locale selection, route transitions, numeric cutoffs and malformed
wire inputs. Separating the initial collection count into a helper
moved one fault in the deterministic sample. Reapplying the original
`if t==5` to `if true` change manually failed `test_ce_empty_size`.
The reserved u32 length is also tested in a helper, so checking it
needs no four GiB allocation. Sampling eight faults per file kept the
work bounded on the shared machine. This samples conditions first and
leaves many arithmetic and literal faults outside the campaign.

The second run covered the same 22 files and rejected 165 of 168
faults without timeouts. The declaration file has no mutation sites.
The remaining three changes affect an unused legacy flag, an invalid
UTF-8 lead byte and a zero assignment. See mutation-survivors.tsv for
the conditions that make them equivalent. The per-file counts in
mutation-results.tsv cover local implementations and the locally
modified route dependency. Unchanged upstream snapshots are separate
crates and are excluded from the sample.

## One baseline run

UTF-16 order over 1,024 fixed pairs, repeated 64 times per sample.
The alternating order and repeat control are in oracle/main.rs. The
optimized binaries used the same seed and all checksums agreed. This
run was at the evaluator checkpoint before route and call expansion.
The comparator did not change afterward. Times are nanoseconds.

| Rust | K | Rust repeat |
|---:|---:|---:|
| 2085480 | 4645903 | 2100168 |
| 4342813 | 6756700 | 4386445 |
| 4354715 | 6502643 | 2171181 |
| 2181971 | 4610757 | 2326994 |
| 2128781 | 4514295 | 2136807 |

K was slower on every pair of samples. It checks UTF-8 on both inputs
and crosses the generated ABI for each comparison. Both comparison
bodies use scalar or iterator state and allocate zero heap bytes per
operation. Input strings total 44,012 payload bytes before capacity
slack, with 49,152 bytes of String headers on this host. This is a
storage accounting baseline, without allocator overhead or process
RSS. Timing noise is visible in the repeat control.

The brief counted the empty field after the last newline in each file.
The audited inventory uses `wc -l` throughout, totaling 5,185 Rust lines.
The Rust tree is a source snapshot without .git. Its revision in the
evidence comes from the lane manifest. The compiler revision and rustc
version come from Git and rustc during execution.
