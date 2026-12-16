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

* **draw_resources.rs, 110 lines, raised to complete.** CeDrawLedger
  now retains the string pool, sorted name rows, drawer intersections,
  tickets, issue clock, pending counts and ready flags. It performs
  settlement, ordered draining, read accounting and blocking selection.
  The K core-plan reader resolves dependencies. Rust lends Plan
  columns, binds the generated session and converts test and API values.
* **draw_records.rs, 518 lines, partial.** K owns the registry slots,
  retirements, argument bytes, ordered names, list bytes, frame requests
  and gradient IDs. K formats malformed-list errors. Rust binds the
  layout reader and retains the two borrowed lookup results.
* **drawing.rs, 1,148 lines, partial.** K owns the remembered scene
  header, roots and inner acknowledgement fields. It rewrites queued
  events and uses the lead's lifecycle hooks for posted resize actions.
  Rust resolves the API stamp, committed evaluation, scene production
  and trait calls.
* **motion_press_keyframes.rs, 431 lines, replayed.** All seven original
  cases reach K binding predicates. Rust parses the surrounding CSS and
  projects the scene.

## Checks

The full pre-change runs on 335a4d45 and 3214567e each passed 95 cases
per arm. The [updated evidence](evidence.json) uses compiler 3214567e,
Exact3 fa6a2bcc and Rust 1.100.1. The group reran integration after
moving the remaining registry vectors into K.

* Optimized native, ASan/UBSan, Pilot and Wasm each passed 109 cases.
  These comprise 79 drawing, 7 motion, 10 Plan and 13 owner and hook
  cases. Wasm instantiates owners within the test call. The native
  bindings exercise the persistent sessions across calls.
* The private bridge matched 76 trace rows, 576 generated record cases,
  1,000,000 resource operations and 1,000,000 fresh Plan variants. The
  public comparison matched 99 output lines. The two comparisons
  rejected 41 and 21 individual K bypasses respectively. The engine
  cancellation test also failed as expected with the K calls disabled.
* The check rejected 30 targeted mutations. Separate seed-1 samples
  rejected 439 of 444 changes. [Five equivalent changes](mutation-survivors.tsv)
  remain. Unchanged samples retain their 335a4d45 pin. The new samples
  used 3214567e.
* Lean verified the native64 and wasm32 builds. Each drawing join
  had 304 approved and 219 residual sites. Each dependency join had
  541 approved and 543 residual sites. The standalone owners have
  separate counts in the evidence. The 187-input parent join checked
  with zero diagnostics. The repository check passed all 22 budget tests.
* The seven [timing pairs](baseline.txt) cover 20,000 pre-interned
  selection calls per batch. Median times were 1.258 ms in Rust and
  5.040 ms through K. Combined peak memory was 23,040 KiB.

## Blockers

1. The private DrawStamp contains an Arc compared by allocation
   identity. K cannot preserve the alias through a foreign identity
   loan. Sixteen lines mention the stamp or incarnation in drawing.rs.
   The four direct identity checks depend on the API. The lead also
   supplies the inner evaluator and scene owner. See NOTES.md.
2. The two lookup methods in draw_records.rs return &str and
   &DrawFailure. Their 12 lines need a stable read-only borrow across
   the owner boundary. Lane-root BLOCKERS.md and repro/drawing.lsrk
   and repro/records.lsrk document both compiler requests.
3. Stock and adapted motion passed 7/7. The worker passed 41/41.
   Stock and adapted engine libraries each passed 85/87. Two format-7
   development tests reject command.copyText, command.writeText or
   modules.send. The stock contract and full adapted engine builds
   both fail with E0063 because the core-link fixture body.expr lacks
   the clipboard field on Links.
4. The Apple Canvas run passed 16/40 including both Canvas session
   tests. The [stock control](oracle/reference_apple.json) reproduces
   the 23 constructor errors and one snapshot mismatch. The full
   check exits 1 and preserves the failing cases and diagnostics.
