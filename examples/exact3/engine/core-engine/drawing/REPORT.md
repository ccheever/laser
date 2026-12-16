# Drawing lane report

The group reached differential parity on the exercised behavior. The
integrated gate remains red. No production file claims full replacement.
The [ledger](coverage.csv) follows the line counts in the lane brief.

| Highest rung | Rust files | Rust lines |
| --- | ---: | ---: |
| 0 | 0 | 0 |
| 1 | 0 | 0 |
| 2 | 4 | 2,207 |
| 3 | 0 | 0 |
| 4 | 0 | 0 |

Three production files are partial (1,776 lines). All seven cases in
motion_press_keyframes.rs are replayed (431 lines). The lead's separate
inventory counts 2,211 lines. It accepts all four rows with the expected
one-line difference on each path.

## Results

* Lean verified native64 and wasm32. The drawing join had 295 approved
  and 219 residual sites per target. The dependency archive had 540
  approved and 544 residual. The parent's 135-input check passed.
* Each native arm and Wasm passed 78 drawing, 7 motion and 10 Plan
  cases, 95 total. The harness compared 127 main observations, four
  resource probes, seven motion plans and nine value pairs. A native
  replay matched all 76 overlapping record and resource rows through
  the adapter.
* The check rejected 29 targeted changes. The separate seed-1 sweep
  rejected 222 of 226 mutations. Four equivalent changes are listed
  in mutation-survivors.tsv. The sweep sampled the production files.
* Stock and adapted motion both passed 7/7. Each adapted case reached
  K. The adapted worker passed 41/41. The engine's drawing cancellation
  test and both Apple Canvas session input tests passed. Bypassing the
  K entries caused the cancellation test to fail as expected.
* Repository checks passed, including 22 budget tests. The seven paired
  selection timings in baseline.txt show slower K calls. Median elapsed
  time per 20,000 calls was 1.101 ms in Rust and 4.742 ms through K.
  The combined process peak was 23,040 KiB.

## Blockers

1. Stock and adapted engine libraries each passed 85/87. Two development
   tests reject command.copyText, command.writeText or modules.send
   as missing format-7 constructs. The stock contract target and the
   full adapted engine build both fail with E0063. The Links initializer
   in engine/core-link/tests/fixtures/body.expr lacks clipboard.
2. The Apple Canvas cfg run passed 16/40. The ordinary constructor
   refused 23 tests and a snapshot assertion expected Canvas rejection.
   An independent [stock control](oracle/reference_apple.json) matches
   all failing names and diagnostics. See [evidence](evidence.json) for
   the integrated runs and commands. The full check exits 1.
3. draw_resources.rs still depends on session-owned vectors and Plan
   column traversal. K decides all table sizes, ticket grants, read
   intersections, stamps, blocking, wakes and test counters. The native
   owner build cannot supply the shared portable session on wasm32.
4. draw_records.rs still needs typed DrawList, failure, gradient and
   string storage and callback-driven transfers. The portable K record
   cannot retain a borrowed slice. K owns slot and lifecycle policy,
   list indexing and Plan argument comparison and wire encoding.
5. drawing.rs still needs the core reader, event payloads, projection,
   scene header and roots, opaque Arc identity and trait dispatch. The
   joined engine does not yet expose all of those lifetimes as K owner
   grants. K owns outer publication, authority, layout and settlement
   decisions. The motion tests exercise K binding selection while the
   surrounding Rust still parses detailed CSS and projects scenes.

The lane-root BLOCKERS.md has compiler reproducers and diagnostics.
[NOTES.md](NOTES.md) describes the engine integration needed next.
Leave stock fixtures and external groups unchanged. Once the upstream
gate and persistent session loans are available, replace the remaining
payload transfers and rerun the full group check.
