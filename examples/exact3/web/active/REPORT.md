# Web active lane

The nine assigned paths total 2597 Rust lines. Three source or build
rows are complete at rung 2. Two have a differential subset at rung 2.
All four original test files were replayed against the linked build.
They stay at rung 0 because their full cases have no separate three-arm
replay. See [coverage.csv](coverage.csv) and [evidence.json](evidence.json).

| Rung | Rows | Rust lines |
|---|---:|---:|
| 0 | 4 | 1019 |
| 1 | 0 | 0 |
| 2 | 5 | 1578 |
| 3 | 0 | 0 |
| 4 | 0 | 0 |

## Verification

* The current adapter passed 19 of 19 assigned cases, including the
  opt-in reply publisher. Auth contributed 4, account admission 12,
  reply mount 2 and request retirement 1. Original files match the pin.
* Native O3, checked ASan/UBSan and Pilot each passed 61 publication
  tests and 112 reader tests. Wasm passed 42 publication vectors in
  83 calls and 91 reader vectors. One million generated reader results
  agreed with Rust, including 449927 refusals.
* Native64 and wasm32 passed Lean verification. Each target has 883
  approved and 295 residual publication checks, plus 1349 approved
  and 1897 residual reader checks. The seven-group static check passed
  on 143 files. Fifteen targeted mutations and 72 sampled faults were
  rejected. Sampling leaves untested changes.
* The earlier full run passed 1038, failed 46 and ignored 250 in
  exact-static-web. The real dependent exact-web-routes-check passed
  85, failed 6 and ignored 21. Both Cargo exits were 101. The suite
  summary counts each binary once, excluding a nested harness result.
  The complete failure sections are in [integration.json](integration.json).
  All 52 failures match the lead's stock controls by name and panic
  location. Four more tests failed only in the stock web run. There
  were no adapter-only failures by this comparison. [controls.json](controls.json)
  names each case. Earlier and current adapter scope differ as recorded
  in [research.md](research.md). The failing suite gate remains active.
* The first focused compile after the timer integration failed on a
  missing len method. [The diagnostic](oracle/timer-adapter-failure.json)
  is retained. Counting the selected iterator fixed that error.

## Blockers and adoption

* Active owns K traversal, capture, staging policy and script fragments.
  A full replacement still needs one plan generation for mapped lowered
  expressions, guards, Active maps, control bootstrap and the mutable
  census. The shared modules expose parts of this pipeline. Rust retains
  the typed graph, root enumeration and orchestration.
* Replies needs the typed Contract stream declarations and turn-scope
  census expression provider. Rust holds the declaration bridge, clone
  and callback execution. K owns callback scheduling, validation, sets,
  rendering and reader serialization. [NOTES.md](NOTES.md) names the
  provider calls requested from the lead.
* The two full-suite exits prevent rung 3. Failures include stock
  snapshot and byte-budget assertions and offline fixture failures.
  No fixture, expected answer or runner gate was relaxed.
* Keep shipping Rust. The repeated paginated account benchmark took
  122.47 ms for K and 5.75 ms for Rust per 1000 calls. Wasm linear
  memory after warmup was 17170432 bytes for K and 1441792 for Rust.
  Reader timing is inconclusive. Profile the integrated scans, copies,
  and Markdown workspace separately after provider integration. The
  lane brief precludes reviewers, so all three review seats remain open.

## Repository checks

The combined npm run check exceeded its 60-second budget. The first pass
completed budgets and timed out during the caps regression suite. The
remaining commands shared the exhausted deadline. The compiler notes
call for the four checks to run individually in this case. The failing
output, with the local Node path shortened, was

```
caps tests: spawnSync node ETIMEDOUT
issues: spawnSync node ETIMEDOUT
LLP references and metadata: spawnSync python3 ETIMEDOUT
Gate exceeded its 60-second budget.
4 check(s) failed in 60.03s.
```

All four components passed separately. The budget check inspected
7 categories, the caps tests passed 22 of 22 and the issue format
check passed. The reference checker found 0 errors and 0 unchecked
references among 2120 references in 49114 files and 310 LLP documents.
