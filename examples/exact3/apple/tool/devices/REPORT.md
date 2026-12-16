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

## Changes under compiler 335a4d45

No whole file moved to a higher rung. K now stores installed paths,
compares their Unix components and uses the original spelling during
reinstallation. K selects lifecycle arguments, decodes captured output,
builds diagnostics, materializes a typed JSON tape and writes sorted
lease JSON. K also owns native candidate row conversion, a sorted
cross-file pool index and the interactive launch sequence. The pin
cache and both serde derives were removed from the adapter.

Eight live files gained comparisons, with the evidence below. These are
transcript tests. None demonstrates that the application emitted the
input or that the platform responded correctly.

| File under tests | New comparisons |
| --- | --- |
| simulator/url.rs | 48 live and cold traces with missing and altered events |
| simulator/rulings.rs | 28 outcomes across all seven control and fault cases |
| simulator/fixtures.rs | 192 abort and observation outcomes across 48 seeds |
| simulator.rs | Ten paired rotations of IEEE edge values, in addition to the original finite case |
| simulator/buttons.rs | 20 outcomes across five control and fault cases |
| simulator/wire.rs | Six delivery conversions and 16 step and server outcomes |
| simulator/core.rs | Eight first-session label, frame and revision outcomes |
| simulator/geometry.rs | Eight resize, frame and font outcomes |

## Checks

The initial rerun before edits passed 215 checks per arm, 45 explicit
mutations and 19 closed command scenarios. I stopped the unfiltered
library run before the test that signals PID 1 and reran it with that
test excluded. The filtered baseline had 423 passes and one failure.

The final oracle has 530 Rust vectors and 29 state and boundary checks.
All 559 passed separately on native release, ASan/UBSan, Pilot
and Node Wasm. The Lean build of the library had 1,221 approved and
789 residual sites. Wasm including the tests had 3,529 approved and
945 residual sites. All 57 explicit changes were refused. The
sampled sweep records 72 refusals across 18 files. Twelve unchanged
production files retain their prior sweep and pin. The two edited files and
four new files have fresh results in survey.json. A standalone build and three-arm replay also passed
with the Rust source path absent.

The seeded generator ran 1,000,000 inputs for each of 19 entry
points and checked both results and refusals. Another stream checked
100,000 nested lease objects against serde_json. See evidence.json for
names, tag totals and invalid UTF-8 counts. Floating-point comparisons
use bits except for NaNs, which compare by class under R4.

All 25 closed command scenarios agreed on stock Rust and the K adapter.
Each produced the same ordered calls, 156 in total. All 64 ABI bypasses
were caught, including one returning the correct Rust PID. No real
simulator was created. The 9 device unit tests passed,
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
top-level checks have K replays, but the file remains at rung 0.
A complete run needs an authorized isolated simulator service and
the owning groups' fixes for the upstream assertions. Keep the original
tests and ceilings intact. Rust still owns live child, channel and directory
handles, parts of effect sequencing, conversion to public native types
and the external build boundary. The lane BLOCKERS.md maps each
unfinished file to its line count and minimal probe under repro/.
The compiler examples concern direct callbacks and retained arenas.
The host tests need an isolated simulator, with loopback for Notes.
The historical harness errors and their fixes are in research.md.

## Integrated failures

The default check leaves the following failures visible and returns a
nonzero status. Its logs are summarized in evidence.json with separate
records for the linked and stock builds.

| Suite | Passed | Failed | Ignored |
| --- | ---: | ---: | ---: |
| exact-apple-tool library | 423 | 1 | 43 |
| exact-session-ios library | 44 | 1 | 38 |

One additional Apple test was filtered. It sends a signal to PID 1
outside the permitted process set. It is neither a pass nor an ignore.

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
