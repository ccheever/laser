# Observation owner study

## Diagnostic slice

The pinned shlex uses contiguous chunks with a set of available quote
styles. The K writer retains the three booleans and a byte cursor. Base
snapshot 007 supplies UTF-8 validation. The scanner and quoting policy
are local. Exact buffers and one-short buffers run on every vector. The
oracle example adds a sibling to a scratch crate to see private functions.
All 489 message comparisons passed the three modes. Returning the
sentinel invalidates all output bytes. A caller can retry because there
is no persistent state or host operation.

## Typed observation and audit

Base 007 pull and ignore drive a named or positional visitor. K keeps
field presence separate from defaults, then validates ids after parsing
the entire document. The projection uses one LoObservation at the front
of a variable-width row and a separate decoded text region. Eight bytes
of little-endian tuple length precede the compact tuple in SHA-256.
Base provides the string codec, decimal digits, spans of validated UTF-8
and SHA-256. The field visitor, tuple and pretty formatting are local.

One million generated inputs compared decoded observations by pretty
serialization and recomputed digests or by exact error. The generator
found 447,083 accepts and 552,917 refusals. Fixed cases exposed distinct
serde diagnostics for negative integers and strings. Malformed ignored
containers, unusual visitor type diagnostics and depth edges still need
broader evidence. No claim of full serde parity.

For the audit K uses ordered arena indices, including a separate identity
index built only when there are removals. Inserting out of order moves
a suffix. Lookups use binary search. The unit group's pure catalog exports
supply gate, host and file checks. The guard, timing and dispatch groups
remain separate owners.

## Integrated control

The crate's counters require debug assertions. A release test build failed
with seven E0599 errors at Work::counts. The standard test profile exercises
those counters. The raw reference tree has no Git index. Direct runs of
the two table tests failed with "fatal: not a git repository". The stock
and adapter trees now have independent Git indices and Cargo targets.
With the system Command Line Tools, the guard control reported
"xcrun: error: unable to find utility \"simctl\", not a developer tool or in PATH".
The driver selects the installed Xcode developer directory for both test
processes when available. It does not change the machine selection.

Both versions passed 18 library cases and the macOS binary test. The
selection includes the daily reader whose hourly publisher advertises
a trace, plus the all-tier selection and two table checks. The
binary exercises a missing timing input, successful selective refresh,
missing capture, exit failure and interruption, checking durable bytes.
The review fixture adds eight event logs under the original Guard and
21 audit calls from the checks tests. Generated bindings check every
Rust slice length. A separate control builds a correct-scalar bypass at
each binding and checks that the call record detects it.

A typed request carries a phase across synchronous completions. The
state machine checks sequence and slot generation, latches cancellation,
preserves the first failure and orders disposal and lock release. K
completion tests exercise these paths independently. The original
interruption case uses dispatch's existing child cancellation. The
original file exposes no general asynchronous cancellation entry.

## Storage and failure tests

The adapter lends directory handles by index. The K traversal keeps a
stack, decides retain versus descend, and asks the caller to grow before
accepting another entry. The K delta combines ordered metadata indices
and keeps the last metadata for a repeated lossy path. Trace writes are
pretty rows interleaved with delimiters from lo_trace_frame. The host
holds the OS handles and writes each chunk. The aggregate request for
a directory or file still covers multiple physical OS calls. A general
operation-by-operation comparison of failure and cancellation is open.

Native generation compares the event reducer with the original loop
extracted verbatim from Capture::finish in a scratch example. This
isolates the scanner from filesystem costs. The complete capture runs
separately in the eight Guard fixtures. The seeded generator produced
968,768 valid logs and 31,232 invalid UTF-8 byte strings. For the invalid
ones it compares the UTF-8 admission decision. The OS read error string
remains the responsibility of the host.

The first malformed type projections reproduced a raw exponent and
escaped string spelling in diagnostics. Rust renders the binary64 value
and the decoded string. The visitor now uses base_display with JSON
formatting and an in-place debug writer for common string escapes.
Control bytes, a surrogate pair, negative zero, over-wide integers and
scientific notation have fixed Rust vectors. Remaining risks include
Rust Unicode debug escapes for nonprinting scalars, deeply nested
malformed ignored fields and inputs too large for a single u32 window.

## Benchmark

The refresh command workload takes six ids from the checks tests and
runs 10,000 passes per sample, alternating optimized Rust and K within
ten pairs. The K call includes the host allocation, ABI and checked
conversion to a Rust String. Both returned 3,300,000 bytes per sample.
Rows of oracle/bench.csv give round, implementation, byte count and
elapsed nanoseconds. Median times on the shared Mac were 5.19 ms in
Rust and 6.74 ms in K. A second run of the paired executable with
`/usr/bin/time -l "$CARGO_TARGET_DIR/release/examples/trace" bench`
reported 2,031,616 bytes maximum RSS for the process containing both.
There is no isolated per-language memory measurement. The samples
include contention from other builds and cover only message construction.

## Harness findings

One rerun accidentally reused an instrumented library from the capture
target when Cargo saw older timestamps in a fresh stock copy. The log
contained `hourly::apple_trace::observe_trace_capture ... FAILED` and
the comparison raised `AssertionError: failed`. The stock tree now
gets a fresh module timestamp and capture has its own Cargo target.
Stock and adapter must both succeed and run the same cases. The binary
test clears the environment, so the binding witness also inherits its
output directory at compile time. The driver requires all entry markers
on macOS. A retired public path helper first left an additional ABI
entry and the control inventory raised AssertionError. That helper now
lives behind the K audit read plan, with a test-only exposure for paths.

The first combined inventory check failed with
`AssertionError: ('trace', 'rows in both ledgers')`. The lead owns those
reservations. A scratch attempt to stage the graph then reported
`base.lsrk: K line 1: shared type \`base_Decimal\` conflicts with a declaration in fields.lsrk`.
The four-group scratch probe uses one declaration of BaseJsonStep.
NOTES.md describes that staging change. The probe exercises the shared
records and leaves the lead's integrated check outstanding.

## Mutation review

The comparisons exposed weak tests around row references, optional
fields, short buffers, malformed escapes, audit lookup by identity
versus id, repeated paths, and capacity to queue directories. The
private tests exercise these boundaries. The audit fixture replay
also compares file reads, row counts and rename visits. An earlier
run rejected stale sweep input hashes with `AssertionError: parse.lsrk`
while the expanded cases were being written. The following sweep still
accepted removal of a syntax check for an unknown field. Three Rust
vectors including a missing colon close that gap.

The sweep command runs the same staged assertions in a Lean-checked
Wasm development build with a per-test timeout. The unmutated suite
also runs on the release Wasm artifact built with tests and on all
three laser test arms. Each of the seven implementation files gets
40 faults. The sweep saves the source and test input hashes, command,
pin and per-change result. A separate diff dump disambiguated the two
false literals in the present-set insertion. The survivor changes the
replace flag. The two equivalence arguments are in
mutation-survivors.tsv. This is a sample of mutations.

## Cost and scope

The audit and snapshot indices use binary search and insertion into
contiguous arrays. Reverse-order insertion may move a quadratic number
of elements. The parser compares each id with prior rows after the
entire input has decoded. That preserves Rust's error precedence but
makes repeated-id detection quadratic in the number of unique rows.
The original table checks exercise the checked-in file. There is no
large synthetic scaling or multi-window claim. The benchmark cannot
predict the cost of these operations.
