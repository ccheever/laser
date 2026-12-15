# Unit catalog findings

## First slice

The pinned source tree does not include Git metadata. The first attempt
to run all unit tests in that tree gave the following output.

```
git ls-files -z --cached --others --exclude-standard --deduplicate: fatal: not a git repository (or any of the parent directories): .git
test result: FAILED. 28 passed; 14 failed; 1 ignored; 0 measured; 465 filtered out; finished in 16.60s
git ls-files --cached --others --exclude-standard -z -- :(glob)**/Cargo.toml :(glob)**/Cargo.lock: fatal: not a git repository (or any of the parent directories): .git
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.76s
```

The workspace fixture copies the source into scratch and creates a Git
index there. It never writes to the original. Capture wraps the Rust
methods while retaining their bodies in that workspace and records each
distinct triple of operation, arguments and answer. The first projection
covers nine queries. It captured 4,421 triples from the three stock cases
and a boundary test. All 185 replay batches passed on native O3, sanitizers
and Pilot. The Wasm module matched every observation.

The first automated sweep exposed missing cases in the prepare check.
Two edits that removed a loop increment timed out. The initial result was
`131 seeded, 120 refused, 2 timed out, 9 SURVIVED`. A bounded byte loop
now sends each word through the prepare grammar. Added cases discriminate
the test flags from the command flag, incomplete commands from completed
ones, and extra words. The revised 4,821 observations passed 201 batches
in each arm and the Wasm comparison. Each target had 44 Lean approvals
and 13 residual sites.

Only the portable queries in coverage.csv have moved. The input is a
typed Rust string or a validated flag and price projection. Numeric
comparison distinguishes saturating multiplication and the independent
wall and CPU cutoffs. The host still loads and decodes the units, chooses
their dependencies and emits their reports. No file is complete.

## Unmodified baseline

The indexed copy ran 43 library cases. Forty passed, one already
ignored case stayed ignored and two failed. The module registry
integration test passed. The two failures were present in unmodified
Rust before inserting any wrapper. The first names apple/stamp/Cargo.toml
as a missing input of the short campaign. The second reports fixed
lookups and build-directory ownership for existing checks. The
[stock output](oracle/stock-failures.log) includes both failures. The
three original tests selected for harvest all passed in that same run.
The threshold and path work cannot establish selection or discovery
parity, and the full stock test command remains red.

## Mutations and measurement

A follow-up sweep gave `123 seeded, 117 refused, 0 timed out, 6 SURVIVED`
in table_checks.lsrk. An invalid literal followed by an operand reached
a false accepting state in one fault. Extra fixtures now catch it.
The final [ledger](oracle/kmutate.tsv) has 108 of 108 refused in catalog,
43 of 44 in game_scope and 118 of 123 in table_checks. Both sweeps with
survivors exit 1. No fault timed out in the final pass. The six remaining
changes have individual [reasons](mutation-survivors.tsv). Three include
punctuation already allowed, two change a rejecting state to another
rejecting state and one shifts a cursor inside a known root segment.

[Raw times](oracle/bench.csv) use the pinned optimized Rust method and
the generated ABI in the same process. Each sample scans 128 prepared
rows 8,192 times with matched CPU and wall readings. After one warm-up,
11 samples gave median times of 2.27 ns per predicate for Rust, 1.72 ns
for the Rust repeat and 4.01 ns for K. The median paired K/Rust ratio
was 1.80, with a range of 1.38 to 2.35. Repeat/Rust ranged from 0.63 to
1.12. All checksums agreed. The two paths use scalar operations with no
per-query heap allocation in either body. There is no allocator trace
or peak memory reading. Call and ABI costs are part of the K sample.
This is a loss on a small predicate. Keep the shipping Rust.

## Comparison checkpoint

The [group run](evidence.json) now covers 4,897 stable rows and 4,899
fresh observations. The live two additional rows use temporary paths.
All 4,899 distinct cases passed 205 batches per arm. The Wasm runner
matched 9,796 inputs including repetitions. The seeded generator matched
the pinned Rust bodies for a million inputs per query. All eighteen
named faults built and failed a comparison. The adapter passed three
unaltered cases and the contract. Nine early returns failed the contract.
Those checks leave three source rows partial at rung 2. They give no
full-file replay or downstream claim.

The combined check on compiler update 4 reran the named faults and the
full comparison. Its 44 approved and 13 residual unit sites per target
were unchanged. The earlier raw timing and broad mutation sweep above
were collected with the preceding compiler. The joined graph uses the
same source. The root check executes the group in a disposable copy.
