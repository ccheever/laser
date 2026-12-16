# Tabs lane report

The tabs group has three partial paths at rung 2. Their inventory weight
is 1,466 source lines and 1,043 test lines. No path has highest rung 1,
3 or 4. No complete or fully replayed file is claimed.

The six fragments own plan scans, occurrence projections, mounted visit
order, panel opening, window source choices and gate, pass and patch
decisions. They use the bytecode reader and a local six-byte direct-load
reader pending admission. See README.md for the ownership table.

## Evidence

* Lean approved 277 of 515 native sites and 1,595 of 1,916 wasm32 sites.
  The ledger accepted all three paths. The 13-group join passed Lean.
* Capture passed 24 original tests and one seeded case. It produced
  4,654 observations and 1,077 distinct vectors. Replay passed 65 tests
  on each of three native test arms and 65 in Node. One million native
  direct-reader comparisons agreed.
* All 22 explicit mutations, 36 sampled kmutate edits and 19 binding
  bypasses were detected. The sampled sweep covers six edits per file.
* The stock and K-adapted runs each passed 457 core-plan tests, including
  24 tabs tests, and 177 engine-origin tests with two ignored. Both failed
  only app_and_declared_fixture_plans. Cargo exited 101 and the integration
  check exited 1. All 637 outcomes and both census files matched.
* Five ordered-opening timing and memory pairs are in baseline.json.
  Boundary costs differ and the host was loaded. See research.md.

## Remaining work

The live providers listed in BLOCKERS.md must lend typed rows, values,
Scope read sets, nested render callbacks, windows and instance patches
through session commit or discard. K currently rejects retained slice
fields and stored function pointers. The projection uses indices and
commands, while Rust retains typed storage, evaluation and installation.
Two tests only inspect Rust layout or allocation. The pinned census
fails with `census differs at line 1; inspect EXACT_CORE_PLAN_CENSUS_OUTPUT before updating the ledger`.
No exception was made. The reference and shared schema remain unchanged.
