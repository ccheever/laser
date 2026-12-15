# Response to the independent tiles audit

The audit reviewed 57ddbe47c. The following changes are on the lane branch.
The next review belongs to the coordinator. [Evidence](evidence.json)
records the local run and [coverage](coverage.csv) records the claim for
each file.

## 1. Signed zeros in chunk reports

[The Rust producer](oracle/picture.rs) replaces the rectangles of two
real visible records with the audit input and calls stock chunk_report.
For the reported order the four observed result words in hexadecimal
are 80000000, 00000000, 00000000 and 80000000. Both zero orders failed on
the old gt_report in native, sanitizer and Pilot runs. The isolated run
passed four of six tests. The vectors preceded the fix in 2c0296739.

[gt_report](picture.lsrk) now takes the incoming value on an equal
minimum or maximum. The six test_rect_union cases also cover a leading
NaN, a trailing NaN, two NaNs and unequal finite bounds. NaN results are
compared by class and all other results by bits. Two deliberate faults
restore strict comparisons independently. Reharvesting on another
machine will expose any difference in the runtime tie rule.

## 2. Change detection, codecs and bypasses

Layer::changes no longer calls PagedMap::changes. The scratch engine
exposes physical keys, page size and shared-page identity. The host
passes both unshared page views to [gt_page](lib.lsrk). K compares
paired slots against canonical snapshots and emits candidates on either
side of a move. K heap-sorts signed key pairs in gt_resolve, removes
duplicates and compares values before reporting changed keys. Rust
dispatches the callback and accounts for inspected physical slots and
distinct candidate probes. The public chunk_map borrow still needs the
typed engine mirror. The mirror supplies no equality decision.

The [physical slot test](oracle/replay.lsrk) covers a moved but unchanged
key, an actual edit, addition, removal, empty pages, order, probe counts
and short buffers. The deliberate R9-A fault makes gt_changed report
every present pair as different. The unmodified rigid-source tests
exercise the engine probe budget.

Cell and Layer have no Data derive. [K codecs](save.lsrk) convert the
standalone cell and keyed chunk payloads, validate key order, hash the
entries and project both differing values. The host supplies engine
reflection, field locations for older schemas, count framing, reader
offsets and presentation of PagedDifference. The stock transcript includes
a save with the flags field moved before the tile number in every cell.

[The skip check](oracle/skips.py) compares a second scratch build to the
stock [witness](oracle/witness.rs), fixture output and arrival results
before introducing faults. It checks the calls in the adapter and two
example drivers against a [committed inventory](oracle/skips.tsv).
It then disables each entry individually, including gt_page, gt_resolve
and gt_get. A missing call, unreachable skip or unchanged successful
result fails the check. The ordinary integration run uses unmodified
tests and unmodified bindings.

## 3. Independent mutations and guard coverage

All ten substitutions are in [the deliberate fault list](oracle/mutations.tsv).
Each must cause a test failure in the affected three-arm suite. A build
error alone does not count. The tests are either [stock vectors](oracle/vectors.lsrk)
or [additional K checks](oracle/replay.lsrk).

| Fault | Regression |
|---|---|
| M1, stale final word | test_insert_before_last_slot writes (15,7) then (0,0) and reads (7,7) plus both original positions. |
| M2, checked digest sum | test_wrapping_page_hash checks each prefix of four chunks at x = 0, 8, 16, 24. |
| M3, old NaN retained | test_rect_union_2 starts with four NaNs followed by finite coordinates. |
| M4, surrogate admitted | test_legend_edges checks both endpoints and their neighbours. |
| M5, malformed placement | test_short_and_stale_query rejects lengths 1 through 18 except the 17-word shape. |
| M6, stale slot 15 | The same test reuses a matching pair of negative cache tags and checks the fresh resolution. |
| M7, command capacity | test_short_sprite_commands tries 511 and 512 words. |
| M8, unaligned insertion | test_unaligned_insert rejects positions 1 through 65 and accepts 66. |
| M9, scan entry sign | The stock sweep and work vectors compare contact and scan counts. |
| M10, saved high byte | test_save_protocol and test_saved_chunks exercise nonzero high tile bits. |

The full check also runs kmutate on each of the ten implementation
files. Each unchanged copy must pass the committed suite. The changed
copy runs all tests that reach the edited declaration. The [ledger](mutation-survivors.tsv)
gives the equivalence argument for each surviving edit. The survey is
a sample, so it cannot establish exhaustive branch coverage.

## 4. Compiler identity and portability

[The driver](oracle/check.py) reads K_PIN or LASER_PIN from the
environment and never consults a pin file. It records the actual compiler
binary's SHA-256, checks it again at completion and records rustc --version.
Cargo artifact locations come from JSON messages. The wasm linker receives
one stack-size argument and symbol checks allow a Mach-O underscore.
The K build uses only committed inputs. See [reproduction](README.md#reproduction)
for the required environment and commands.

## 5. Generated differential inputs

[The generator](oracle/generated.rs) runs inside the full check and
separately with `./check.sh generated`. The seed is 8ecd375fa1432d59.
Each of one million text cases compares parse results or errors and
a spelling result. Cases include malformed UTF-8, varied line endings,
Unicode, control characters, empty rows, bad legends and extreme origins.
419,905 parses succeeded. Each of one million main save cases reaches
key admission and row decoding. 320,398 saves succeeded. An additional
125,000 inputs exercise short first records and malformed counts.
Successful saves compare every word and the digest. Failures compare
the complete engine error including its offset. One million standalone
cells round-trip and another million trials vary the byte length.
A mismatch prints the case and input.

## Vendored sources

The [join](modules) selects the unchanged base snapshot 006 text
declarations and the updated collision wide arithmetic. I checked the
64 vendored files against the merged source tree, including the base
libm routines and license. No generated table is read from Rust at K
build time.

## Local rerun

The full run recorded compiler 2f0700f0 and rustc 1.100.1. All 134
tests passed on each of the three arms and on wasm32. All 91 deliberate
faults failed tests. The automatic survey refused 371 edits and reported
the four documented equivalents, with no timeout. All 52 early returns
were observed and detected. The unmodified Cargo runs agreed on every
named outcome, including the sole failure. This host has Bun 1.3.14 and
registration requires 1.4.5. Both Cargo commands exited 101, and
`./check.sh` exited 1. [Stock](oracle/stock-failures.txt) and
[adapter](oracle/adapter-failures.txt) retain the diagnostics. The
auditor's earlier run on a different host cannot establish rung 3
for these changes.
