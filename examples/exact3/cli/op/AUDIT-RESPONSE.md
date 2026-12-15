# Audit response for cli/op

## F9. Requests, path bytes and ownership

New cases exercise empty cwd, strict key prefixes in both orders, empty
relative paths and invalid Unix bytes. All four changes the reviewer
reported surviving laser test now fail mandatory tests. Additional cases
cover reused tape, wrong argument tags, missing cwd, malformed JSON,
three siblings, the end of the fixes array, and short output or traversal
buffers. All 6,000 native comparisons matched.

The row is partial at rung 2. The K implementation owns ordering, lookup,
type decisions, path joining, verdicts and traversal. The Rust adapter
provides the Handler function pointer, typed native declarations, borrowed
map values, panic formatting and JSON transport. A static call convention
does not replace the first-class callback type.

## F10. Integration stays red

Both the adapter and Rust control pass 44 cases including all four op
tests and one added consumer test. Both fail the same three record tests.
The gate returns failure and records both lists in evidence.json.

    a_check_that_names_nothing_is_refused
      exact-kernel is not a package of the workspace
    every_header_parses
      the check must be one backticked command, or —
    every_tracked_path_is_governed
      trials/: no LLP governs it

Restoring the original workspace files before running the binaries did
not remove these failures. The private inventory and reduced build closure
limit the result. No governance tests are excluded. Other dependent
closures encountered the uncached Ibex revision, as recorded in research.md.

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
