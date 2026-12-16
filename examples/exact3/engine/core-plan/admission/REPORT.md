# Plan admission at Exact3 fa6a2bcc and Laser 3214567e

The group has one complete source file, three partial source files and four replayed test files. Rung 3 remains blocked. The coverage table assigns each physical Rust path once. A partial row counts the file’s size for inventory purposes only.

| Highest rung | Files | Rust lines | Scope |
|---|---:|---:|---|
| 0 | 0 | 0 | No untouched rows |
| 1 | 7 | 3,006 | Three partial source files covering 2,019 lines and four test files covering 987 lines |
| 2 | 1 | 63 | state/selection.rs |
| 3 | 0 | 0 | No integrated claim |
| Total | 8 | 3,069 | All assigned paths |

## Checks

- Native verification and release build each approved 171 Lean sites and retained 96 runtime checks. The wasm32 suite approved 1,046 and retained 190. The separate leaf classifier emitted no check sites.
- All 104 tests passed under optimized execution, checked execution with sanitizers, Pilot and wasm32. All 219 sampled mutations of the eleven authored K fragments were refused. The default-return probe detected 42 of 42 skipped exports.
- The direct decoder, usage-key readers, route parser and lookup each matched one million generated inputs. Additional checks covered 1,280 driver traces, 6,400 lookup traces, 24,576 send decisions and 12,288 complete list repair results.
- The Rust observer saw 327 compiled plans and compared 86,280 operand calls. All 103 census plans passed the independent directory and VM audits. The observer kept the ledger failure and exited 101 with ten tests passing and one failing. Two additional direct layout replays passed with 1,582 calls to the K leaf provider. The native title test passed separately in both workspaces.
- The lead ledger validated 115 paths. The 13-group joined graph checked with zero diagnostics. The repository check passed all four gates, including 22 cap tests, after two timeout attempts. Both timing runs recorded seven alternating pairs of a million calls. See research.md for raw sample locations and memory results.

## Integration and remaining work

The package command used Cargo with --locked, --offline and --no-fail-fast for exact-core-plan and exact-engine-origin. Both runs returned 101. The names and outcomes matched across 28 suites. Core-plan had 457 passing tests and one failure. Engine-origin had 177 passing and two ignored. The only failure was app_and_declared_fixture_plans. Both candidates had SHA-256 `7158f7fd9ec1f0291dd2eee8151f9d7bc5ff4577443726eaf55cad303ecdc904`. The unchanged reference has 81 apps and 101 plans. Both runs generated 83 apps and 103 plans with the same 16 fixtures. No ledger was replaced.

The final evidence combines separate invocations of the check runner's verification, differential, mutation and integration stages. The full package tests ran on untouched test files. The separate fixture observer uses scratch copies. check.sh rebuilds these stages in sequence and records the integration verdict separately from differential parity.

The styles provider has no implementation in this checkout. It must provide computed bindings, theme resolution and the translation writer. Rust retains validation, plan traversal, temporary binding and node facts, site callbacks, solver checks and delivery. The core provider still needs a persistent admission and count loan across boots. Rust supplies storage growth, map conversion, debug formatting and final release. The const link callers cannot use a generated runtime function in constant evaluation. See BLOCKERS.md for the exact failures and NOTES.md for the interface to session.
