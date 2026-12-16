# Render study

## Scope and evidence

[Observed] The checkout already has K implementations of both source files
and an adapter. The initial [lead study](../research.md) captured two fmt
fixtures and the two overlay refusals. The separate EOF case in
`formatter_refuses_unknown_flags_extra_paths_and_invalid_source_without_writing`
changes both whitespace and the final terminator. The group oracle reads its
original literal, invokes the pinned printer and diff, and compares every
output byte on all three K builds. This catches regressions a check for
the presence of the newline marker alone would miss.

[Observed] The native modules share CliSpan, CliChange, CliWriter, CliRange
and CliDiagnosticKey directly. Only the Wasm driver concatenates the files.
The backing loans are synchronous. No new local replacement of a base
helper or dependency schema is needed. The staging, ownership and benchmark
rule are in [README](README.md).

## Integration inputs

[Observed] The additional oracle records each invocation of the original
formatter tests. It uses the test's sorted `sources()` and the two calls to
the Rust printer for each of 86 corpus, use and app sources. The other
direct printer tests add four calls. For these 176 pairs the comparison is
the complete diff between the input and the Rust printer output. This is
additional differential coverage even when the original test calls only
the printer. For all 14 CLI invocations the K test checks status, stdout and
the resulting file. Only the temporary directory of the CLI input path is
removed from the diff headers and arguments. Rust still checks the original
absolute-path command and asserts the syntax error in stderr.

[Observed] The 28 editor invocations preserve both files, actual arguments,
stdin, exit status and ordered session replies. On admitted calls the
oracle queries both files through the real Rust session, including one
line beyond each document and the actual error spans. K interprets the
relevant flags, stores the override through the shared context table and
queries the K renderer, checking each complete excerpt and the overlay
and disk request sequence. Usage errors must produce no reads. The
`--name --stdin` spelling, conflicting modes, sibling refusal and repair
are distinct traces. These tests exercise the report boundary of every
case. Rust supplies the compiler result and checks the full plan, symbol
JSON, declaration and file effects in the original tests.

[Observed] The command grammar in the K test helpers is limited to these
fixture operations. It cannot stand in for the command group's production
parser. The JSON, compiler and printer are external producers, with no
implementation credit here. The Rust test harness, private selector copies
and generated K tests carry no source credit.

## Baseline

[Observed] On this host the [nine raw pairs](oracle/bench.csv) have medians
of 1,553,584 ns for Rust and 14,059,375 ns for K per 2,000 returned strings.
The allocator reported 28,000 calls and 9,998,000 bytes for Rust, 2,000
calls and 426,000 bytes for K. These are cumulative Rust allocator requests
including the string copy. The K stack and native runtime are outside that
counter. The optimized K path took about nine times as long on this shared
machine. The test has no independent noise control or integrated timing.
It provides no evidence for replacing shipping Rust.
