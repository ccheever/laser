# Core Text audit response

The independent review confirmed both complete source rows at rung 2.
It reported no wrong answer or trap on the unmodified implementation.
The four changed answers came from deliberate edits. The fixes add
observations of those answers and correct the check's reporting.

## F1. Four accepted edits

The [Rust recorder](oracle/tables.rs) produced 98 layout records and
269 cmap records. The added inputs cover both sides of each decision.

| Edit | Inputs and observations |
|---|---|
| M2, format 12 glyph zero | Two Unicode records for U+005F. A hit mapping to zero, including wrapped zero, must stop with no glyph. A miss reaches the second record and returns 24. Other hits exercise 1, 65535 and 65536. |
| M4, ValueRecord bit 15 | PairPos format 1 with bit 15 in either or both formats. Truncated pairs must fail. Complete records include zero and nonzero values. Controls include no bits and bit 14. |
| M5, class-zero rules | GPOS and GSUB format 2 context and chained context with null and non-null class-zero offsets. Even an empty set at a non-null offset prevents certification. |
| M9, format 4 ASCII mask | Segments starting or ending at 126 and 127. The glyph for DEL can be queried, but it cannot set the high bit of the second mask word. |

The ordinary K tests read the committed binary fixtures. The portable
check also compiles the four edits as isolated negative controls in
[mutations.py](oracle/mutations.py). The unmodified replay has to pass
and each altered replay has to return false. A compile error or trap
fails this gate.

[The separate audit replay](oracle/audit_faults.py) applied M1 through
M10 individually to a clean copy. The baseline passed. M1, M2, M8, M9
and M10 failed `test_ct_cmap`. M3 through M7 failed `test_ct_tables`.
All ten compiled. This check runs without any seeded controls.

## F2. A skipped comparison looked successful

The default non-Apple path and `check.sh portable` explicitly end with
exit 2, `status=incomplete` and `passed=false`. With a Rust tree they
compile the original private certification modules and compare raw
OpenType inputs. The portable declarations use uninhabited font and
table types. They cannot manufacture a Core Text object or answer.
Without the tree, the check reports no live Rust comparison, records
`rust_comparison=none` and leaves `rustc` null. Only the explicitly
requested `k-only` mode can succeed solely on committed replays.
It publishes no integration verdict.

## F3. The check changed tracked evidence

The check resolves caller-relative paths before changing directories.
It writes the run report and Apple case trace to `CT_SCRATCH`, which
defaults to `$CARGO_TARGET_DIR/coretext-k`. The checked-in
[evidence](evidence.json) and [case trace](oracle/cases.tsv) are
explicit snapshots of a reviewed Apple run. Scripts never publish to
these paths.

## Mutation samples beyond the reviewer edits

For each top-level implementation file I ran
`kmutate FILE.lsrk --root . --run 'bash oracle/sample.sh' --jobs 1`.
The runner joins the copied K with every ordinary replay and the
committed fixtures. New tests exercise signed CF endpoints, font loans,
fallback and training guards, clean-run tolerances, Thai and CJK cuts,
space and hyphen proofs, word-cache limits, tab retries, hanging and
glyphless placement. [Raw results](oracle/mutation/) preserve every
sampled site. [Equivalences](mutation-survivors.tsv) include earlier
samples whose sites changed when more K was added.

The samples count compiler errors and runtime refusals together. The
native runner also bounds execution with an alarm. Changing the binary
search in `ct_unit` to include the upper bound can leave it at the same
midpoint forever. The deterministic controls in the portable check
require an actual answer.

## Coverage and ownership

The 26 ledger paths match all 13,164 lines of the pinned Rust files.
Two sources remain complete at rung 2. The UTF-16 subset of ffi.rs is
partial at rung 2. Four more sources are partial at rung 1. The seven
replayed test rows are unchanged. Platform declarations, packaging
and ten test or support files remain at rung 0. No row claims rung 3.

K now converts signed CF token ranges into sorted, distinct UTF-8 byte
boundaries. The adapter passes locations and lengths, the UTF-16 map and
output storage. Cases include surrogate halves, duplicate and unordered
ranges, clipped endpoints, empty input and short loans. Rust retains CF
handles and session storage. The [source ledger](coverage.csv) and
[remaining boundaries](research.md#partial-file-boundaries) name the
other ownership gaps. The vendored base text module matches snapshot 006.

## Verification on compiler update 4

The portable path ran on macOS arm64. This lane did not run Linux.
From a fresh git archive I ran the portable comparison with a Rust tree,
then unset `RUST_TREE` and ran the default check in the same scratch
directory. Both wrote incomplete evidence and exited 2. The second run
did not inherit the first run's table counts. Explicit K-only replay
exited 0. Recursive diffs against the untouched export were empty.
The full Apple run used an immutable archive of fc787af1d. It also
left the source export unchanged and returned 1 for the failures below.

* Native O3, ASan/UBSan, Pilot and Node wasm each passed 85 ordinary
  tests and 21 compiled negative controls. Pilot exhausted no fuel.
* The live portable comparison matched the fixed layout and cmap
  records and one million generated inputs each for kern, GPOS, GSUB
  and cmap. Apple checks additionally compared 14 installed tables,
  11 faces, 3,604,480 proofs and 110 bounds operations.
* The sampler refused 312 of 320 changes. Both certify and fonts
  refused all 40, cmap refused 37, and each remaining file refused 39.
  All eight survivors have an equivalence explanation.
* For Q1, 95 separate adapter subprocesses each bypassed one K entry.
  All failed with the expected marker and no completed call to that
  entry. Every required entry was observed in an unmodified run.
* The Apple check stays red. Stock and mixed ran the same 57 passing
  Core Text cases and 73 passing Apple cases. Both failed the unsafe
  block count, Swift line ceiling and static state checks. The six
  normally ignored tests passed separately. Both plan-specific window
  tests passed on each backend. Both dynamic window tests failed on
  each backend and both boot builds lack `on_interim`.

The [machine-readable results](evidence.json) preserve failures,
diagnostics, coverage and completed call names. The [study](research.md)
describes the comparison limits and the ownership gaps that remain.
