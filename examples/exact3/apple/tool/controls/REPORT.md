# Apple tool controls

All six files and 1,140 assigned lines have rung 2 evidence. The
two production hook files are complete. Four Rust test files have
replays. No file is at rung 0, 1, 3 or 4. The lead's inventory selects the
group table. The redundant parent rows still need the lead's patch.
The group count includes each path once.
See [the audit response](AUDIT-RESPONSE.md) and [the lead handoff](NOTES.md).

| Status at rung 2 | Files | Rust lines | Scope |
| --- | ---: | ---: | --- |
| Complete | 2 | 130 | Control hooks and gesture hooks |
| Replayed | 4 | 1,010 | Pan, date picker, S2 textarea and gesture tests |

On macOS, `./check.sh` exited 0 with compiler `3214567e49`.
It ran 483 portable checks per engine and five million generated
comparisons. Other hosts keep the same K replays and skip
the two macOS-only Rust suites. An additional 100,000 malformed byte strings exercise the
gesture text boundary. The new test drivers stay outside the production
join. Scripted device responses establish harness behavior only.

## Evidence

The K code builds without Rust. The hook library has 30 approved and
14 residual Lean sites. The standalone replay has 246 checks and the
two plan representations have 132 combined checks. All passed on
optimized native, ASan/UBSan, Pilot and Wasm. Two million generated
native comparisons agreed. The regenerated mutation sweep rejected 67 of 68 changes
and retained one equivalent cursor extension. Nine directed mutations,
six early exits and six discarded K results were detected.

All 52 hook tests passed. The 203-source join with selection approved
6,286 sites with 4,015 residuals. Both pan tests passed in this join.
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

The stock and joined library runs each passed 423 tests, failed one
and ignored 43. Each excluded the PID 1 test. The only failure was
`ratchets::tests::a_proxy_far_above_earlier_readings_passes_and_remains_in_the_result`.
The unmodified control failed the identical assertion with the same
diagnostic. Both Cargo commands exited 101. The group checks for new
failures and retains this one. It precludes a rung 3 claim.

The dependent exact-macos run passed 128 tests in 14 suites, with
77 ignored and zero failures. All five regression tests for target
selection and stock comparisons passed. Linux target selection was
tested via rustc cfg on macOS. A native Linux run remains unverified.

Both audit runs of `npm run check` passed all seven budget categories,
22 cap regressions and issue formatting. Both then returned
`LLP references and metadata: spawnSync python3 ETIMEDOUT` at the
shared 60-second limit. The standalone `python3 ref-check` passed
2,475 references across 337 LLP documents with zero unchecked.

The earlier gesture run had an intermittent AppKit failure. The full
dependent retry passed. The original failure and the retry remain in
the evidence at commit 081cb29c04. The current [evidence](evidence.json)
records only the new run.
