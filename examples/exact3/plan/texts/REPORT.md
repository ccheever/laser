# plan-texts handoff

| Highest rung | Files | Rust lines | Status |
|---|---:|---:|---|
| 3 | 2 | 999 | strings.rs and i18n.rs complete in K |
| 2 | 1 | 295 | surface_arguments.rs partial at the Rust const boundary |
| 0, 1, 4 | 0 | 0 | No other rows claimed |

The lane owns three files. The lead owns whole-crate integration.
See examples/exact3/plan/texts in the Laser checkout. The package
includes coverage.csv, evidence.json, README.md, research.md, the
captured vectors, bench.csv, cost.csv and BLOCKERS.md.

- ./check.sh passed. Lean approved 742 of 1,141 sites in the joined
  native build. 399 checks remain. The independent Wasm scanner had
  13 approved and 12 residual sites.
- 840 Rust vectors matched in 50 K tests on optimized native, forced
  sanitizer and Pilot builds. All 840 also passed through native FFI.
  Eight Wasm vectors passed and 38 of 38 seeded mutations failed tests.
- The unmodified exact-plan suite passed 164 with three ignored. All
  25 exact-core-eval tests passed. The scratch overlay replaces runtime
  bodies in the two complete rows and the surface scanner and comparison.
- npm run check passed, including 22 cap regressions. ./check.sh bench
  ran 15 pairs per probe. K lookup was 22.2% faster at the paired median.
  Pseudo-localization was 49.7% slower and runtime dice record construction
  took about 15.3 times as long including input packing. Keep Rust.

## Blockers and next work

Rust E0015 prevents generic const functions from calling the generated
library. The adapter retains the surface marker, record_len, record,
copy and borrowed surface accessor. The runtime K equivalents are
differentially tested. The category name adapter is runtime-only.
Wasm lacks LaserArena. Dynamic eq_at compared a zero-byte needle on
all three builds. A bounded comparison works around it. The record
imports cannot carry the private joined types or arena signatures.
BLOCKERS.md also records loop probes, the macOS archiver and link
workarounds, and field mapping for the lead. No compiler files changed.

The next step for integration is to supply the locale projections from
the schema tables. Reassess full workload cost separately. No rung 4
or panel claim. The lane brief prohibited independent reviewers.
