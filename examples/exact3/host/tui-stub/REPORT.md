# exact-tui-stub lead report

The crate is partial. The lead ported the reload group and froze
types.lsrk before planning the other six writers. PLAN.md and GROUPS.tsv
cover all 19 Rust files and 14,089 physical lines once. An inventory
check against the pinned tree verified file names, group order, line
counts, exclusive ownership and the three lead coverage rows. Split
coverage follows WORKAROUNDS.md R6. The 16 files and 12,720 lines in
the other groups have no lead coverage claim.

| Highest lead rung | Files | Rust lines | Status |
| --- | ---: | ---: | --- |
| 0 | 1 | 29 | lib.rs untouched |
| 1 only | 0 | 0 | |
| 2 | 2 | 1,340 | wake.rs complete (50), reload.rs partial (1,290) |
| 3 | 0 | 0 | |
| 4 | 0 | 0 | |

Rust lines measure file scope. Only wake.rs is complete. K drives pipe
setup and cleanup, bounded history, text conversion, registry ordering,
metric publication, hot reload generation changes, status updates,
callback and timer control, request IDs, JS validation and object keys.
The Rust overlay retains live VM resources, dispatch code, allocations,
thread synchronization, aggregate and promise construction, exceptions
and channels. No test file has been counted as replayed by the lead.

## Results

* The native library with unchanged helpers has 475 Lean approvals and
  200 residual sites. K tests passed 50 per arm on native O3, native
  ASan/UBSan and Pilot, plus 50 on Wasm. There are 690 vector assertions
  including 26 scripted wake histories with observed descriptor release.
* Phase and overlay parsing matched one million generated inputs each.
  Those include 365,089 malformed UTF-8 inputs. Overlay returned 604,948
  exact error messages on valid strings.
* All 28 explicit K mutations failed tests. The eight kmutate jobs
  refused 317 of 320 seeds. Three equivalents remained and no seed timed
  out in the final runs. See mutation-results.tsv and mutation-survivors.tsv.
* The stock crate and mixed adapter passed the same 15 unmodified
  default integration tests each. The tests reached 19 TUI exports.
  The linked probe reached all 21, including the real pipe, and matched
  438 vector assertions. The audit rejected every individual early
  return and the unmodified stock substitution. Cargo metadata found
  zero dependents. Native results apply to Linux x86-64.
* The ring baseline includes nine optimized triples of 200,000 pushes.
  Median wall times were 9.334 ms Rust, 11.055 ms second Rust run and
  11.602 ms K. All peak RSS readings were 12 MiB. Noise precludes a
  conclusion about speed.
* Repository checks passed, including 22 budget regression tests and
  zero invalid or unchecked references.

## Blockers and failures

* src/lib.rs needs feature gates and reexports for the other owners.
  Public reexports in the K facade probe returned
  `lib.lsrk: K line 1: expected fn or pub fn`.
* src/reload.rs still needs a VM and heap owner and a worker integration
  boundary for root lifetimes and reentrant callbacks. The extern and
  slice-field failures are reproduced in BLOCKERS.md. The mixed runtime
  cannot establish full replacement.
* There is no dependent at the Rust pin for the second half of rung 3.
  The coordinator can staff surface, serve, kernel, build, worker and
  driver from GROUPS.tsv. The two TCP tests are feature gated and
  outside the allowed network scope.
* The original mutation of an unbounded metrics loop failed to terminate.
  The bounded implementation was retested. The earlier archiver, Rust
  keyword and test-double errors and fixes are in BLOCKERS.md and
  research.md. No failing port test was waived.
* The full branch whitespace check reports
  `vendor/plan/kernel-helpers/types.lsrk:52: new blank line at EOF.`
  This vendored types file must stay identical to its provider. The
  byte comparison passed and the authored files passed git diff --check.

Next integration needs the six named writers and a K-capable Ibex
resource boundary. Keep shipping Rust. See README.md for reproduction
and the measured size of all excluded scaffolding.
