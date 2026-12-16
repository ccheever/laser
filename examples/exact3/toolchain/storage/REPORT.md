# Toolchain storage after Update 7

## Outcome

The full storage differential passed on compiler 3214567e and Exact3
fa6a2bcc. All seven files remain at their previous status and rung.
Four implementation files gained code or comparisons in separate
commits. The three platform tests still require Windows.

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
  joined graph verified 3,603 of 5,282 sites through oracle/graph.py.
  A build without the Rust source tree reproduced the binding and
  native library byte for byte.
* The native comparison ran eight million generated cases, 1,024
  resolution pairs, 22 keep cases, 75 installs, 25 walks, 40 admission
  comparisons and 12 tree comparisons. The 462 fixed vectors and the
  private protocol, edge and three new fixed suites passed on all
  three K builds and Wasm.
* The main and boundary replays rejected 100 and 12 edits. The three
  new files rejected 119 of 120 sampled mutations. Together with the
  19 retained samples the ledger records 231 refusals and three
  equivalent edits. The inputs and original pin are checked in place.
* The Unix audit caught all 36 single omissions, the all-skipped run
  and a stale fingerprint. The native probes caught 45 skips and 45
  changed replies. All 36 separately compiled Unix substitutions
  masked the poisoned K return and failed the dependence check.
  These use Rust fixture expectations, including operation codes for
  internal calls. They do not exercise every adapter branch.
* The repository gate passed all 22 cap tests, issue formatting and
  2,371 references. The seven-pair marker benchmark over 70,000
  inputs measured medians of 39.25 ms and 6,553,600 bytes for Rust
  and 53.35 ms and 6,799,360 bytes for K. The repeat Rust median
  was 31.83 ms on the shared machine.

## Integrated result and handoff

Stock and adapted exact-toolchain each passed all 96 tests. The
adapted run made 44,760 calls to 35 of 36 Unix bindings. Only
xtc_admit_step was absent from the stock workload. Separate native
differentials exercise it. Both exact-cli runs passed 166 tests and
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
