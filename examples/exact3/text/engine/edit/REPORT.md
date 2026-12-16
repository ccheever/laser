# Paragraph editing at compiler 3214567e

The edit group tested integration snapshot 6af607bf61 against Exact3
fa6a2bcc. All four assigned paths reached rung 3. No files stop at
rungs 1 or 2. None have independent rung 4 review.

| Rung 3 status | Files | Rust lines |
| --- | ---: | ---: |
| Complete | 0 | 0 |
| Partial source | 2 | 780 |
| Replayed tests | 2 | 781 |
| Total | 4 | 1,561 |

Neither partial source row advanced to complete in the Update 7 pass.
The two previously replayed rows remain replayed. Each inline case also
ran alone against the combined engine. Coverage uses physical Rust lines.

K now owns the styled piece banks and clipping, source admission,
replacement, searchable profiles, safe boundaries, restart state,
canonical stacks, window growth, convergence, shape tickets, lease
retirement, line remapping, publication and metrics. The cache retains
the exact alignment and style words. The source owner stores authored
decimals and accepts byte pages and wide positions. The caller retains
immutable provider data, layout callbacks and contiguous typed projections.

## Checks

The full group check passed. See evidence.json for commands and pins.
The initial baseline matched the previous evidence byte for byte.
The repository gate passed 22 budget tests, issue formatting and
2,549 LLP references. The four vendored base files matched snapshot
007 byte for byte.

* Lean on native64 and wasm32 reported 380 approved and 256 residual
  sites apiece. The separately built source, profile and cache owners
  reported 145/90, 195/163 and 258/89 approved/residual sites.
* All 2,273 recorded inputs passed in 34 tests per optimized, forced-check
  sanitizer and Pilot run. The wasm32 replay passed 34. All 29 directed
  K faults were rejected. Unchanged fixed faults reused their recorded
  outcomes after the joined program and tests matched their hashes.
* Stock and staged builds each passed 81 exact-text tests, three
  exact-text-balance tests and three additional release tests. The
  ordinary run ignored seven. Four Unicode cases still require the
  unavailable pinned EXACT_UCD_DIR fixtures. All eleven assigned
  cases ran, including both hourly streaming cases.
* The checks matched 9,209 receipts and 18 additional transactions.
  Skipping each of 35 native calls and replacing each successful answer
  with an error failed the selected test in all 70 runs. Successful
  stock tests failed all 35 corresponding return requirements.
  These stock controls select a public result. They cannot substitute
  a Rust handle at a private K-only boundary. One million
  generated cases included 933,095 refusals and two million windows.
  Another million sparse splices compare u64 positions around 4 GiB.
  The invalid single bytes were rejected by Rust at the str boundary.
* The wider seeded sample rejected 345 of 384 changes on first pass,
  with 38 survivors and one timeout. All 44 targeted operator probes
  failed as expected, including the timed-out search. See
  mutation-survivors.tsv for equivalences and ambiguous positions.
* Five paired release samples gave median elapsed time of 89.5 ms
  stock and 177.8 ms integrated. Median peak RSS was 11.25 MiB and
  37.50 MiB respectively. Both retained a maximum preparation window
  of 29 existing scalars.

## Blockers and next work

* src/edit.rs (601 lines) needs a checked owner-scoped borrow for
  contiguous text and line views. The adapter still calls the Rust
  preparation, selection, balance and exclusion providers. The paragraph
  and profile also need paged loans and wide receipt coordinates.
* src/edit/source.rs (179 lines) now uses bounded byte loans and u64
  positions, but the generated arena still caps piece and payload
  counts at i32::MAX. The style arena also reserves a default row.
  K needs paged row storage for full parity.

See BLOCKERS.md and repro/ for the compiler cases. NOTES.md lists
the requested provider methods. The scratch layout conversion adds
two methods to expose private percentage words. The reference stays
unchanged.

The combined check includes the existing itemize/buffer.lsrk file
locally because the merged native list omitted it. The lead can add it
to the manifest. Earlier failures and the corrections are in research.md.
After the providers and positions change, rerun both domain and ownership
checks before raising either row.

## Whitespace check

The staged handoff passed git diff --cached --check. Comparing the
entire lane with 2eb275736a reported `index.lsrk:3: new blank line at EOF.`
That separator in the record-only file is included verbatim in the
verified assembly and sweep hashes. I retained the tested bytes.
