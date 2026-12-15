# Reader study

The published crate contains eight unit tests in de/error.rs. The runner
extracts their inputs and the unchanged translate_position body into scratch
and adds three boundaries. Position uses snapshot 002 UTF-8 validation.
A column falls back to bytes when a prefix splits a scalar. The first 11
comparisons passed on all three arms with 47 approved and 37 residual sites.
No parser credit follows from this helper. Snapshot 002 number is reserved
for binary64 conversion.

K owns lexical boundaries, decoded string bytes, radix and decimal grammar,
calendar arithmetic, nesting, duplicate detection and published event links.
No Exact3 crate dependency. The only shared dependencies are unchanged
snapshot 002 text and number. Local bt_encode handles escape emission.
The cursor stays private. Cross-file record imports do not help a standalone
Wasm build. Explicit target builds concatenate sources in scratch.

First native replay found 4 of 783 fixtures, 1 of 50 boundaries and 139
of 10,000 mutations different. Examples include accepting an extension
of an array of tables and choosing a duplicate before an invalid scalar.
The next run had 24 of 100,000 mutations different. Matching lexer
recovery and delayed integer conversion left 13 of one million. All 13
were conflicts on arrays of tables whose bodies had errors. Rust commits
those tables only when it sees the next header or EOF. K now defers that
error. Comparison includes key lookup, types, strings, signed and floating
bits, and ordered array elements. Dates retain the original byte range.

## Baseline protocol

piece-ceiling reads one two-row UTF-8 document with a nested array and
selects the first integer ceiling. Rust parses to Value, performs the
lookup and drops it. K reuses private event and decoded-byte loans and
performs two public lookups. Alternate order for thirteen pairs of
10,000 operations and retain all samples. Summarize the final eleven
pairs by medians after two warmups. Count requests and cumulative bytes
in a separate build using a counting Rust allocator. Record the K loan
size separately. This measures a caller-visible query, with different
internal representations. It cannot establish performance parity.

Corpus editing added 26 discrepancies in 100,000. Rust decodes the rest
of an invalid header before testing descent through an existing scalar.
The numeric decoder also diagnoses redundant 0D and uppercase radix
prefixes before interpreting E as an exponent. At one million template
and 500,000 fixture edits, trimming the last incomplete inline token too
far caused three regressions. One further input was accepted by the pin
despite extending an array of tables through a longer dotted path.
Restricting the immediate-parent rule and preserving whitespace in
unfinished quoted tokens resolved these. Seeds remain in cases.rs.
Representative old outputs follow. The lane scratch logs first, second,
third, fourth and fifth hold the development comparisons.

    invalid/array/extend-defined-aot.toml got 65 want Err(-23) duplicate key
    invalid/string/bad-escape-03.toml got -16 want Err(-15) missing escaped value
    invalid/table/append-with-dotted-keys-03.toml got 65 want Err(-16) duplicate key
    invalid/table/newline-04.toml got -6 want Err(-7) missing table open
    edge44 got -5 want Err(-7) string values must be quoted
    corpus492690-invalid/array/extend-defined-aot.toml got -26 want Ok(0)

The original Wasm driver read a one-byte Boolean result as a four-byte
batch counter and reported `{"name":"laser_test_bt_retry","status":0,"code":769}`.
It now checks Boolean tests for byte 1 and document batches for word 0.
The first timing build failed with E0425 on black_box and E0502 borrowing
the benchmark loans. Qualifying the function and sizing the loans before
borrowing fixed the harness. The initial position generator treated an
integer as a string and the first mutation selector hit two source sites.
Both were isolated to scaffolding. The SDK and loan diagnostics are in
the lane BLOCKERS.md.

## Baseline result

[Raw samples](oracle/bench.csv) give medians of 15,675,542 ns Rust and
6,742,709 ns K per 10,000 lookups including parsing. The paired median
ratio was 0.440. For a 99-byte input the allocator saw 27 requests and
9,663 cumulative bytes from Rust, zero requests from K. The K caller
supplied 960 reusable bytes. Stack frames, peak live bytes and code
loading are unmeasured. The allocator probe observes Rust allocator
calls only. The K no_alloc certification provides separate evidence.
With this small document and a shared host there is no adoption claim.
Sibling lookup scans prior children. Wide tables can take quadratic
time. No hash table or hidden allocation was introduced.

## Final checks and scope

[Evidence](evidence.json) records the build and counts. Lean approved 569
sites and retained 340 checks on each target. All three public functions
certified no_alloc. The 188 replay tests comprise 176 document batches,
11 position checks and one storage contract. The import test runs
separately. All 37 mutants compiled and failed runtime comparisons.
The native differential agreed on 1,500,850 documents, including the
same fixtures and boundaries as the replay. Counts overlap. This samples
compound errors without proving complete equivalence for arbitrary input.

The registry package lists no integration test target. The scratch overlay
uses its original eight unit tests and nine doc examples, plus six tests
from exact-piece-table. Only calls to DeTable::parse and translate_position
go through K. Some tests concern serialization or source counting and never
call the reader. The dependent still owns validation and typed projection.
The adapter must allocate Rust representations to keep those APIs. K owns
the document reader and caller-funded event representation independently.
The coverage rows distinguish this integrated subset from borrowed queries
and unported mutation, conversion and serialization APIs.

The first repository check passed but npm's update notifier contacted its
registry. The npm debug log recorded `http fetch GET 200 https://registry.npmjs.org/npm 212ms`.
This was outside the lane's Cargo-only network allowance. Use
`npm --offline --no-update-notifier run check` for the repository check.
