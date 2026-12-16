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

The inline test row advanced from partial to replayed. Each case also
ran alone against the combined engine. The streaming row remains replayed.
No source row advanced to complete. Coverage uses physical Rust lines.

K now owns the styled piece banks and clipping, source admission,
replacement, searchable profiles, safe boundaries, restart state,
canonical stacks, window growth, convergence, shape tickets, lease
retirement, line remapping, publication and metrics. The cache retains
the exact alignment and style words. The caller retains
immutable provider data, layout callbacks and contiguous typed projections.

## Checks

The full group check passed. See evidence.json for commands and pins.
The full baseline regenerated the same counts before this change.

* Lean on native64 and wasm32 reported 380 approved and 256 residual
  sites apiece. The separately built source, profile and cache owners
  reported 101/70, 195/163 and 258/89 approved/residual sites.
* All 2,273 recorded inputs passed in 34 tests per optimized, forced-check
  sanitizer and Pilot run. The wasm32 replay passed 34. All 29 directed
  K faults failed their tests.
* Stock and staged builds each passed 81 exact-text tests, three
  exact-text-balance tests and three additional release tests. The
  ordinary run ignored seven. Four Unicode cases still require the
  unavailable pinned EXACT_UCD_DIR fixtures. All eleven assigned
  cases ran, including both hourly streaming cases.
* The checks matched 9,209 receipts and 18 additional transactions.
  Skipping each of 35 native calls and replacing each successful answer
  with an error failed the selected test in all 70 runs. Successful
  stock tests failed all 35 corresponding return requirements. One million
  generated cases included 933,095 refusals and two million windows.
  The invalid single bytes were rejected by Rust at the str boundary.
* The wider seeded sample rejected 346 of 384 changes on first pass,
  with 37 survivors and one timeout. All 38 targeted operator probes
  failed as expected, including the timed-out search. See
  mutation-survivors.tsv for equivalences and ambiguous positions.
* The previous five paired release samples gave median elapsed time of 186.9 ms
  stock and 457.6 ms integrated. Median peak RSS was 11.25 MiB and
  38.25 MiB respectively. Both retained a maximum preparation window
  of 29 existing scalars.

## Blockers and next work

Both source rows need paged text loans, u64 base positions and cross-page
boundaries. Generated owners reject loans over i32::MAX. Shared pieces
and receipt positions use u32. Layout's private authored percentages
still require a handle. The src/edit.rs row also needs prepared table
loans, complete line projections and selection jobs exposing balance
pairs and exclusion probes. The adapter still calls the Rust providers.
The runtime cannot lend the retained slices as fields or accept dynamic
callback parameters directly. See BLOCKERS.md for reproductions and
NOTES.md for the requested entry points.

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
