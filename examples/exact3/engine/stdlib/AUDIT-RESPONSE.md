# Audit response for engine/stdlib

## Round 3

The independent Linux run confirmed all five rows at rung 3 and passed
87 integration tests. It rejected S3, S4, S6 and B1. Snapshot 007 now
contains the Unicode 18 tables, so there is no override. The current
native run covers 1,112,064 scalars and 1,000,049 seeded and edge rows.
The reference exercise includes nonzero calendar and wall time results
so a default result cannot pass. Each of 15 calls is tested both skipped
and with its returned value discarded.

## Earlier audit history

### F1 and F2. Pinned case mappings

The new vectors reproduced the old table's failure before the fix.
U+0277 now uppercases to U+A7DD and the inverse lowercase also matches.
The 41 changed scalars include U+1DF95 mapping to SS. The original
Darwin claim about the full case maps is withdrawn for the pinned
toolchain. That evidence recorded no Rust version.

oracle/unicode.py generated unicode18.lsrk from UnicodeData.txt,
SpecialCasing.txt and DerivedCoreProperties.txt for Unicode 18.0.0.
Its header recorded all three SHA-256 digests. Snapshot 007 later
replaced the duplicate constants. The native
comparison passed all 1,112,064 scalar values for space classification
and both case maps, plus 20,000 seeded rows across 13 operations.
The integration suite passed nine originals and 78 contract-types tests.

### F8 and F9. Test status and boundary coverage

src/tests.rs is replayed. All nine Rust tests are harvested. The line
counts follow the assignment, which counts the empty segment after
the final newline. That adds five to the 569 newline characters.

The new vectors and private tests cover second-operand NaN, 2^63 index
length on native64, exact and short case and time buffers, JS whitespace,
November, bad date separators and digits, reverse calendar differences,
the two wall limits, time-zone clipping, rounding across midnight and
the minimum decimal exponent. The 33 mandatory mutations include the
15 stdlib cases previously accepted by laser test.

### F2, F5 and F6. Reproduction

The shared driver forces Rust 1.100.1 and verifies rustc -V. Evidence
records the actual compiler version and the Laser binary SHA-256 as
well as pins. It uses the supplied tools, RUST_TREE, output directories
and Cargo cache. Offline builds require the pinned dependencies in that
cache. No script selects a lane or a private registry. The driver uses
portable copies, a native C generator harness and Python resource usage.
Without wasm-ld both targets still undergo Lean verification and the
evidence records the skipped Wasm execution. These reruns used Darwin.

## Mutation replay

The mandatory checks replay the committed vectors in a native development
build, stopping each mutant on its first failing test. A survivor goes
through laser test. The unchanged input must pass first. The independent
sample in oracle/km-summary.tsv records compiler pins by file. Historical
samples retain their original pins and are separate from current checks.

To sweep a changed file, run the shared engine/wire/oracle/sweep.py with
Python 3 from the crate directory, passing the affected filenames. It
uses kmutate with seed 1, at most 40 faults and two jobs. The fast stage
runs the joined native development tests. Survivors run all three test
arms. New samples include a digest in oracle/km-cache.json covering the
compiler pin, sources, tests, vectors, vendored K and replay scripts.
The check verifies these digests. mutation-survivors.tsv gives the
reason for each equivalent edit.
