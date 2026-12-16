# Window cases audit response

The independent review found gaps in the evidence and no differing
Rust and K answers. The test claims remain one replayed file and five
partial files at rung 2. Run `./check.sh review` for the short controls
and `./check.sh` for the full differential and native integration.

## 1. Nonzero item gaps

[The Rust generator](oracle/keyed.rs) constructs seven indexes and
resizes them before issuing 2,184 window queries. Of these, 1,872 use
a nonzero gap (4, 2.5, 0.1 or 1e300). Another 312 use zero. The
offsets include both adjacent floats around the total height and the
first estimate. The full check rebuilds [keyed.z](oracle/keyed.z) and
compares its uncompressed bytes. K builds the same trees and checks
status, work, offset bits, both bands and every segment. The original
9,967 queries are still present. The focused `gap_sign` fault changes
subtraction to addition and fails its test.

## 2. Key lookup

The additional stream encodes the initial keys as bytes with cumulative
ends. Each pin carries separate presence and length fields so the empty
string, an absent pin and a missing key are distinct. K inserts keys,
hashes them and resolves pins through `cp_index_window_pins`. Successful
and refused calls compare the full visit and logical read deltas. The
original position projection remains useful for large physical trees.
Both `hash_checked` and `pin_miss` fail in [the short run](oracle/review.json).

## 3. Comparator self-test

The runner uses [fault_check.py](oracle/fault_check.py) in its ordinary,
portable and review paths. The full comparator checks 17 valid batches
and 17 deliberate corruptions or refusals. The short check uses six of
the valid batches and all 17 negative controls. Four cases fail with the
reply comparison disabled. The comparator caught an unchecked infinite
root in a new malformed narrow-edit fixture during development. The
driver now validates the final root after the edits. Splitting key setup
and query decoding into separate functions resolved a Lean cutpoint
failure on the combined driver. The verified driver has 466 approved
sites and 647 residual checks.

## 4. Sweep scope and provenance

The coordinator caps a sweep at 40 faults. A fresh seed (17) exercises
the expanded 286-site driver, including the keyed path. The cheap stage
refused 35 faults. The second stage refused three of the other five.
There were no timeouts. The two [survivors](mutation-survivors.tsv)
affect setup work or an unreachable equality. The [manifest](oracle/sweep.json)
records the pins, compiler binary hash, raw results, 55 file hashes and
the assembled index hash. The runner verifies the input hashes, totals
and one-to-one survivor explanations. In a separate scratch copy I
changed geometry, storage, frames, corpus, base text, the keyed vector
and the replay driver one at a time. Each invalidated the record.
The sweep is a sample. The four focused faults supplement it.

## 5. Exit status

The normal runner compares all named outcomes, counts, event streams
and census bytes. Its only allowed failing baseline is one named census
failure with matching diagnostics and exit 101 in both plan runs, one
failed target each, the exact 81-app ledger and 83-app output hashes,
a passing dependent and passing AppKit checks. It reports
`matched_pinned_census` with `integrated: false` and exits zero for
that result. A mismatch fails the command. [Gate controls](oracle/gate.py)
exercise the clean case, the pinned case and 19 regressions without
building Rust. Review mode also checks the four focused faults without
waiting for the full integration builds.

## Progress on the partial rows

The combined adapter now uses the windows, rows and data libraries.
Ten bypass controls run original tests, one control per instrumented
entry. The driver requires the corresponding calls and
checks the observations against Rust. The remaining typed graph,
render, settlement and delivery work is listed in [coverage.csv](coverage.csv)
and [BLOCKERS.md](BLOCKERS.md). The K index still has a 2^30-row cap.
The lists group owns CSS parsing. This group makes no parser coverage
claim.
