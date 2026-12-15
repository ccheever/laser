# Audit response for engine/stdlib

## F1 and F2. Pinned case mappings

The new vectors reproduced the old table's failure before the fix.
U+0277 now uppercases to U+A7DD and the inverse lowercase also matches.
The 41 changed scalars include U+1DF95 mapping to SS. The original
Darwin claim about the full case maps is withdrawn for the pinned
toolchain. That evidence recorded no Rust version.

oracle/unicode.py generated unicode18.lsrk from UnicodeData.txt,
SpecialCasing.txt and DerivedCoreProperties.txt for Unicode 18.0.0.
Its header records all three SHA-256 digests. The join retains the
snapshot algorithms and replaces both data constants. The native
comparison passed all 1,112,064 scalar values for space classification
and both case maps, plus 20,000 seeded rows across 13 operations.
The integration suite passed nine originals and 78 contract-types tests.

## F8 and F9. Test status and boundary coverage

src/tests.rs is replayed. All nine Rust tests are harvested. The line
counts follow the assignment, which counts the empty segment after
the final newline. That adds five to the 569 newline characters.

The new vectors and private tests cover second-operand NaN, 2^63 index
length on native64, exact and short case and time buffers, JS whitespace,
November, bad date separators and digits, reverse calendar differences,
the two wall limits, time-zone clipping, rounding across midnight and
the minimum decimal exponent. The 33 mandatory mutations include the
15 stdlib cases previously accepted by laser test.

## F2, F5 and F6. Reproduction

The shared driver forces Rust 1.100.1 and verifies rustc -V. Evidence
records the actual compiler version and the Laser binary SHA-256 as
well as pins. It uses the supplied tools, RUST_TREE, output directories
and Cargo cache. Offline builds require the pinned dependencies in that
cache. No script selects a lane or a private registry. The driver uses
portable copies, a native C generator harness and Python resource usage.
Without wasm-ld both targets still undergo Lean verification and the
evidence records the skipped Wasm execution. These reruns used Darwin.
Linux execution has not been independently verified here.

## Mutation replay

Run engine/wire/oracle/sweep.py with Python 3 from this directory.
It invokes kmutate on each local implementation file, including generated
K, with seed 1 and up to 40 faults per file. Its command joins sources
from the temporary copy and calls every test export in the Lean-checked
native development build. The samples exclude vendored dependencies
and standalone test files. The regular check runs the curated mutations
under all three laser test arms. The sweep is a sample, not a proof of
exhaustive branch coverage.

oracle/km-summary.tsv counts sampled faults after targeted replays
of survivors. A nonzero exit includes compiler and runtime refusals.
mutation-survivors.tsv explains equivalent cases. See evidence.json
for the full check's distinct counts.
