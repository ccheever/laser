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
built fixture library use the same production K. The seven shared files
match base 007 byte for byte. The frozen shared types hash matches PLAN.md.

| Lean build | Sites |
| --- | --- |
| Native production archive | 1,229 approved and 800 residual |
| Native generator including fixtures | 1,358 approved and 916 residual |
| Wasm including replay assertions | 3,857 approved and 995 residual |

The stock example regenerated 627 vectors. Together with 40 K tests,
all 667 passed under optimized native, ASan/UBSan and Pilot. Wasm passed
667 checks. A clean Git export of the committed files built and
replayed without a Rust source tree. The two ABI probes and eight
missing-observation probes reproduced in that export.

The seeded comparison ran 1,000,000 inputs per entry across 21 entries,
including shown_presses and qualify_with. Both native ranking paths
together made 2,000,000 successful calls. The generator also checked
100,000 nested leases and exercised 499,968 invalid UTF-8 cases.
Floating arithmetic compares NaNs by class and every other bit exactly.

All 79 explicit mutations failed named assertions. The fresh
kmutate sample refused 168 faults in 21 files. M2 is documented
separately as equivalent. The sweep is a sample, so it does not prove
exhaustive guard coverage. The repository gate passed all 22 regression
tests, the budgets, issue formatting and reference checks.

The refreshed 49-input launch PID benchmark ran 490,000 calls per
process in six paired trials with matching checksums. Median elapsed
time was 13.42 ms in Rust and 41.00 ms through K. Peak RSS was
1,982,464 and 1,998,848 bytes respectively. Candidate insertion sort
remains a separate quadratic performance debt.

## Native integration

The stock and linked examples agreed on all 25 command scenarios and
the order of all 156 calls. The probe caught all 64 per-entry bypasses
even when the public outcomes matched stock.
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

The full check exited 0. Stock and linked runs failed the same tests
by name with matching counts. The failures remain visible in both
evidence files and prevent a rung 3 claim.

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
Value. K owns inventory sizing, ranking, pin validation, the device
jobs, bundle indexing, pool merging and lease JSON. Single fields
wider than u32 need a streaming ABI.

The 62 URL comparisons, 192 fixture outcomes, 28 ruling outcomes, 20
button outcomes, eight core and eight geometry checks and the suite
and wire transcripts exercise captured data. The eight rows remain at
rung 0. They need an isolated CoreSimulator, live UIKit observations
and, for Notes, loopback access. The ignored navigation test also
panics unconditionally at tests/simulator.rs line 422. BLOCKERS.md in
the lane maps all ten unfinished rows to minimal probes. Linux has
not been run in this lane.
