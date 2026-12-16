# Independent audit response for modules/door

The review examined the door tree at c669f95907 and confirmed the nine
[coverage rows](coverage.csv). Both findings concern detection of a
regression. The shipped code agreed with the reviewer’s public inputs.
All nine files remain at rung 3, with two complete sources, five
partial sources and two replayed test files.

## Finding 1. Enforce K response-predicate evaluation

A successful call to the session owner tells us nothing about whether
the separate schema evaluator supplied the answer. The method-level
controls therefore remain in place alongside a new symbol-specific
check.

* [The public probe](oracle/ownership.rs) registers a single admission
  predicate requiring a rate below 10. It sends valid replies at 9 and
  10. Unmodified Rust accepts the first and returns a protocol violation
  naming the predicate for the second.
* [The driver](oracle/run.py) compares both public answers before
  instrumentation. [The instrumented binding](oracle/visits.py) records
  the answer byte after the successful native return of
  `ms_evaluate_response_predicate`. Its ordered answers must equal
  the independently obtained Rust results.
* Two more processes change just that byte after return. Reversing
  refusals must make both deliveries succeed. Reversing acceptances
  must make both deliveries fail with the named protocol violation.
  A panic, missing evaluator call or unused evaluator answer fails
  this check. The counts appear under `rung3.predicate_controls` in
  [evidence.json](evidence.json).

I reproduced F1 in a disposable copy by keeping Rust predicates keyed
by loan ID and substituting the Rust schema evaluator in resolve. The
public output still matched. The new check rejected it with
`('ms_evaluate_response_predicate returns', [], ['1', '0'])`.

## Finding 2. Duplicate detection precedes the length limit

The old focused replay passed with both the original loop and A1, which
limits the duplicate scan to earlier buffers. [The new cases](oracle/calls.rs)
use the auditor’s field `a` with a four-byte limit. The table shows
unmodified Rust results recorded in [the vectors](oracle/vectors.txt).

| Lengths in input order | Case | Result |
|---|---|---|
| 4 | at_limit | Admitted |
| 5 | over_limit | byte length 5 exceeds max_bytes 4 |
| 4, 1 | duplicate_at | passed more than once |
| 5, 1 | duplicate_over | passed more than once |
| 1, 5 | duplicate_later | passed more than once |

The native comparison repeats the single oversized buffer and the
oversized-first duplicate after 300 successful calls and completions.
A1 now fails the focused replay at `duplicate_over trap=0 mismatch=15`.
[The directed suite](oracle/mutations) permanently includes the exact
loop edit and compares its outcome with an unmodified control.

## Additional checks and ownership

* [The bytes test](oracle/private/bytes.lsrk) checks unrelated request
  rows, the u32 length boundary, an unbounded declaration, foreground
  and the diagnostic switch. [The reply test](oracle/private/reply.lsrk)
  checks stale wakes, unknown IDs, cancellation with and without a
  pending row, retry fields, predicate order, trace detail and epochs.
* The reviewer also noted a Rust walk over JSON parents in lib.rs.
  [K now measures and writes the dotted path](storage.lsrk). The Rust
  adapter loans the output buffer and converts the UTF-8 bytes.
  [The storage test](oracle/private/storage.lsrk) covers array indices,
  object keys, empty names, dotted names, missing fields and short
  output. [The native test](oracle/native_checks.py) covers temporary
  UTF-8 names. Remaining Rust projections and traits are itemized in
  [BLOCKERS.md](BLOCKERS.md).
* All eight vendored base files match snapshot 007 byte for byte,
  including the five flagged in the historical stale list. The check
  queries the published snapshots each time. The command recorder now
  replaces the source directory before expanding the scratch directory
  abbreviation, so similarly named checkout directories stay portable.
* Compiler 3214567e became active during the initial merge. The checks
  use that compiler and rustc 1.100.1. The driver requires complete test
  batches and verifies the name and outcome of each replay and directed
  control. [Research notes](research.md) include the initial integration
  build failure and its correction.

See [REPORT.md](REPORT.md) for the clean run and
[the per-file mutation table](oracle/mutations-report.tsv) for the
compiler used by each sample. Earlier audit results and fixes are
preserved in the research notes and Git history.
