# Static web history

**Rung 2 for the implemented behavior. Integration is blocked.**
The 14 assigned files contain 3,709 Rust lines at the pin. No Rust
reference source or test was edited in place.

| Rung | Rows | Rust lines | Coverage |
|---|---:|---:|---|
| 2 | 4 | 680 | Complete local bodies in route_moves, route_window, web_keep and web_persist |
| 2 | 7 | 2,152 | Partial source files. Line count includes the open sections |
| 0 | 2 | 400 | back_hint and window_keys replayed through the adapter, with no integrated pass |
| 0 | 1 | 477 | routed_turn_differential publications exercised, browser comparison missing |
| 1, 3, 4 | 0 | 0 | No rows assigned |

## Checks on the current K

* Native and wasm32 release builds with Lean each approved 2,346
  sites and retained 1,167 checks. The lead's embed, sanitize and
  history join approved 2,409 and retained 1,203 on each target.
  The lead's wasm smoke test made 189 calls.
* 499 differential vectors covered 29 entries. All 505 tests passed
  on optimized native, ASan/UBSan and Pilot. Node matched all 499
  vectors byte for byte on wasm32. Six extra tests cover input misuse.
* 35 targeted edits were refused. The kmutate tool's
  deterministic sample refused 39 of 39 edits across 13 files after
  adding missing probes and rerunning affected groups. This sample
  is small. See mutation-results.tsv and evidence.json.
* The paired first-acceptance baseline has seven samples of 10,000
  operations. Median elapsed time was 48.75 ms for K and 2.94 ms for
  Rust. Median process peak RSS was 2,064,384 and 2,113,536 bytes
  respectively. K performs UTF-8 checks and crosses an ABI on each call.

## Integrated evidence

The full run at commit 3749a8c90 preceded the final role and scroll
classification changes. The static-web control and linked run had
the same 1,038 passes, 46 failures and 250 ignored tests. The sets
of failing test names matched. Stock reused a stale probe binary in
the library step once. Its 573-test count is recorded as discarded.
The control uses the separate clean 572-test library run with the
unchanged integration binaries. The scripts now isolate the stock
tree and guard against stale output.

The focused run on the final K had 491 passes, five failures and 117
ignored tests in static-web. All three back_hint, ten mechanism_matrix
and seven multi_window_1212 cases passed. The omitted target passed
20 of 21. Its window key assertions passed for 215 documents before
the recorded archive comparison failed. Four library cases need the
missing TypeScript tools.

The final adapter ran the direct dependent exact-web-routes-check.
Its first attempt had 84 passes and seven failures because the scratch
tree had no target directory for two JSON reports. After creating that
directory, all 42,650 calls reached K and the dependent had 86 passes,
five failures and 21 ignored tests. The same five tests failed in the
stock control. Two require current awaited publication records. The
others check a declared split byte delta, a keyboard seed and a route
source line limit. The earlier exact-session-web experiment failed to
link history_ffi. Its output is retained.

The ignored Rust routed_turn_batch passed twice. Publication of 13
fixtures made 59,834 traced K calls. The 648 synthetic journeys made
no K calls in the Rust answer phase. No Chrome comparison ran. That
test file stays below replay coverage.

## Blockers and artifacts

The stock failures include absent esbuild and Playwright, missing or
stale publication records, size and hash differences, unsupported
fixtures and seed expectations. The tests and limits remain unchanged.
A matching failure set does not establish equivalence on failed paths.
Seven sources still rely on upstream routing, projection, scope, view,
manifest or snapshot ownership. BLOCKERS.md lists the exact remaining
work for each source and NOTES.md describes the interface requests.

Use coverage.csv for the row ledger, evidence.json for differential
checks, join.json for the combined build, stock.json and integration.json
for full runs and focused.json for the latest adapter and retry. Failure
output is under oracle. All changes are local to the lane branch.
