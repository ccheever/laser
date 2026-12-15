# Static web modes lane

Both source files remain complete at rung 2. The two cases in
mode_census_tests.rs now have K replay coverage. Four pin test files
remain at rung 0. All seven Rust files in the integration workspace
are byte-identical to the pin and have one coverage row each.

| Rung | Files | Rust lines |
|---|---:|---:|
| 0 | 4 test files | 2,982 |
| 1 | 0 | 0 |
| 2 | 2 source files and 1 replayed test file | 952 |
| 3 | 0 | 0 |
| Total | 7 | 3,934 |

## Audit fixes

The K word writer and boundary selectors now divide the supplied tuple
from right to left. Both work above a 2^32 axis product. Full enumeration
uses the refreshed kernel bridge's overflow tags. Each adapter probe
requires the particular K export it exercises. An unrelated helper call
fails the guard. See AUDIT-RESPONSE.md for the failing examples before
the fixes, the regression cases and the remaining interface assumptions.

## Checks on 91ed8193

- Native and wasm32 Lean release builds each approved 1,242 sites and
  retained 773 runtime checks. All 892 cases passed on optimized native,
  ASan/UBSan and Pilot. Node checked 1,398 wasm calls. A clean archive
  with RUST_TREE unset repeated the checks with the final private tests.
- Ten seeded comparisons each ran a million inputs. The harness uses
  extracted Rust functions and focused reference models as described
  in research.md. Both stock probes passed and the vectors matched.
- All 34 adapter entries agreed with Rust. The guard rejected 34
  skipped calls and 34 incidental calls. The additional shape replay
  matched all five plan counts and 2,197 read requests.
- The mutation sample refused 443 of 452 faults. One short-buffer
  mutant triggered the inner timeout. Nine equivalent changes are
  explained in mutation-survivors.tsv. Two literal script faults and
  both empty setter identifier mutations failed byte comparisons.
- baseline.json records nine alternating pairs of 200,000 attribute
  writes. Median times were 29.22 ms for Rust and 12.94 ms for K.
  Median peak RSS was 2,310,144 and 2,277,376 bytes respectively.

The repository check passed 22 regression tests and verified 2,089
references across 47,010 files with zero errors.

## Integration and blockers

The full ./check.sh check exited 1 after writing fresh evidence.
The stock and linked pin matrices each passed 10 and failed the
same 31 tests with ignored cases included. Of 231 publication files,
230 were byte-identical. Only a temporary directory name differed in
hover-true/provenance.json. Both census runs passed 2/2.

Only 18 of 41 pin cases reached observed entries. Retired syntax,
unavailable format-7 constructs and incompatible publication expectations
remain in the reference. The 23 missing traces span all four pin files.

Across 88 targets exact-static-web passed 1,034, failed 50 and ignored
250. The dependent exact-web-routes-check passed 83, failed 8 and
ignored 21. The broad suites include missing files, stale asset records,
source limits, JS assertions and offline server failures. Only the mode
matrix and census have paired stock runs. Attribution of the broader
failures remains open. See oracle/failures and evidence.json.

The lead assembler joined embed, facts, modes, sanitize and edits with
zero diagnostics. All 42 landed groups together encounter duplicate
MOTION_NONE in styles and edits. See NOTES.md. Rung 3 requires passing
package and dependent suites. No shared sources or compiler files were
edited in this lane.
