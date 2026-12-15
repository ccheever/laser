# Apple tool devices

The lane covers 13 Rust files and 5,096 physical lines at the pin.
Shipping Rust is unchanged. Counts use the highest demonstrated rung
per file. The lines in a partial file are its inventory size.

| Rung | Files | Rust lines | Status |
| --- | ---: | ---: | --- |
| 0 | 8 | 3,395 | Remaining native simulator qualification |
| 1 | 0 | 0 | No build-only claims |
| 2 | 2 | 1,375 | Partial interactive and simulator implementations |
| 2 | 3 | 326 | Press, qualification and reader inputs replayed |
| 3 | 0 | 0 | Linked suites failed |
| 4 | 0 | 0 | No independent review claimed |

K owns parsing, filtering, selection, persisted bytes, command framing,
lease publication, boot and recovery decisions, PID handling, deadlines,
event filtering, checkpoint validation and cleanup requests. The host
still owns native process and filesystem storage, channel delivery,
cross-file ID aggregation and parts of path and diagnostic construction.
See README.md for the ABI and the full ownership boundary.

## Checks

The oracle has 194 Rust vectors and 21 additional state or misuse tests.
All 215 passed separately on native release, checked ASan/UBSan, Pilot
and Node Wasm. The Lean build of the library had 1,061 approved and
699 residual sites. Wasm including the tests had 2,071 approved and
797 residual sites. All 45 explicit changes were refused. The separate
kmutate run refused all 56 sampled changes across the 14 production
files. Neither run timed out. A build and three-arm replay with no
Rust reference available also passed.

All 19 closed command scenarios agreed on stock Rust and the K adapter.
Each produced the same ordered calls, 123 in total, including two
unique reinstalls following three successful installs and a failed
restart. No real simulator was created. The 9 device unit tests passed,
including the actual stopped-child timeout and reap check. The iOS
pool filter passed 25 tests. The simulator binary passed 13 enabled
tests and kept 24 ignored. These filters overlap the library counts.

The repository gate passed the budgets, 22 regression tests, issue format
and reference validation. The frozen type hash, the seven vendor copies
and the path and line counts of all 13 coverage rows were checked.

The initial paired launch PID benchmark ran 360,000 calls per process
with equal checksums. Median elapsed times were 14.05 ms in Rust and
40.12 ms through K. Peak resident sizes were 1,982,464 and 1,998,848
bytes. The result covers only that parser.

## Blocked qualification

The ignored native device cases require state outside the lane.
The Notes wire test also needs loopback. The ignored navigation test
panics unconditionally at tests/simulator.rs:422. The two enabled
top-level checks have K replays, but the file remains uncredited.
A complete run needs an authorized isolated simulator service and
the owning groups' fixes for the upstream assertions. Keep the original
tests and ceilings intact. The historical harness errors and their
fixes are in research.md.

## Integrated failures

The default check leaves the following failures visible and returns a
nonzero status. Its logs are summarized in evidence.json with separate
records for the linked and stock builds.

| Suite | Passed | Failed | Ignored |
| --- | ---: | ---: | ---: |
| exact-apple-tool library | 424 | 1 | 43 |
| exact-session-ios library | 44 | 1 | 38 |

In apple/tool/src/ratchets_tests.rs at line 119 the measured Swift source
exceeds the limit by 66 lines. The same test fails on stock Rust.

```text
Swift has 23066 lines, ceiling 23000; reduce its source
```

In session/ios/src/resident_tests.rs at line 723 the replacement compile
test expects “captured compiler input design/ink.forma:” after removing
the file. The failure includes a private temporary path in the output.

```text
.../started/source/design/ink.forma:0:0 [forma-unreadable] the app's design `.../started/source/design/ink.forma`: No such file or directory (os error 2)
```

An earlier run also saw “fatal: not a git repository” and “package
collision in the lockfile: packages exact-canvas v0.1.0”. Initializing
the scratch repository and separating the targets cleared both.
The concurrent stock control saw “device_private.inc changed during
rebuild; retry open ios”. The default check sequences fixture generation
before compilation to avoid changing the monitored tree.

The final stock controls each failed at the same assertion as the
linked library with the same diagnostic. The failures reproduce on
the pinned Rust code independently of this adapter. The group check
exited 1. No source row is marked complete.
