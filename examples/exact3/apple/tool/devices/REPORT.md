# Apple tool devices

The 13 assigned files cover 5,096 Rust lines. The reference tree and
its tests are unchanged. See AUDIT-RESPONSE.md for each finding,
the failing inputs before the fixes, and the controls added afterward.

| Highest rung | Files | Rust lines | Status |
| --- | ---: | ---: | --- |
| 2 | 2 | 1,375 | Partial interactive and simulator implementations |
| 2 | 3 | 326 | Replayed press, qualification and reader tests |
| 0 | 8 | 3,395 | Live platform observations outstanding |
| Total | 13 | 5,096 | No full-file promotion or rung 3 claim |

Each file has one row in the entire port. Line counts are the physical
size of each source file, including files that are only partly ported.

## Build and comparison

The run used Laser 3214567e49a7c269f30b969994aa3e2fde1541a2 and
rustc 1.100.1 (20ddd0171 2026-11-25) on macOS-27.2.1-arm64-arm-64bit. The Exact3 pin is
fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f. The production join and the separately
built fixture library use the same production K. The seven vendored files
match base 007 byte for byte. The group imports 16 published modules
for 14 shared interfaces, including their byte and key tables. The
14-group production join built in the lead's order.

| Lean build | Sites |
| --- | --- |
| Native production archive | 1,328 approved and 886 residual |
| Native generator including fixtures | 1,457 approved and 1,002 residual |
| Wasm including replay assertions | 4,112 approved and 1,081 residual |

The stock example regenerated 627 vectors. Together with 49 K tests,
all 676 passed under optimized native, ASan/UBSan and Pilot. Wasm passed
676 checks. A standalone export of the tracked group files built and
replayed without a Rust source tree. The two ABI probes and eight
missing-observation probes reproduced in that export.

The seeded comparison ran 1,000,000 inputs per entry across 24 entries,
including lease reads, lease arrays and installation sets. Both native ranking paths
together made 2,000,000 successful calls. The generator also checked
100,000 nested leases and exercised 499,968 invalid UTF-8 cases.
Floating arithmetic compares NaNs by class and every other bit exactly.

All 79 explicit mutations failed named assertions. The kmutate sample
records 184 refusals across 23 files. This update reran the 64 sampled
mutations in the eight edited production files. The other 120 results
retain their original sweep identity. M2 is documented
separately as equivalent. The sweep is a sample, so it does not prove
exhaustive guard coverage. The repository gate passed all 22 regression
tests, the budgets, issue formatting and reference checks.

The prior 49-input launch PID benchmark ran 490,000 calls per
process in six paired trials with matching checksums. Median elapsed
time was 13.42 ms in Rust and 41.00 ms through K. Peak RSS was
1,982,464 and 1,998,848 bytes respectively. Candidate insertion sort
remains a separate quadratic performance debt.

## Native integration

The stock and linked examples agreed on all 25 command scenarios and
the order of all 156 calls. For all 72 adapter entries the probe
detected a skipped K call and a separate substitution after K returned.
Each control preserved the public result and command order.
No real simulator was requested.

| Suite | Passed | Failed | Ignored | Filtered |
| --- | ---: | ---: | ---: | ---: |
| Device module filters | 9 | 0 | 0 | 459 |
| iOS pool filter | 25 | 0 | 0 | 58 |
| Simulator binary | 13 | 0 | 24 | 0 |
| Apple library, linked | 423 | 1 | 43 | 1 |
| Apple library, stock | 423 | 1 | 43 | 1 |
| iOS library, linked | 44 | 1 | 38 | 0 |
| iOS library, stock | 44 | 1 | 38 | 0 |

The filters overlap the library counts. Both Apple library runs exclude
one test that signals PID 1, outside this lane's process ownership.
The test source and original assertions remain intact.

The first full check exited 1. The volume filled during the stock
Apple library build. Its world-table linker reported “write() failed,
errno=28 (No space left on device)”. Two launch tests reported
“Os { code: 28, kind: StorageFull }”. This first control had 420
passes and four failures. After freeing scratch space I repeated the
entire stock Apple library command with the same test exclusion.
The table reports the retry. The first attempt remains under
rung3.earlier_attempts in evidence.json. The two remaining failures
prevent a rung 3 claim.

The Swift source ratchet at apple/tool/src/ratchets_tests.rs line 119
reports “Swift has 23066 lines, ceiling 23000”. The resident test at
session/ios/src/resident_tests.rs line 723 expects a captured compiler
input diagnostic for design/ink.forma. It receives forma-unreadable
and “No such file or directory (os error 2)”. Both assertions belong
to other groups.

## Remaining boundaries

Rust owns directory enumeration, files, process and channel handles,
threads, clocks, parts of effect sequencing, native public types and
the build boundary. The test-only pin bridge serializes an existing
Value. K owns inventory publication, candidate and pin byte tables,
selection, the device and event jobs, ordered ID sets, capture transfer,
bundle indexing and lease JSON. Child and file slots still depend on
Rust to perform the I/O and to release handles after exceptional exits.
AtDeviceCommand has no detached or inherited-stream mode. Single fields
and aggregate directories wider than u32 need a streaming ABI. See
NOTES.md for each missing operation.

The 62 URL comparisons, 192 fixture outcomes, 28 ruling outcomes, 20
button outcomes, eight core and eight geometry checks and the suite
and wire transcripts exercise captured data. The eight rows remain at
rung 0. They need an isolated CoreSimulator, live UIKit observations
and, for Notes, loopback access. The ignored navigation test also
panics unconditionally at tests/simulator.rs line 422. BLOCKERS.md in
the lane maps all ten unfinished rows to minimal probes. Linux has
not been run in this lane.
