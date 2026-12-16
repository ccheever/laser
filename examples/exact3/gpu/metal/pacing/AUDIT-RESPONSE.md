# Metal pacing audit response

The audited revision was 31a620780c. The rerun used a Git archive of
the Metal directory on Darwin arm64 with LANE_ROOT unset. The first run
was at 765e6d5857. The isolated stock comparison runs at 2bd1a15840.
See [evidence.json](evidence.json) for both pins and the command log.

## F1 — delivery during a seeded pause

The original Shared::deliver now supplies 64 more observations from
PacingSeed::DeliverWhilePaused. With a paused slot, no pending loan,
idle zero, generation 9 and seven deliveries, the two saved outcomes are

| drops_paused | action | pending serial | delivered | awaiting resize |
|---|---:|---:|---:|---|
| true | 1 | absent | 7 | true |
| false | 2 | 8 | 8 | false |

The matrix also varies prior occupancy, generation, stopping, idle and
pause state. The Apple-only seed is filtered only when regenerating
Rust answers on other systems. Both replay and audit run the full K
matrix before any host-specific filtering. Deleting the flag condition
in a scratch copy failed seven test batches in each mode with zero fuel
exhaustion. The audit-mode mutant ran with a nonexistent Rust tree.
M12 is also one of the 38 explicit faults in oracle/spec.py.

## F2 — host coverage

The Linux audit established native and Pilot rung 2. No claim of Linux
Metal execution is made. Cargo uses the original tests in a joined Apple
overlay. The driver records skipped host work. It runs seeded faults
before attempting WebAssembly and reports a missing Linux wasm-ld when
the linker fails to launch. I tested that branch with the audit diagnostic
and a simulated missing executable. Other compiler errors remain fatal.
The new verify mode writes only scratch evidence. The default check
still writes the file consumed by the parent Metal driver.

The first joined display run missed the thread limit on immediate device
loss. A fresh Rust source copy initially reused Cargo's joined binary.
That apparent stock pass is invalid. The revised check uses a separate
stock target directory, records the SHA-256 digest of each executable
and requires the linked K slot entry in the joined binary only. See
oracle/window-first-audit.txt and oracle/window-reused-binary.txt for
the original outputs. The latter measures the joined binary again.

The isolated joined run passed all 247 Metal and 60 painter tests
that were enabled. The separately invoked full window instrument passed
with zero failures. Its earlier teardown failure remains unresolved.
The Apple table now records all six rows at rung 3. The two source rows
remain partial and the four test rows remain replayed.

## F3 — reproducible mutation samples

Every sample records the full compiler commit, the SHA-256 of the
implementation under test, the exact selected Rust answers, the generated
K tests and the aggregate input digest. The latter includes all imported
K providers. The sweep commands read the generated K files directly.
The verdict, original source line and substitution remain beside these
hashes. The explicit fault results also include the altered source digest.

| Suite | Vectors | Refused | Reproduction |
|---|---:|---:|---|
| slot | 435 | 40/40 | new, 38 refused by the fast pass |
| owner | 300 | 39/40 | new, 31 refused by the fast pass |
| device | 34 | 40/40 | preserved |
| jobs | 66 | 40/40 | preserved |
| cell | 24 | 40/40 | preserved |

Slot and owner share vectors. For the preserved samples I compared the
reconstructed cases and K inputs byte for byte with the saved sweep
directories. The previous cell and job digests also matched. The only
equivalent change returns the same wait at exactly 5 ms, as recorded
in mutation-survivors.tsv. The entry moved to line 110.

The full check and the sweeps mode verify all 200 rows. Separate edits
to an implementation, shared provider, vector, test and recorded pin
each failed verification in scratch. Restoring them passed. No Rust
tree is needed for build, replay, faults or sweeps.

## Limit and refusal observations

* I first recorded 22 observations from the original methods with Rust
  overflow checks both disabled and enabled. Old K failed three batches
  with integer overflow. The raw slot now wraps u64 counters and u32
  idle at their respective limits. A pending serial of zero retains the
  loan. K also computes the state at the first overflowing increment.
  The adapter applies it and uses a native increment to honor the actual
  Rust overflow setting. The live overlay matched the same 22 results,
  including nine caught panics and the writes visible after each panic.
* Invalid operation 11 now returns 6 and preserves the slot. A two-word
  rate destination returns zero with no writes. A private K test also
  checks a short slot slice and an unknown flat operation.
* The generator checks all 16 splits of the 17-byte marker, including
  negative cases. It exercises the production iterator at u32::MAX and
  twice that length, then scans scaled byte loans with real K. It does
  not allocate or scan a contiguous 4 GiB string.

Both implementation rows remain partial. The Apple delegate, native
retains, cross-thread waits and surface-owned presentation storage still
require their host owners. See [REPORT.md](REPORT.md) for the live
results and [NOTES.md](NOTES.md) for the required interfaces.

The clean check with PACING_COMPARE_STOCK=1 exited 0. The isolated
stock control exited 1 on the occlusion thread limit. The joined run
passed that check. Both raw outputs are in evidence.json under
rung3.window, with their distinct binary digests and symbol results.
