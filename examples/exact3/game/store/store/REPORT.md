# Store group handoff

No row advanced to complete. Both production files remain partial at rung 3 for the operations below. The five Rust test files remain replayed at rung 3. The lead owns aggregation.

| Highest rung | Files | Input lines |
|---|---:|---:|
| 0 | 0 | 0 |
| 1 | 0 | 0 |
| 2 | 0 | 0 |
| 3 | 7 | 4,504 |
| 4 | 0 | 0 |

The shared inventory counts the trailing empty line in each file. The brief counts 4,497 newline characters. The two source rows account for 1,773 physical lines and the test rows for 2,731. Neither count measures lines translated.

## What runs in K

* In src/lib.rs, the shared K schema owns ordered list bases, declarations and fallback edges. It validates and publishes a binding in one call. Captures and reopened stores use the same session. Rust no longer scans the graph or clones its edges. The store lends one live GsAllocator record for K to edit. K handles checked and wrapping list offsets before the host checks the concrete type.
* In src/column.rs, each ready page now has a K session owning all row stamps, sixteen recent words and the GsRecent cutoffs. K handles individual writes, rotation, derived mask publication, dense writes and partial progress on overflow. Rust retains the session handle and the typed page. The marks reader receives one initialized word at a time. GsShared and GsSide remain generated records with K scalar transitions.
* The independent byte-column session owns initialized bytes and one retained snapshot. Its rung 2 evidence is separate from the typed adapter.

## Evidence

The compiler was 3214567e49a7c269f30b969994aa3e2fde1541a2. The Exact3 reference was fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f with rustc 1.100.1. See the group README for reproduction and research.md for timing, misses and fixes.

* Group differential tests covered 715 observations in nine families on optimized native, forced-check sanitizer, Pilot and Wasm. They rejected 47 seeded changes. The independent byte owner matched 1,279 operations, passed three tests on each arm and Wasm and rejected six changes. Its native proof had 45 approved and 71 residual sites.
* The shared build passed 127 tests per arm including bounded owners, 127 Wasm tests and 320 seeded mutations. The portable library had 484 approved and 169 residual sites on both targets. The larger native join had 544 approved and 204 residual sites. These totals include other groups.
* Both stock and adapted suites passed 370 store and 887 core tests, with five and nineteen ignored respectively. The release check passed. In the five assigned files all 73 native case pairs passed separately including the ignored workload, with 415 matching panic first lines. The release rerun passed 50 cases on each build and the one ignored measurement also ran separately. Strict Miri passed the control and detected the intentional alias violation on both builds. The adapted Miri graph exchanged only scalar values.
* All 73 native pairs together reached 31 entries. Each of the 20 portable, five schema and six history entries rejected a skipped call and a wrong answer. A stock-only rerun supplied the correct result without the required K trace for each entry. The larger joined build checked 145 portable and shared entry bypasses.
* Stock and adapted builds agreed on 49,152 generated fallback operations, including 18,643 refusals, and 8,192 generated page-history operations. The six arithmetic comparisons paired opposite settings of overflow checks and debug assertions. The initial mismatch on wrapped indices 0 and 1 was fixed and all six passed.
* The history owner had 58 approved and 35 residual sites. The latest schema and history sweeps each refused 40 of 40 changes with no timeout. The unchanged state result remains 38 of 40 at its original pin. The two surviving changes delete redundant tests on freshly opened loans, as documented in mutation-survivors.tsv. The prior six-file sample is historical. Of the 320 shared seeded checks, 273 came from the identical hash-verified portable sweep on the fresh baseline.
* The isolated prepared-row benchmark took 45.24% longer at the median with the same peak resident size of 2,015,232 bytes. Integrated release sparse-query medians rose by 110.81% and 113.51% at 1,024 and 8,192 entities. Median peak resident size rose from 3,424,256 to 4,161,536 bytes. These measurements include machine noise.

## Blockers and failures

1. A stored Slice field is rejected with LSR1001. A movable byte arena cannot safely retain arbitrary aligned, pointer-bearing Rust values or the addresses of live typed references. Rust still supplies the typed storage, reference lifetimes, holds at the language boundary and final cleanup.
2. Generic function syntax is rejected, and an exported function argument for a component hook is rejected with LSR0105. Downstream bundles, runtime type witnesses, reentrant clone and drop, panic construction and unwind completion still need the host. See BLOCKERS.md for minimal inputs and diagnostics.

The lead requests are in NOTES.md under For the lead. The new published records leave the watch and diagnostic spans without a typed codec, storage or source-location lifetime. Those operations, full capture release and heterogeneous bundle moves remain partial.

The original Lean loop, first owner JSON parser, direct native Miri call, warm Miri stock run, first wrong-answer control and first unclassified mutation run failed during development. See research.md and BLOCKERS.md for the diagnostics and fixes. Both cold and warm Miri checks passed after separating targets. The owner loader rejected a direct function import. The scratch schema builder links the lead's listed implementation and imports its field definitions. A preview lockfile path collision and fast-stage import error were fixed. The two unused-parentheses warnings were removed. The first schema sweep missed three allocation refusals. Forced failures now exercise rollback and retry. The owner loader rejected a writable arena slice. Bounded scratch arrays keep that work in K. The repository check passed, including 22 file-budget tests and all reference checks.
