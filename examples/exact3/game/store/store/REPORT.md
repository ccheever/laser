# Store group handoff

Rung 3 holds for the named operations in both partial source files and for all five replayed test files. No whole-source replacement is claimed. Work is blocked on typed loans and component dispatch. The lead owns aggregation.

| Highest rung | Files | Input lines |
|---|---:|---:|
| 0 | 0 | 0 |
| 1 | 0 | 0 |
| 2 | 0 | 0 |
| 3 | 7 | 4,504 |
| 4 | 0 | 0 |

The shared inventory counts the trailing empty line in each file. The brief counts 4,497 newline characters. The two source rows account for 1,773 physical lines and the test rows for 2,731. Neither count measures lines translated.

## What runs in K

The runtime path uses twenty K functions for allocator, generation, fallback validation, routing, write eligibility, length, poison and column operations. K rotates recent windows, marks individual and dense writes, preserves partial progress at overflow and chooses whether to prepare, detach or release. The separate byte-column session owns its table and storage for initialized bytes and one retained snapshot. It has differential evidence at rung 2 and is outside the integrated typed adapter.

## Evidence

The compiler was 3214567e49a7c269f30b969994aa3e2fde1541a2. The Exact3 reference was fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f with rustc 1.100.1. See the group README for reproduction and research.md for timing, misses and fixes.

* Group differential tests covered 715 observations in nine families on optimized native, forced-check sanitizer, Pilot and Wasm. They rejected 41 seeded changes. The independent byte owner matched 1,279 operations, passed three tests on each arm and Wasm and rejected six changes. Its native proof had 45 approved and 71 residual sites.
* The shared build passed 125 tests per arm including bounded owners, 125 Wasm tests and 308 seeded mutations. The portable library had 487 approved and 169 residual sites on both targets. The larger native join had 547 approved and 204 residual sites. These totals include other groups.
* Both stock and adapted suites passed 370 store and 887 core tests, with five and nineteen ignored respectively. The release check passed. In the five assigned files all 73 native case pairs passed separately including the ignored workload, with 415 matching panic first lines. The release rerun passed 50 cases on each build and the one ignored measurement also ran separately. Strict Miri passed the control and detected the intentional alias violation on both builds. The adapted Miri graph exchanged only scalar values.
* All 20 group bypasses failed as required within the 140 joined controls for individual entries. Nine additional clean controls passed and rejected all 20 successful but wrong K results. The independent sweep sampled 236 faults across six sources. Replay refused 230, direct contract tests refused three more, and mutation-survivors.tsv explains the three equivalent changes. There were no timeouts.
* The prepared-row benchmark took 777.4% longer at the median. Both processes peaked at 2,015,232 resident bytes. The integrated release sparse query medians rose by 90.54% and 254.29%. Substantial scheduling noise limits interpretation.

## Blockers and failures

1. A stored Slice field is rejected with LSR1001. A movable byte arena cannot safely retain arbitrary aligned, pointer-bearing Rust values or the addresses of live typed references. Rust still supplies the typed storage, reference lifetimes, holds at the language boundary and final cleanup.
2. Generic function syntax is rejected, and an exported function argument for a component hook is rejected with LSR0105. Downstream bundles, runtime type witnesses, reentrant clone and drop, panic construction and unwind completion still need the host. See BLOCKERS.md for minimal inputs and diagnostics.

The original Lean loop, first owner JSON parser, direct native Miri call, warm Miri stock run, first wrong-answer control and first unclassified mutation run failed during development. See research.md and BLOCKERS.md for the diagnostics and fixes. Both cold and warm Miri checks passed after separating targets. The combined run and the extra controls were run in stages, with production and vector hashes verified against the combined output before publishing the ledger.
