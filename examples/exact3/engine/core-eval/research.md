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

The final joined unit contains 4,142 local K lines including tests.
The base Unicode table and case mapper came from 3303f80b. The shared
route value, codec and URL files came from c26088e8. Each vendor directory
pins its unmodified copies by commit because this checkout has no numbered
release manifest. Local additions cover Exact3's plan type and opcode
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
also type-checked against the adapter. There are 411 passing three-arm
tests in the replay unit, including its ten embedded tests. Testing the
core alone passed those ten, also run as Wasm exports in Node. The final
Wasm file occupied 320,396 bytes. Lean approved 2,256 of 3,547 sites
with 1,291 residual checks. The verify result applies to the declared
portable claims. It does not establish functional equivalence.

The depth fault on the inner walk survived (11/11 passed) because the
outer container rejected that same depth. The replacement at parent
aggregation failed at row 64. All 34 retained faults fail their targeted
tests. The focused compiler input removes unreachable helper functions
and unrelated cases of the test interpreter. The unmodified run always
executes the complete interpreter. Earlier strings tests predate the
change in replay policy. Later K tests target private bookkeeping.

The isolated workspace uses the original integration tests by path and
the inline test modules verbatim. The reference's host trait declarations
and enum layouts come from the pinned file. The first adapter build
failed with E0425 for escape_html. Adding its K forwarding function
restored all six assertions. The final adapter run passed 12 inline
tests, 13 integration tests, ten core-data tests and three additional
ABI tests for handle retention, marker and projected reads, and
capture versus state validation. Actual scope implementations and
host effects remain external. No Rust fallback evaluates an opcode.

The shared workaround catalogue clarified the f64_floor failure.
An unresolved call can return zero even in a successful build. A scan
of the joined unit found only declared functions, constructors and
the expected primitive conversions, bit, array and slice operations.
No dynamic eq_at calls or duplicate top-level names appeared. The
route copy uses the same explicit scratch discipline. Scoping a view
inside an if true block ends its read loan before buffer reuse.

## Limits observed

The adapter passes actual public table fields and identity query keys.
A projection probe on the unmodified dependency failed with E0616
for rooted, redirects and typed_params. Only ordinary launches are
projected. Redirect resolution, rooted seating, typed URL policy and
unusual route precedence remain weak or missing. The Rust interface
can now compile the existing linked literals via generated symbol
tokens. Generic function parameters still fail with LSR0005. External
Step overrides can signal failure or effects, but cannot directly
compose K stack operations in a Rust callback. The error descriptor
retains one question and reader and uses JSON quoting for names.
Deep wrapper chains, unusual debug escapes and extended request
causes can differ. The unmodified untrusted test covers the three
panics from the injected invalid handler.

The wire expands repeated children. The bridge reuses returned input
handles and preserves unchanged branches during in-place NaN repair.
It cannot preserve every interior alias of a newly built aggregate.
The adapter reserves 26 MiB of buffer capacity per active frame
(16 MiB values, 4 MiB result scratch, 4 MiB indices, 2 MiB schema and
text), plus state and wire inputs. A large valid evaluation can exhaust
those buffers before hitting Exact3's limits. A retry after effects
would require a scope transaction. The Wasm Arena failure is reproduced
in the lane report. These constraints keep lib.rs and calls.rs partial.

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

The lane inventory counts newline-separated fields, including the final
empty field of each file. A splitlines audit first failed on bounds.rs
(76 versus the assigned 77). All 14 entries agree with the brief using
split on newline, yielding 5,199 assigned lines versus wc -l's 5,185.
The Rust reference is a source snapshot without .git. The reference pin
in evidence.json comes from the lane manifest.
