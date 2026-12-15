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
