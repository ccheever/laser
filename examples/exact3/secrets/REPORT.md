# Secrets lane

Partial Linux integration on lane/secrets. Whole-crate rung 3 remains
open. The experiment is in laser/examples/exact3/secrets. Shipping Rust
is unchanged. Rebuild with ./check.sh in that directory, then run
./check.sh bench separately. The repository copy of this report is
relative to that directory.

| Highest demonstrated rung | Source rows | Test rows |
|---|---:|---:|
| 0 | 1 untouched | 0 |
| 1 | 0 | 0 |
| 2 | 0 | 0 |
| 3 | 5 partial | 5 replayed and 1 partial |
| 4 | 0 | 0 |

None of the six source files is complete. Rung 3 applies to the
integrated portions listed in coverage.csv. Five test files ran all
their cases on Linux. The OAuth test file ran 31 of 36. One additional
test is inline in lib.rs. See README.md for the interface, state owners
and scaffolding counts.

## Scope and next work

K owns name rules, sorted record storage, flight exclusion, backup XML
scanning, desktop targets, slot and journal codecs and SHA-256. It
selects fallback and publication steps, lease and flight requests,
permit, cleanup and ancestry order, and directory policy. Vendored
grants files were checked against the lane checkout. Local schema helpers
are listed in research.md. No missing Exact3 dependency was reimplemented.

Remaining limits are detailed in BLOCKERS.md with diagnostics.

* The native small-arena budget disagrees with Pilot at byte nine.
  The production owner uses unbounded arenas. A real spill rollback
  test passes separately.
* Wasm emission lacks LaserArena and the owner build rejects a target.
  Rust checks on wasm32-unknown-unknown. Only portable K runs there.
* The record importer refuses bool fields. Joining the owner sources
  works on native.
* Windows Credential Manager is the substance of windows.rs. Per
  PORTING.md it stays untouched. Five OAuth tests need macOS, Apple
  or Android, or Windows. The scratch adapter targets Linux.
* Rust retains OS interfaces, path and ACL work, lock and callback
  lifetimes, buffer allocation, some orchestration and public trait
  projections. JSON error details and extreme capacity remain gaps.
  Replay does not independently reconstruct every OS failure trace.

Next steps are platform-specific runners, compiler support for bounded
and Wasm arenas, and additional descriptor failure traces before narrowing
the remaining Rust paths. The Linux evidence alone cannot certify them.

## Checks at handoff

Exact3 fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f and compiler
dc92ac9bdf9c69cb80b57c2959c232341494323a. See evidence.json for
commands, hashes, per-group counts, test inventory and expected failures.

* Lean on native64 and wasm32 approved 510 sites each with 230 residual
  each. The native SecRecords owner had 19 approved and 50 residual.
* Each of optimized native, ASan/UBSan and Pilot passed 158 tests
  (149 differential and 9 private). All 58 mutations were rejected.
  Node passed 154 portable Wasm tests.
* Offline locked Cargo with desktop passed 86 exact-secrets and 3
  exact-pkg-local-auth cases in each tree. The 89 names matched.
  The separate temporary exhaustion and failed append probe also passed.
* Name classification ran eight alternating release pairs per measurement
  with checksum 130000. The final ranges were 4.836 to 5.077 ms Rust and
  1.581 to 1.677 ms K. Combined peak RSS was 2,324 KiB. The baseline and
  final raw pairs are in oracle. K returns codes while Rust constructs
  errors. This is a narrow timing sample on a shared machine.
* Repository checks passed all seven budget categories, 22 regression
  cases, issue format and 830 LLP references. The first npm run made
  an unintended automatic version lookup outside the network fence.
  Its scratch log recorded `http fetch GET 200 https://registry.npmjs.org/npm`.
  No package was installed. The repeat uses npm_config_offline=true
  and npm_config_update_notifier=false. Cargo ran offline and locked.
