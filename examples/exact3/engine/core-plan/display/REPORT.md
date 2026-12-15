# Display group report

Implemented and exercised the three assigned sources at Exact3 fa6a2bcc.
All 1,450 original lines have K counterparts. No Rust test paths belong
to this group.

| Highest verified rung | Source paths | Rust lines |
|---|---:|---:|
| 0 | 0 | 0 |
| 1 | 0 | 0 |
| 2 | 3 | 1,450 |
| 3 | 0 | 0 |
| 4 | 0 | 0 |

The release library built without a Rust tree. Lean approved 693 sites
and retained 655 checks. The replay build had 802 approved and 687 residual.
All 97 batched tests passed across the three Laser builds and on wasm32.
Both standalone probes passed all 877 Rust answers and 137 private cases.
The 535 observed display calls produced 206 distinct traces. The suite
refused all three explicit faults and all 78 sampled faults across 13 K
implementation files. The mutation sample is finite. Style and promotion
vectors cover selected inputs. Only the scope entry has a full call trace.

The carried-style benchmark returned six hits on each side over 65,536 IDs.
Across 11 final pairs the medians were 33,458 ns for Rust and 65,708 ns for K including
the FFI. The process peak was 2,031,616 bytes. The workload and combined
RSS do not establish full admission performance.

The repository gate passed all seven budget categories, 22 regression
tests, issue formatting and reference validation with zero errors.

## Integrated check

The final ./check.sh exited 1 with “Integration did not pass. See rung 3.”
The underlying Cargo runs returned 101. The observer and adapter each
passed 457 exact-core-plan tests and failed only app_and_declared_fixture_plans.
With all three modules replaced, exact-engine-origin passed 177 tests with
two ignored. That gives 634 passed, one failed and two ignored. Stock Rust,
observer and K-backed output matched byte for byte. The candidates differ
from the checked-in ledger. Exact output is in BLOCKERS.md and evidence.json.

## Open issues

The stock census blocks rung 3. Its ledger expects 81 apps and 101 plans.
The pin emits 83 apps and 103 plans. The direct dependent chosen for
integration is exact-engine-origin. Stock exact-core-link failed on missing
clipboard fields and exact-core-layout had three existing test failures.
The lead's joined source needs providers for plan_read_code, PLAN_NONE
and base_read_decimal. A scratch join including them built successfully.
Only the display group files were changed in Laser.

See BLOCKERS.md for diagnostics, NOTES.md for the verified join recipe and
research.md for limitations. Rerun ./check.sh after the reference owner
reconciles the census. Keep the stock assertion and the unchanged test set.
