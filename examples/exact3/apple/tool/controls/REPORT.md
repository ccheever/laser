# Apple tool controls

Of 1,140 assigned Rust lines, 1,026 have rung 2 evidence and 114 remain
at rung 0. No file is at rung 1, 3 or 4. Count the six paths once.
The root inventory still reads the previous copy of these rows. The
lead handoff is in [NOTES.md](NOTES.md).

| Highest rung | Files | Rust lines | Scope |
| --- | ---: | ---: | --- |
| 2 | 5 | 1,026 | Both complete hook sources, pan, date picker and S2 replays |
| 0 | 1 | 114 | Gesture XCTest |

## Evidence

The K code builds without Rust. The hook library has 30 approved and
14 residual Lean sites. The standalone replay has 246 checks and the
two plan representations have 132 combined checks. All passed on
optimized native, ASan/UBSan, Pilot and Wasm. Two million generated
native comparisons agreed. The mutation sweep rejected 87 changes
and retained one equivalent cursor extension. Nine directed mutations,
six early exits and six discarded K results were detected.

All 52 hook tests passed. The 203-source join with selection approved
6,283 sites with 4,012 residuals. Both pan tests passed in this join.
Both original date tests passed and the supplemental K-emitted hooks
served all three timezone runs. Four supplemental textarea variants
compiled for iOS Simulator. The standalone Rust harness never invokes
the ported tool methods.

[Measured predicate cost](benchmark.json) was 21.16% higher for K by
median paired time. Neither arm allocated through the host counter.
This result covers a single call boundary. Retain the Rust implementation.

## S2 textarea replay

The 759-line Rust test advanced from untouched to replayed. Its K
driver assembles all six source files, applies the two W1 mutations,
chooses targets and flags for five builds, selects a device from raw
JSON, tracks boot ownership, checks stdout and stderr, and orders
shutdown after success or failure. The Rust harness retains the mutex,
temporary directory and file operations. Scripted xcrun completions
replace device calls. The embedded Swift is opaque input.

All 75 portable checks passed on each engine, including 65 process
traces, six files and four additional boundary cases. The K archive
had 579 approved and 434 residual Lean sites. The million generated
inventories gave 721,827 absent, 135,599 borrowed and 142,574 boot
selections. A further million SDK and seed text comparisons agreed.
The eight directed faults and eight sampled faults were all refused.
All five original variants linked for iOS Simulator, in addition to the
four supplemental hook builds. No CoreSimulator command was sent.

## Remaining limits

* The unmodified tool fails its existing Swift source limit with
  `Swift has 23066 lines, ceiling 23000; reduce its source`.
* The library test that tries to terminate PID 1 is excluded under
  the lane's process restriction.
* Gestures requires a live device outside the lane and eight Xcode
  jobs. The original S2 test can take an existing booted simulator.
  Neither device suite was run. Replaying the three gesture plans
  and compiling the editor declarations do not cover UIKit interaction.
* The append import does not support the attempted no_alloc certificate.
  The regular Lean build succeeded. See the lane's BLOCKERS.md.

## Library comparison

The joined library run passed 423 tests, failed one and ignored 43.
One test was excluded. The only failure was
`ratchets::tests::a_proxy_far_above_earlier_readings_passes_and_remains_in_the_result`.
The unmodified control failed the identical assertion with the same
diagnostic. Both Cargo commands exited 101. The group checks for new
failures and retains this one. It precludes a rung 3 claim.

The repository gate twice exceeded 60 seconds during the Python
reference check. Run separately, caps, 22 cap tests, issue validation
and reference validation passed.

The real dependent exact-macos passed 128 tests across 14 suites.
It ignored 77 and failed none. The group gate exited zero after
matching the stock failure. See [evidence.json](evidence.json).
