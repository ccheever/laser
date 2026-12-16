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

## Verification and failure handling

[Observed] On the compiler identified in [evidence.json](evidence.json),
the three production files verified with 152 of 329 local sites approved
and 177 residual runtime checks. The combined production Wasm module
had 375 approvals and 358 residual checks. The 178 lead vectors and
four private protocol tests passed with the 218 additional replays
on optimized native, forced-check ASan/UBSan and Pilot. Wasm compared
all 396 vector results. The generated sweep covered a million trials
per entry, including 683,479 malformed UTF-8 inputs. Supplementary
comparisons covered 65,025 document pairs, 19,600 path pairs and
1,112,064 Unicode scalars.

[Observed] The checks refused all 62 targeted production mutations,
five adapter bypasses and [11 fixture faults](oracle/controls.tsv).
Of 120 sampled edits 114 were refused. The other six matched the
[lead's equivalence ledger](../mutation-survivors.tsv). One adds a
comparison after exhausting both paths. Two affect guards made redundant
by the quote size preflight and final caret. Three write the current
value at equality. The automatic and targeted samples can overlap.
The first run collected fresh samples. Repeating the unchanged production
replays reused their validated scratch records.

[Observed] The initial 98,432-byte Wasm test frame exceeded the default
65,536-byte stack. The smaller output buffer described in the lane
blocker log left all inputs intact. A first draft failed LSR0108 on
unlabelled equality calls and an overbroad label edit also changed the
function declaration. Both were corrected. Changing a shell script while
a check was running produced a shell syntax error after the production
audit. The finished group command ran from the beginning and exited zero.

[Observed] The first integration attempt stopped recording after an
abort in the test binary. Its recovery pass initially missed Rust's
`- should panic` annotation and raised `no progress in remaining tests`.
The parser now accepts that annotation while still counting the actual
failure. A fresh run enumerates the test binary, retries only outstanding
names with a single test worker and records the name printed immediately
before any subsequent abort. Each abort and unsuccessful command stays
in the result. The Rust stack size and assertions are unchanged.

## Integrated comparison

[Observed] The [report](REPORT.md) and [evidence](evidence.json) retain
both Cargo exits, the recovery batches and each failing name. All 33
required tests and all 19 dependent tests passed on each side. Neither
side had a unique failure. Equal failing names do not establish equal
diagnostic details. The full Contract suite remains red on the pin and
blocks rung 3. The group changed no shared declarations or Rust tests.
