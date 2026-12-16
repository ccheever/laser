# Flow audit response

This records the earlier audit. The [current report](REPORT.md)
supersedes its counts and both native owner mutation samples.

The audit found two observable differences. Both reproduced before the
fixes. The [Rust calls](oracle/audit_cases.rs) are shared by the recorder,
the paired executable and the supplemental Cargo test. The ordinary check
regenerates [the audit vectors](oracle/audit_vectors.lsrk) from the pinned
Rust tree and checks their bytes. `./check.sh konly` replays the committed
copy with no Rust tree. All 15 tests in this unit passed on each of
native-o3, native-asan-ubsan and pilot.

## F-1. Cloning authored breaks

Before c14470a882 the paired driver exited 101 on each of the first two
fixtures. Cloning `"a\nb"` produced `"a\u{2028}b"`. The break occupied
bytes 1..4 instead of 1..2. The second fixture became seven U+2028
characters between a and b, with nine cells instead of eight.

The adapter now lends the exact byte interval, kind, source and style
of each stored row. The new K owner checks the loan and appends those
bytes to its own storage. The virtual break operation still synthesizes
U+2028 when requested. The new tests compare every item including byte
ranges, every UTF-16 offset of the fixed inputs, cells, edges, styles,
and sources. The first clone now gives three text cells and `"a b"`.
The mixed clone yields `"a \u{b}\u{c}\u{85}\u{2028}\u{2029}b"`.
[Alignment cases](oracle/generated.rs) now clone LF alongside tab, CJK
and atomic data. The [owner driver](oracle/store.rs) exercises accepted
and refused byte loans.

## F-2. Reversed source ranges

Before 380ffcffc0 the paired executable exited 101 and
`test_te_audit_2` failed in all three native arms. A decorated empty
inline at 5..2 between a and a space followed by b lost that space.
[Paragraph compaction](paragraph.lsrk) now requires `lo < hi` for a
nonempty source. The result is `"a\u{2060} b"` with four cells. The
fixtures include 5..5, 5..6 and a box closing at 0..0 after text at 9.
The directed test restores the former predicate and requires failure.

## G-1. Missing paragraph cases

| Fault | Regression |
| --- | --- |
| A5 | A first nonblank scalar inside a paint-only box prevents blank-leaf conversion. |
| A7 | The first LF in a PreLine box is preserved. Only the predicate on line 46 is mutated. |
| A8 | A blank leaf ending at 3..9 publishes 2..9. |
| A9 | A paint-only span containing a space between a and b produces `"a b"`. |
| A10 | The second empty cell after a decorated root is undecorated. |
| A11 | The exact u32 endpoint succeeds. One more byte returns −1 before charging work or writing a row. |
| A12 | A leading decorated empty inline at 0..2 followed by a space and b yields `"\u{2060}b"`. |

The independent [graph generator](oracle/graphs.rs) adds one million
cloned inputs with sibling spans, different styles, authored empty
positions, backwards ranges and unmatched ends. It leaves the earlier
million scalar cases and million malformed inputs intact. The page
driver now compares 419 paragraphs and 64 views at widths 1, 7, 128
and 257. The audit fixtures also run in the linked supplemental test.

## G-2. Probe followed by a Rust answer

The [two fill controls](oracle/dirty.py) act only after K successfully
writes `"a b"` for `"a  b"`. One changes the first byte to X. The other
shortens the result by one byte. The generated gate requires an
injection and a dirty-output comparison failure for each. A missing
second call fails the gate. The [linked check](oracle/linked.py)
independently requires the public API to expose `"X b"` in an
instrumented Cargo test after the unchanged suites have run.

The scratch copy with the original Rust body on −2 returned success
on both challenges, violating the gate. The real adapter produced
comparison exit 86 on both, with `"X b"` and `"a "` respectively. The
generated run also compiles two fallback controls. One skips the fill
and one discards it after calling K. Both return the unperturbed value.
The other 64 entry controls cover skips, wrong returns and masked
scalar challenges. They do not establish sensitivity to every possible
change in an output buffer.

## G-3. Fresh directed execution

`FLOW_FRESH_DIRECTED=1 ./check.sh` forced execution of all 81 previous
directed cases and eight new ones. The test report for each must be
complete, contain a failed comparison, and record no exhausted fuel.
A5 failed two tests. A7 through A12 and the reversed-range regression
each failed one. The [receipt](oracle/sweeps/directed.json) binds the
outcomes to each joined program. The [run log](evidence.json) records
the commands and an empty reuse list. Each native arm passed 260
tests before mutation. Wasm passed 34 replays. The separate guard
unit passed six tests on each native arm and six on Wasm. The linked
engine passed 81 with seven ignored. Balance passed three and typeset
passed twelve. The release suite separately ran three ignored cases.
The supplemental replay matched 757 values and the dirty challenge
returned the altered value.

The [combined engine](joined.json) matched those suites and observed
135 native returns. The join wrapper translates only verified physical
line counts for three bidi files to the lead's terminal-field convention
in scratch. After the unchanged suites run, a paired token and break
cursor test observes three otherwise unused core calls. Its 55 values
matched, alongside 292 lead and 757 flow values.

## G-4. Sampled mutations

The six changed inputs were the item owner, paragraph compaction,
paragraph owner, views, access and publication. The last four replay
the expanded vectors. The fast stage refused 192 changes. The full
replay refused the remaining 23. Each sweep used two jobs, seed 1
and a maximum of 40 changes. No new run timed out. The four unchanged
samples retain their pinned reports. Across all ten modules 361 of
375 changes were refused initially. Of the 14 previously surviving
changes, 12 have [follow-up tests](oracle/sweeps/recheck.tsv) and two
have [equivalence arguments](mutation-survivors.tsv). The 19 retained
follow-up rows include separate trials of ambiguous operator positions
and a whitespace retry. Sample refusals can include process errors.
The three-arm directed comparison above requires actual failed tests.

## Large input and remaining ownership

`./check.sh large` used the public dispatch above i32::MAX for two
2,147,483,648-byte strings. The clean string was borrowed. Leading
spaces followed by x produced one owned byte. Both values and Cow
variants matched Rust. See [large.json](large.json). This comparison
covers normal collapse only.

Both source files remain partial. Rust drives the clone loop and
retains typed projections, public mutable Flow storage, opaque
AuthoredPercentage, release holds, checkpoint polling and the final
owned Cow and ShapeParagraph. See [coverage.csv](coverage.csv) and
[BLOCKERS.md](BLOCKERS.md). All four vendored base files matched
snapshot 007. No base change was necessary.
