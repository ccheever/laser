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

## Initial verification and failure handling

[Observed] Before the independent audit, the three original files verified
with 152 of 329 local sites approved and 177 residual runtime checks.
The combined production Wasm module had 375 approvals and 358 residual checks. The 178 lead vectors and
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
required tests and all 19 dependent tests passed on each side. In the initial run neither
side had a unique failure. Equal failing names do not establish equal
diagnostic details. The full Contract suite remains red on the pin and
blocks rung 3. The group changed no shared declarations or Rust tests.

## Follow-up on compiler 3214567e

[Observed] Both source files already used the shared K records and K-owned
tables. The two test files already replayed all their inputs. No row changed
status or rung. The excerpt row now names the session lookup and disk read.
There is no floating-point parameter or Rust overflow-mode switch in these
operations. The diff writer sizes loans exactly. The boundary tests exercise
one word short, exact capacity and the first size beyond a u32 length.
At that point the shared adapter could deliver only a single u32 loan.
The group adapter implemented after the independent audit addresses
this limit. [NOTES.md](NOTES.md) describes the lead integration steps.

[Observed] The initial full check on this pin exited 1. Both suites and
their recovery batches returned 101, with identical unsuccessful cases.
The group now checks for errors outside test execution separately, qualifies
the names with their target and compares each unsuccessful status. A green
comparison permits a stock failure only where that same test had the same
outcome. A missing test, a changed failure to an abort, or a new ignored
test fails the check. The original full-suite requirement for rung 3 remains.

[Observed] The first control driver failed to compile with E0277 because
the probe path was a string instead of a borrowed Path. Using Path::new
fixed the conversion to Box<Path>. In the resulting probes, a real K call
must change the observed result on each entry. Only a successful reply is
shortened. An ignored K result and an omitted K call each return the
unmodified Rust value and cause the probe to exit 7. The harness requires
the expected entry name and counts successful replies to distinguish the
two faults. It rejects a crash or unrelated failure in either run.

[Observed] The group JSON checks require the requested entry path and
complete status, the ordered test names and individual outcomes. The
production check already invokes the test files separately and checks the
exit, three-way agreement and test counts. The three mutation samples
retained the compiler pin recorded at collection. In a scratch copy, a
different snapshot label with identical bytes was accepted. A changed
source failed the snapshot check, and a changed compiler, Exact3 pin,
input digest or new vendor content invalidated the sample.


[Observed] With two test workers, the revised gate then rejected a run
with 117 failures on both sides. The stock-only failure was
`resource_clock_advice_grows_with_derives` at 7.2 times for four times
the declarations, against a limit of 6.0. The adapter-only failure was
`four_times_the_uses_compile_in_about_four_times_as_long` at 4.7 times
against 4.6. Both passed in the earlier paired run. These tests measure
thread CPU time. A different competing workload can affect it, but the
cause of the variation is unknown. To avoid running the timing tests
concurrently, the integration driver now uses a single worker on both
sides. The follow-up repeated only the two full Cargo suites and their
recovery batches. No threshold, inventory, profile or assertion changed.

[Observed] The serial comparison exited zero. Both growth tests passed
on each side. Both runs returned 101 from Cargo and passed all 33 required
and 19 dependent tests. Recovery completed 515 outstanding cases after
identifying the abort. The two runs had identical outcomes across all
2,394 Contract tests. Commit `f0ee9eb447` records the earlier two-worker delta in
`previous_integration`. The current evidence covers the new full run.

## Independent audit follow-up

[Observed] The six new long-line vectors distinguish the wrong end of
the displayed window on three columns. With the original body all six
match the Rust output. The [response](AUDIT-RESPONSE.md) identifies the
test and mutation by name. The group had previously documented a limit
at one u32 loan. It now stages a fourth native library and group-local
adapters that also consume and publish windowed data. Only the standalone
lead installer still requires adoption of this change.

[Observed] A first 20,000-step test bound was too small for the 1,002-line
formatter vector when only seven bytes could be borrowed at a time.
It failed on all three test arms. With a 100,000-step test bound the
unchanged renderer passed that vector. Production has no such step bound.
The first paged control shortened both the hunk header and the last line.
The probe now marks only the final signed line. The first supplemental
harvest inserted the quotes before five existing records, so the exact
comparison failed. Appending after every original call preserves their
numbering and the cap and diff replay sources.

[Observed] The one-sided diff path processes data by window. For a
two-sided diff, the memory loan is a flat host vector of u64 cells.
Each reply can request four reads and a contiguous write of up to four
cells. Unwritten cells read as zero. K computes all of the addresses.
This deliberately trades more adapter calls for an unbounded number of
windows, subject to available host storage. The old excerpt benchmark
covers the ordinary path only. No throughput claim is made for the
segmented path.


[Observed] I copied the four modules, shared declarations and the three
referenced base files into an empty directory and unset `RUST_TREE`,
`EXACT3_BASE`, `KPORT` and `LANE_ROOT`. Starting with an empty Laser cache,
each release build produced its static library with Lean checking enabled.
The four builds reported the same counts as the integrated group check.
