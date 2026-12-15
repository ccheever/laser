# What the values port established

## Scope and ownership

The assignment covers nine source files and one Rust test file. The
implementation has 17 K files. There is no Rust input to the K join.
The driver imports the frozen declarations in types.lsrk and joins
functions in the lead's order. The aggregate and standalone programs
use the same production bodies. In standalone mode the program takes
the three host-property helpers it needs from params. The rest of the
prefix comes from foundation, tags, locales and the lead's copies of
base, syntax, kernel schema and num.

K owns spelling and grammar choice, computed string-arm lookup, lexical
links and memoization, transform composition, overflow pair order and
uncertainty, field placement, replacement text and refusal decisions.
The borrowed projections and their lifetimes are described in
[the interface](README.md) and [the handoff](NOTES.md). K uses caller
storage for variable-sized work, including four scratch words per
computed-arm node. A failed rewrite leaves the input generation intact.
The overflow caller can retry capacity failure with more scratch.

Local helpers include formatting in format.lsrk, numeric sign and whole
integer checks in literals.lsrk, CSS suffix handling in containment.lsrk
and track token boundaries in style_syntax.lsrk. The safe-area, detent
and image-edge checks in admission.lsrk and style_checks.lsrk use local
names for the schema rules absent from the joined subset. The lead
supplies the shared numeric reader and writer. No platform math function
is needed here.

## Evidence and limits

The scratch oracle adds observers to a copy of the pinned workspace.
It keeps the original functions and includes the three original
values/tests.rs cases. They issue five arm queries. A sixth query
exercises a successful match binding. Comparisons include the offending
span and actual visit count. The new capture also borrows the original
overflow case sequence for order checks. The 2,879 rows cover 24
families. The 21 extra observations in oracle/bindings.txt check adapter
paths that can otherwise return the right default by accident.

The stock suites run first against the replacement modules, with no
generated comparison bodies installed. The driver then replays the
private observers through that adapter and checks both files byte for
byte. It runs each binding bypass in its own process after a clean
control. A skipped call must be reached and cause a mismatch or a
failing test. Some bindings are reached only by the additional probes.
The two suite traces in evidence.json describe actual stock coverage.

The generated native test uses a deterministic grammar with repetition.
Each iteration checks 20 entries, including style admission on a rotation
of 15 rows, prop admission on five props, and choice transforms. The
separate optimized target-name comparison has its own seed. A million
iterations per entry does not imply a million distinct values or full
branch coverage. Generated Rust free functions are installed only after
the stock runs. They can share providers with the replacement code.
The committed vectors independently check against the original workspace
and run on the three K engines and Wasm. The native and Wasm test count
includes schema tests and private checks as well as vector batches.

The integrated caller still uses Rust for the other groups and crates.
Pure type projections can infer unused leaves eagerly. This matters for
cost even when the K visit count matches. The parent will have to supply
the corresponding checked generation and producer replies. No performance
claim extends to whole-program lowering.

## Faults and friction

The first mutation passes missed a successful match binding, malformed
attribute ranges, the two gap rows and the exact lower bound of one for
orphans and widows. Added probes retain all original cases. The private
role test checks an empty edit even when the caller ignores its bytes.
The seeded kmutate sample is three faults per source with seed 41.
The one equivalent comparison has its proof in mutation-survivors.tsv.
This is a sample of the mutation space. Bypass tests check that a
binding matters, without proving every branch within it.

A nested transform scan needed separate argument and function scanners
for Lean to certify the loop boundaries. On Darwin the system linker
handled the installed SDK where ld64.lld rejected its TAPI file. The
driver changes the linker choice for laser test only. The lane report
records earlier failures and their output. Residual sites retain runtime
checks. Shared declaration imports avoided a second copy of the lead's
records. The group still joins function definitions for cross-file calls.

## Target-name baseline

[Raw paired samples](oracle/bench.log) came from `./check.sh bench`.
The benchmark validates one million generated inputs, then repeats the
first 4,096 names 128 times per timed sample. Eight pairs alternate
which implementation runs first. Each side accepted 283,776 out of
524,288. Median Rust time was 2.934 ms (178.7 million calls per second)
and median K time was 22.076 ms (23.75 million calls per second).
The K path was about 7.5 times slower here. It includes a binding call
and UTF-8 validation on each typed Rust string. Combined peak resident
memory was 2,572,288 bytes. It cannot be assigned to either side.
These are initial shared-machine measurements of one predicate.
