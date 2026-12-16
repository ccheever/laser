# Region cases at Exact3 fa6a2bcc and Laser 3214567e

All seven assigned test paths replayed. This group owns tests only.
The ledger assigns 3,703 test lines to rung 1 and zero files or lines
to rungs 0, 2, 3 and 4. The portable differentials cover selected
operations. The native joined tests still rely on Rust for other
operations. No production line credit requested.

## Results

| Check | Result |
|---|---|
| Original assigned tests | 73/73 passed stock and linked, with all seven paths byte-identical |
| Native returns | 72 cases recorded a K return. One checks the K-generated ROLES constant |
| Observed cases | 73/73 matched, including 287 row runs and 669,245 evaluator calls |
| Portable vectors | 18 turns, 256 bit patterns and 282 distinct bodies with 2,275 instructions |
| Laser and wasm32 | 15/15 on native O3, native ASan and UBSan, Pilot and Node wasm32 |
| Lean on the three portable suites | 358 approved and 451 residual on each target |
| Faults refused | 8/8 provider edits, 5/5 native bypasses and 12/12 sampled checker mutations |
| Stock plan and dependent | Plan 457 passed and 1 failed. Cost 35 passed and 17 ignored |
| Linked plan and dependent | Plan 453 passed and 5 failed. Cost 34 passed, 1 failed and 17 ignored |
| Repository | npm run check passed after three timeouts. All individual components also passed |

The full check exits 1. Stock and linked Rust both fail the pinned
census with 83 apps instead of 81. Their generated ledgers are
byte-identical. Linked plan also fails the one-cell and membership
allocation bounds, unchanged child string budget and tab allocation
count. Linked cost holds 155184 bytes for one row against 155000.
The separate K build without RUST_TREE and the nine-pair benchmark
both exit 0. Each benchmark arm used 1048576 bytes of input and output
arrays. Timings reversed between runs under load.

## Handoff

See examples/exact3/engine/core-plan/region_cases in the Laser
checkout. The evidence, research, notes for the lead, initial trial,
benchmarks, coverage and complete checker are there. BLOCKERS.md
records the failures and the limits on portable coverage. Further
integration needs the upstream census decision, provider allocation
work and the production groups' portable state and callback paths.
No test, expected ledger or allocation bound was relaxed.
