# Toolchain storage after the independent audit

## Outcome

The full storage differential passed on compiler 3214567e and Exact3
fa6a2bcc. All seven files remain at their previous status and rung.
The final full and benchmark runs used e943382f03 in a clean local
clone with LANE_ROOT unset. Git status stayed clean. The initial and
final successful runs agreed on all four suite inventories, failures
and generated counts. The [audit response](AUDIT-RESPONSE.md) describes the new tests.
The audited K returned the correct results. Its production code is
unchanged. The three platform tests still require Windows.

| Rung | Files | Rust lines | Status |
|---|---:|---:|---|
| 0 | 3 | 454 | Windows tests and junction fixture untouched |
| 1 | 0 | 0 | |
| 2 | 4 | 1,240 | Partial source files |
| 3 | 0 | 0 | Dependent fixture failed in both runs |
| 4 | 0 | 0 | |
| Total | 7 | 1,694 | |

## Changes by file

| Row | Change | Remaining dependency |
|---|---|---|
| local.rs | K publishes canonical and spelling identity chains from two typed ranges. The adapter dropped a tuple conversion and a failure map. | Working and held Windows opens. Rust backs native path and error results. |
| cache.rs | K projects the ordered stamp index directly into marker publication and fast comparison. It separates the manifest row, chooses private modes and selects the failure ticket across cleanup. | Shared Manifest decoder, validation and release reader. Rust converts public maps and calls the OS. |
| local_windows.rs | Existing K root dispatch matched the unchanged Rust body on 1,332 portable inputs. This was additional verification. | Windows prefix semantics and NT directory handles |
| cache_windows.rs | K now splits parent and leaf spans and selects entry handling. The parent comparison covered 1,331 paths and the visitor covered 15 modeled cases. | Native directory enumeration, handles, ACLs, stream locks and bounded reads |

The seven capability examples and their line counts are listed in
BLOCKERS.md. The three unrun test rows require a live NT filesystem,
cmd.exe junction creation and an x86_64 Windows bootstrap executable.
The shared Manifest type in the cache example is a proposal for the
lead. The compiler correctly reports that the declaration is absent.

## Checks

* Storage Lean verified 1,846 sites and retained 1,055 checks. The
  parent join reported `transport must stage the dependency
  xtc_download.lsrk in its join.order`. After staging both published
  transport modules in a scratch copy as in README.md, the combined
  graph verified 3,792 of 5,516 sites.
  A build without the Rust source tree reproduced the binding and
  native library byte for byte.
* The native comparison ran eight million generated cases, 1,024
  resolution pairs, 22 keep cases, 75 installs, 25 walks, 40 admission
  comparisons and 12 tree comparisons. The 462 original and 27 additional
  vectors passed on all three K builds and Wasm, as did the private
  protocol, edge, fixed and additional helper tests. The new native
  cases compare five directory effects, two live app.json reads and
  18 raw-byte origin decisions.
* The main and boundary replays rejected 100 and 12 edits. The three
  additional controls rejected M8, M4 and M10 by assertion. The three
  refreshed sweeps refused 116 of 120 mutations. Including 19 retained
  files the active ledger records 330 refusals and six equivalent
  edits. The inputs and original pin are checked in place.
* The Unix audit caught all 36 single omissions, the all-skipped run
  and a stale fingerprint. The native probes caught 45 skips and 45
  changed replies. All 36 separately compiled Unix substitutions
  masked the poisoned K return and failed the dependence check.
  These use Rust fixture expectations, including operation codes for
  internal calls. They do not exercise every adapter branch. Editing
  overlay.py to call K and return the Rust located body was rejected
  by the integration command before any suite could run.
* The repository gate passed all 22 cap tests, issue formatting and
  2,475 references. The seven-pair marker benchmark over 70,000
  inputs measured medians of 27.38 ms and 6,651,904 bytes for Rust
  and 40.28 ms and 6,782,976 bytes for K. The repeat Rust median
  was 26.23 ms on the shared machine.

## Integrated result and handoff

Stock and adapted exact-toolchain each passed all 96 tests. The
adapted run made 44,760 calls to 35 of 36 Unix bindings. Only
xtc_admit_step was absent from the stock workload. A separate eight-case
fixture through the original settle caller matched stock and made
48 xtc_admit_step calls. Its counts are separate from the stock tests.
One intermediate warm-cache run reused the supplemental binary in
the stock suite (96 passed, one extra test failed at lib.rs line 721).
Refreshing the stock source timestamp invalidates that binary, and
the checker rejects a supplemental name in the stock inventory.

Both exact-cli runs passed 166 tests and
failed every_cli_id_is_produced_by_its_fixture at cli/tests/fixtures.rs
line 237. Both received "The candidate failed the compatibility check"
and expected "The candidate failed the persisted-state compatibility
check". The adapted CLI called K four times. Rung 3 remains unqualified.

The lead needs to add the three Unix entries and stage the shared
siblings listed in NOTES.md and refresh shared/places on the audit
host. The group verifier exercises the probe without rewriting lead
evidence. Further qualification also requires coverage for all guards
and large inputs beyond single-slice limits. No exhaustive or native
Windows equivalence is claimed.
