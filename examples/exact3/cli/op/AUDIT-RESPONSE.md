# Audit response for cli/op

## Round 3 follow-up on F10

The independent audit did not recheck this partial row. The local
integration now always runs the same test sources against the stock
crate and adapter. oracle/adapter/compare.py compares all test outcomes
by binary and name. A changed failure name, a missing test, a crash or
a mismatch in counts fails the gate. Both raw logs remain available.
The same three governance failures on both sides still prevent rung 3.
The differential gate can pass with this exact agreement. No test is
filtered. The rejection of a renamed failure was checked independently.

The current K handles selection, path joining and error text. The adapter
retains the open Handler, lends ordered map entries and transports
Diagnostic and serde_json values. Each of the five bindings is checked
for both a skipped operation and a discarded result. The generated
comparison covers a million Outcome::new tuples including malformed
input and a million typed path cases in addition to 6,000 prior results.

## Earlier audit history

### F9. Requests, path bytes and ownership

New cases exercise empty cwd, strict key prefixes in both orders, empty
relative paths and invalid Unix bytes. All four changes the reviewer
reported surviving laser test now fail mandatory tests. Additional cases
cover reused tape, wrong argument tags, missing cwd, malformed JSON,
three siblings, the end of the fixes array, and short output or traversal
buffers. All 6,000 native comparisons matched.

The row is partial at rung 2. The K implementation owns ordering, lookup,
type decisions, path joining, verdicts and traversal. The Rust adapter
provides the Handler function pointer, typed native declarations, borrowed
map values and JSON transport. Panic formatting moved to K in Update 7. A static call convention
does not replace the first-class callback type.

### F10. Earlier integration failure

Both the adapter and Rust control pass 44 cases including all four op
tests and one added consumer test. Both fail the same three record tests.
The earlier gate exited nonzero. The current gate compares both lists.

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
