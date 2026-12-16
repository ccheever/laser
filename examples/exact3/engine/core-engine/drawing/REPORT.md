# Drawing lane report

The [coverage table](coverage.csv) records one complete production
file, two partial files and one replayed test file. The four paths
total 2,207 lines under the brief. The lead inventory accepts all four
and counts one additional line on each path.

| Highest rung | Rust files | Rust lines |
| --- | ---: | ---: |
| 0 | 0 | 0 |
| 1 | 0 | 0 |
| 2 | 4 | 2,207 |
| 3 | 0 | 0 |
| 4 | 0 | 0 |

## Ownership

* **draw_resources.rs, 110 lines, remains complete.** CeDrawLedger
  retains the UTF-8 pool, shared sorted spans, drawer intersections,
  tickets, issue clock, pending counts and ready flags. It performs
  settlement, ordered draining, read accounting and blocking selection.
  The K core-plan reader resolves dependencies. Rust lends Plan
  columns, binds the generated session and converts test and API values.
  K registers page spans with ce_drawer_add and searches the retained
  bytes directly. A chained hash table indexes outstanding tickets.
* **draw_records.rs, 518 lines, partial.** K owns registry slots,
  CeSurfaceInputs rows, argument bytes, ordered names, list bytes,
  failure tags and messages, gradient IDs, retirements and frame
  requests. Rust binds the layout reader and caches two borrowed
  lookup results on first access.
* **drawing.rs, 1,148 lines, partial.** K owns the remembered scene
  header, roots, inner acknowledgement fields and publication pairs.
  It retains selected Plan IDs, chooses DataPath calls, rewrites queued
  events and uses the lead's lifecycle hooks for posted resize actions.
  Rust resolves the API stamp, committed evaluation, scene production
  and trait calls.
* **motion_press_keyframes.rs, 431 lines, replayed.** All seven original
  cases reach K binding predicates. Rust parses the surrounding CSS and
  projects the scene.

## Checks

The [evidence](evidence.json) uses compiler 3214567e, Exact3
fa6a2bcc and Rust 1.100.1. The [audit response](AUDIT-RESPONSE.md)
maps the findings to the new checks. The final clean Linux checkout
used the environment for all tools and trees, with the lane variables
unset. The eight native K archives also built separately with both
Rust tree variables pointing to a nonexistent directory.

The full check exited 0 with matching stock failures. Integration
remains below rung 3. The repository check passed all 22 budget
tests, issue formatting and the LLP reference check.

* Optimized native, ASan/UBSan, Pilot and Wasm each passed 117 cases.
  These comprise 73 drawing, 7 motion, 10 Plan and 27 owner and hook
  cases. Wasm instantiates owners within the test call. Native
  bindings exercise the persistent sessions across calls.
* The private bridge matched 76 trace rows, 576 generated record cases,
  one million ticket operations, one million fresh Plans, one million
  steps with eight-byte pages and one million Canvas lists. The public
  probe matched 99 output lines. The two comparisons rejected 45 and 27
  individual K bypasses. The bridge rejected 11 changed
  answers or state effects across the nine resource entries. The
  separate Rust substitutes exposed the original false pass in each
  case. Disabling drawing calls failed the engine cancellation test
  as expected.
* The 35 rejected named faults comprise 18 in the drawing join, 13 in the live
  ledger, two in motion and two in the Plan value provider. Seed-1
  samples refused 411 of 420 changes. [Nine equivalent changes](mutation-survivors.tsv)
  remain. Six alter unused service-constructor arguments. Only the
  ledger and payload were resampled in this audit. Older samples keep
  their recorded pins.
* Lean verified both native64 and wasm32. The drawing join had
  243 approved and 152 residual sites on each. Removal of the unused
  resource code accounts for the fall from 304 approved and 219 residual.
  Each dependency join had 541 approved and 543 residual sites. Owners
  have separate counts in the evidence. The 251-file parent manifest
  at aa4e82d684 checked with zero diagnostics.
* The seven [timing pairs](baseline.txt) cover batches of 20,000
  pre-interned selection calls. Median times were 1.209 ms in Rust and
  4.799 ms through K. Combined peak memory was 23,808 KiB.
  With 80,000 outstanding tickets the issue, settlement and status
  batch took 34.131 ms in Rust and 16.227 ms in K. With 1,000,000
  extra pool bytes K construction took 6.353 ms. The 4,001 subsequent
  calls took 0.299 ms in K and 0.365 ms in Rust. The machines and
  loads differ from the reviewer's, so these are local samples.

## Blockers

1. The private DrawStamp contains an Arc compared by allocation
   identity. K cannot preserve the alias through a foreign identity
   loan. Sixteen lines mention the stamp or incarnation in drawing.rs.
   The four direct identity checks depend on the API. The lead also
   supplies the inner evaluator and scene owner. The pinned evaluator
   accepts only a BTreeSet of drawer names. The host converts the K
   selection for the duration of a call. See [lead requests](NOTES.md).
2. The two lookup methods in draw_records.rs return &str and
   &DrawFailure. Their 12 lines need a stable read-only borrow across
   the owner boundary. Lane-root BLOCKERS.md and repro/drawing.lsrk
   and repro/records.lsrk document both compiler requests.
3. Stock and adapted motion passed 7/7. The worker passed 41/41.
   Stock and adapted engine libraries each passed 85/87. Two format-7
   development tests reject command.copyText, command.writeText or
   modules.send. The stock contract and both full engine builds
   both fail with E0063 because the core-link fixture body.expr lacks
   the clipboard field on Links.
4. The Apple Canvas run passed 16/40 including both Canvas session
   tests. The [stock control](oracle/reference_apple.json) reproduces
   the 23 constructor errors and one snapshot mismatch. Both logs
   include the same 24 failures, including two should-panic cases.
   The gate requires parity with the stock failures, a green worker
   and detection of disabled drawing calls. The integration passed
   flag stays false until the required suites pass.

The next step for the engine lead is to expose the evaluated surface
and scene loans described in [NOTES](NOTES.md). The API and compiler
also need to expose stable borrow and identity operations. None of the
remaining rows can advance a rung on this integration result.
