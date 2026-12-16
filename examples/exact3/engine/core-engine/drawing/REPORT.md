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
  ce_drawer_add sorts the spans before the ledger freezes the table.
  ce_drawer_find uses a temporary K copy of the pool on each lookup.
* **draw_records.rs, 518 lines, partial.** K owns the registry slots,
  CeSurfaceInputs rows, argument bytes, ordered names, list bytes
  and gradient IDs, plus retirements and frame requests. Rust binds the
  layout reader and retains the two borrowed lookup results.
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

The [updated evidence](evidence.json) uses compiler 3214567e,
Exact3 fa6a2bcc and Rust 1.100.1. The group reran integration after
adopting the shared drawing records. No file changed status.

* Optimized native, ASan/UBSan, Pilot and Wasm each passed 115 cases.
  These comprise 79 drawing, 7 motion, 10 Plan and 19 owner and hook
  cases. Wasm instantiates owners within the test call. The native
  bindings exercise the persistent sessions across calls. The totals
  include the final separate owner reruns with tighter budgets for
  surface descriptors and name spans.
* The private bridge matched 76 trace rows, 576 generated record cases,
  1,000,000 resource operations and 1,000,000 fresh Plan variants. The
  public comparison matched 99 output lines. The two comparisons
  rejected 43 and 27 individual K bypasses respectively. The engine
  cancellation test also failed as expected with the K calls disabled.
* The check rejected 30 targeted mutations. Separate seed-1 samples
  rejected 489 of 500 changes. [Eleven equivalent changes](mutation-survivors.tsv)
  remain. Six alter unused service-constructor arguments. Only the
  five changed K implementations were resampled. Older samples keep
  their recorded pins.
* Lean verified the native64 and wasm32 builds. Each drawing join
  had 304 approved and 219 residual sites. Each dependency join had
  541 approved and 543 residual sites. The standalone owners have
  separate counts in the evidence. The 86-file engine, drawing and paint
  join checked with zero diagnostics. The repository check passed all
  22 budget tests.
* The seven [timing pairs](baseline.txt) cover 20,000 pre-interned
  selection calls per batch. Median times were 1.392 ms in Rust and
  24.246 ms through K. Combined peak memory was 23,040 KiB.
  The timing excludes the temporary pool copy and evaluator conversion.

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
   modules.send. The stock contract and full adapted engine builds
   both fail with E0063 because the core-link fixture body.expr lacks
   the clipboard field on Links.
4. The Apple Canvas run passed 16/40 including both Canvas session
   tests. The [stock control](oracle/reference_apple.json) reproduces
   the 23 constructor errors and one snapshot mismatch. Both logs
   include the same 24 failures, including two should-panic cases.
   The full check exits 1 and preserves the failing cases and diagnostics.
5. The full parent manifest at 03cc742837 fails to assemble. Both
   types.lsrk and snapshot/mount.lsrk declare CeProjection. The lead
   can resolve that name collision outside the drawing group.
