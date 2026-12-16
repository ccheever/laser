# Apple tool controls

All six files and 1,140 assigned lines have rung 2 evidence. The
two production hook files are complete. Four Rust test files have
replays. No file is at rung 0, 1, 3 or 4. The lead still needs to
route the root inventory to the group table. Count each path once.
See [NOTES.md](NOTES.md).

| Status at rung 2 | Files | Rust lines | Scope |
| --- | ---: | ---: | --- |
| Complete | 2 | 130 | Control hooks and gesture hooks |
| Replayed | 4 | 1,010 | Pan, date picker, S2 textarea and gesture tests |

The gate runs 483 portable checks per engine and five million generated
comparisons. An additional 100,000 malformed byte strings exercise the
gesture text boundary. The new test drivers stay outside the production
join. Scripted device responses establish harness behavior only.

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

## Gesture replay

The 114-line Rust test advanced from untouched to replayed. K orders
project setup and app builds, keeps the four products in a typed array,
checks the original 307-byte image, and orders installation and XCTest.
It filters report lines and resolves deletion errors after the main
result. The Rust reference uses scripted file, build, simulator and
xcodebuild imports and retains the elapsed-time measurement.

The 27 traces contain 342 requests. K also refused all 1,959 short
windows in the successful trace. Three additional boundary tests bring
the total to 30 per engine. Lean approved 297 sites and left 193
residuals in the archive. Of one million generated reports, 277,568
printed nothing and 722,432 printed at least one line. K agreed with
Rust on the bytes in every case. The suite rejected 11 directed and
eight sampled faults.

## Remaining limits

* The unmodified tool fails its existing Swift source limit with
  `Swift has 23066 lines, ceiling 23000; reduce its source`.
* The library test that tries to terminate PID 1 is excluded under
  the lane's process restriction.
* Gestures requires a live device outside the lane and eight Xcode
  jobs. The original S2 test can take an existing booted simulator.
  Neither suite ran on a device. The replays do not cover live UIKit,
  keyboard, drag and drop or map interaction.
* The append import does not support the attempted no_alloc certificate.
  The regular Lean build succeeded. See the lane's BLOCKERS.md.

## Library comparison

The joined library run passed 423 tests, failed one and ignored 43.
One test was excluded. The only failure was
`ratchets::tests::a_proxy_far_above_earlier_readings_passes_and_remains_in_the_result`.
The unmodified control failed the identical assertion with the same
diagnostic. Both Cargo commands exited 101. The group checks for new
failures and retains this one. It precludes a rung 3 claim.

The prior repository gate twice exceeded 60 seconds during Python
reference validation. Both follow-up attempts exceeded the budget during
cap regressions after all seven budget categories passed. Run separately,
22 cap regressions, issue formatting and 2,371 reference checks passed.

The pre-change and S2 full checks each passed the comparison and
128 exact-macos tests across 14 suites. The final gesture check exited
1. The dependent passed 127 tests, ignored 77 and failed one. In
`appkit_navigation_scroll_keeps_native_range_and_indicator_clearance`,
Swift reported `Precondition failed: only the resting offset is due`.
The entire exact-macos command then passed 128 and ignored 77 on the
same joined build. The original failure remains in
[evidence.json](evidence.json) alongside the separate dependent retry.
