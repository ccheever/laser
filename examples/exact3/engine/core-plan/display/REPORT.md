# Display group report

All three assigned files have K implementations and pass rung 2. The
[response](AUDIT-RESPONSE.md) covers both audits. The second round
fixed a stale projection when a single display scope switches component
modes and added a bypass check for every adapter entry. The reference
census blocks rung 3. No test files were assigned to this group.

| Highest verified rung | Source paths | Rust lines |
|---|---:|---:|
| 0 | 0 | 0 |
| 1 | 0 | 0 |
| 2 | 3 | 1,450 |
| 3 | 0 | 0 |
| 4 | 0 | 0 |

## Verification

[Evidence](evidence.json) uses Exact3 fa6a2bcc, rustc 1.100.1,
compiler 9d7587d8 and base snapshot 006 on macOS arm64.
A clean export passed `./check.sh quick`. The K library built without
Rust sources. Lean approved 719 sites and retained 666 checks in the
library, with 872 approved and 720 residual in the suite.

- All 122 batched tests passed on all three Laser builds and on wasm32.
  Standalone native and wasm32 replays each passed 1,356 packets covering
  877 Rust answers and 479 private cases.
- All 535 observed scope calls reproduced the 206 committed distinct
  traces. Only display_in_scope has a full call trace. The remaining
  checks use selected and generated inputs. The production adapters
  matched Rust on shared ranges, caption presence and callbacks, layout
  depth, unread rows and cold and cached scope in both component modes.
- Rust and K agreed on a million cases for each of eight text paths,
  a million promotion plans, a million UTF-8 byte sequences and whitespace
  for all 1,112,064 Unicode scalars.
- All 40 adapter entries matched Rust and reached their required K
  operation. Bypassing any one of them failed its check. Two lower-level
  call replacements, 20 named audit faults and three Laser seeds also
  failed. The two separate archive runs with the second reviewer's edits
  failed at guard_payload and measures_typography respectively.
- The 13-file sample rejected 499 of 503 changes
  with no timeouts. Raw kmutate exited 1. The four survivors matched
  the [equivalence ledger](mutation-survivors.tsv) exactly.
- The unmodified parent join at 74a884c05 passed all ten steps in an
  archive with the system linker. The joined source had 5,696 approvals
  and 5,556 residual checks. The combined coverage renderer reported
  each assigned source once.

The [predicate benchmark](baseline.update4.txt) measured 34,500 ns for
Rust and 67,792 ns for K at the median of 11 scans of 65,536 IDs. Both
counted six hits each time. Peak combined RSS was 2,031,616 bytes.
The K time includes FFI. See [research.md](research.md) for limits.

## Integration

The integration classifier passed all 14 control cases. It exits 2
for an extra failure or missing evidence. The full `./check.sh` exited 1
for the shared stock census failure. With all three modules replaced,
exact-core-plan passed 457 tests and failed app_and_declared_fixture_plans.
The dependent exact-engine-origin passed 177 and ignored two. The Cargo
total was 634 passed, one failed and two ignored. The observer and adapter
used separate fresh targets. The original test tree stayed byte-identical.

Stock Rust, observer and adapter produced the same census of 83 apps and
103 plans. The pinned ledger expects 81 apps and 101 plans. Each run
reported a difference at line 1 and exited 101. The reference owner
needs to reconcile the ledger and inputs before another rung 3 attempt.
[BLOCKERS.md](BLOCKERS.md) records the error, the matching digest and
earlier failures in two other dependent candidates. No assertion,
fixture or expected output was changed.
