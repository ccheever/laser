# Core engine lead report

This is a partial experimental port. The lead owns paint and engine.
The fixed manifest covers all 116 paths once. All eighteen open groups
can start. The four test-only groups can use oracle/exercise.py to run
one suite at a time through the partial engine.
Merge 95645d51d brought state, windows, fields, native and snapshot.
Merge d45a2a5d3 updated all five groups.
The requests in NOTES.md need no changes to the shared declarations. Neither lead group is marked done.

## Coverage by highest rung at 57ddbe47c

| Rung | Files | Rust lines | Scope |
| --- | ---: | ---: | --- |
| 0 | 90 | 48,571 | No claim |
| 1 | 2 | 761 | Two complete |
| 2 | 24 | 12,068 | Nine complete, eleven partial and four replayed |
| 3 | 0 | 0 | Stock fixture refuses compilation |
| 4 | 0 | 0 | Coordinator review |
| Total | 116 | 61,400 | Lead counting convention |

These totals report the individual ledgers. Every landed writer owns
one coverage row per path, including the lead's engine subdirectory.
The root coverage.csv contains the four paint paths. The inventory
tracks 90 untouched files, including unstaffed groups. Partial counts
include lines still implemented in Rust.

## Current checks

At 57ddbe47c the five updated groups supplied 121 joined inputs with
the lead and common prerequisites. Both targets built with 6,314
approvals and 7,209 residuals each. The two native consumers read
68 declarations and the carrier wrap probe passed. The joined adapter
passed eight development multi-window cases and 94 development library
tests with four ignored. These counts precede the following changes.

Snapshot 005 K powf matched the pinned libm 0.2.16 reference on the
entire channel domain. The platform differed on 23 channels by one ULP
but the threshold decision matched for every RGB triple. The generated
table matched all 33,554,432 stock inset calls. The eight table tests
and eighteen inset tests passed on three arms and Wasm with twelve
targeted faults refused. The raw viewport slice added 48 observations
for 286 engine trace rows. All 17 tests passed on the three native arms
and the isolated builds reported 264 approvals and 183 residuals each.
The first mutation run had a nonunique anchor. See research.md for the
correction. npm run check passed with 22 budget tests.

The full group run started before the colour and viewport changes.
Do not attribute its results to subsequent edits. A separate joined
run for the updated source and the extended mutations are pending.
The stock contract target still fails E0063. Next is product admission.

## Updated join at d45a2a5d3

The 75-input joined source passed laser check. Both native64 and wasm32
built with 6,026 Lean approvals and 6,996 residuals. Eight multi-window
cases passed with the expanded adapters and the prefixed route archive.
The carrier wrap probe passed all three execution modes. The earlier full run stopped in the state group. The previous results below apply only
to the groups as merged at 95645d51d.

## Joined work at 95645d51d

The 52-input K graph passed laser check and built a native archive with
2,280 sites approved and 1,577 residual. The expanded Rust adapter installs
code from each group against that single archive. The development library
passed 94 with four ignored. The revision controller brings the join to
53 inputs. Both targets built with the same Lean totals. The multi-window
suite passed eight cases through the new combined adapter. The expanded
adapter matched 238 engine observations and passed 41 worker tests.
The contract target failed on the same missing field as the stock build.
The unmodified library passed 89 tests with four ignored.
Regenerating the external fixture only in scratch passed 326 tests
with six ignored. This is diagnostic only and includes the library.

All five incoming groups passed their independent checks on this pin.
They ran 171 tests per arm and on Wasm, with 25 targeted faults refused.
The updated 13-file lead mutation audit rejected 413 of 422 samples.
The remaining nine are explained in mutation-survivors.tsv. npm run
check passed all four gates with 22 budget tests.

## Verification before 95645d51d

The joined library includes 21 source files in dependency order. Lean
approved 636 sites with 452 residual checks per target on native64 and
wasm32. Both independent native consumers read all 323 fields of all
68 shared record declarations. Record-valued imports and explicit target
builds still require joined source. The native packing test also passed.

| Suite | Oracle inputs | Tests per arm | Changes refused |
| --- | --- | ---: | ---: |
| Inset | 264 colours and modes | 18 | 9 |
| Border | 78 paint calls | 19 | 14 |
| Sides | 25 small catalogues, 8 configurations and 4 host failures | 30 | 11 |
| Stacking | 234 observations | 66 | 37 |
| Palette | 199 vector, tint and diagnostic cases | 27 | 14 |
| Engine | 235 trace rows including 119 lifecycle and 99 queue observations | 15 | 39 |
| Total | | 175 | 124 |

The suites include private and vendored checks. All ran on optimized
native, forced ASan/UBSan, Pilot and Wasm. The native inset comparison
covered 33,554,432 calls. The compiled palette probe matched all 199
inputs. The joined Rust adapter reproduced the entire engine trace.
The separate sampled audit rejected 373 of 382 mutations. The other
nine have explanations in mutation-survivors.tsv. See research.md for
earlier unsuccessful checks, boundary conditions and timing limitations.

Median times for nine paired runs of the colour workload were 37.85 ms
Rust and 23.66 ms K, with 2,304 KiB peak combined RSS. The event ring
benchmark was slower through the K ABI, 2.55 ms against 1.34 ms Rust.
Peak combined RSS was 1,536 KiB. Neither measures integrated throughput.

## Integration before 95645d51d

The joined native adapter passed all 41 exact-engine-worker tests,
89 engine library tests with four ignored and a separate development
library run of 94 with four ignored. These runs overlap. The untouched
and adapted contract builds both failed with Cargo exit 101.

```text
error[E0063]: missing field `clipboard` in initializer of `Links`
 --> engine/core-engine/tests/../../core-link/tests/fixtures/body.expr:1:1
  |
1 | exact_core_plan::Links {
  | ^^^^^^^^^^^^^^^^^^^^^^ missing `clipboard`
```

Regenerating only the external fixture in scratch let 326 engine tests
pass, with six ignored. This includes the library tests and the Lean
programs_match_ledger check. The stock failure still blocks rung 3. Shipping Rust and the
compiler have not changed. No external review was requested.
