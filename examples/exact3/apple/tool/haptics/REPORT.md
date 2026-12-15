# Apple tool haptics

The haptics group covers 1,005 assigned Rust lines. Both source files
(961 lines) have K implementations. The playback test (44 lines) stays
Rust and both inputs replay against K. All three rows are at rung 2.
Rungs 0, 1, 3 and 4 each have zero rows. The stock Swift ceiling failure
blocks rung 3. No shipping Rust, Swift source or ceiling changed.

The group lives in `examples/exact3/apple/tool/haptics` on
`lane/apple-tool-g-haptics`. The Rust pin is fa6a2bcc. The compiler is
335a4d45 and rustc is 1.100.1. See evidence.json for full identities,
commands and counts. Run `./check.sh` there with the lane environment.
It preserves unsuccessful integration results and returns failure.

## Update 6 audit

The merge was already current. Both the lane and the recorded evidence
used compiler 335a4d45. The full pre-change rerun is in pre-change.json.
No coverage row was partial, adapter or untouched, so no status was
raised. The following changes reduced the remaining adapter work.

* In haptics.rs the input bridge now lends typed fields from the existing
  manifest. K constructs the token arena, checks the structure and selects
  bindings. The original tests now look up cues in the K frame directly.
  This removes JSON serialization and the second Rust cue map. Host code
  still converts arguments, supplies plan facts and calls the filesystem.
* In ahap.rs the existing K implementation now has raw-bit checks against
  the original timing and control methods. The Rust adapter only converts
  the returned frame to the interface's output type.
* Both haptic_playback.rs cases remain replayed. K selects the compiler
  arguments and macOS runs xcrun, swiftc and the resulting probes.

## Results

* The standalone archive with stamp and probe support built with 1,030
  Lean approvals and 704 residual sites. The 210-source six-group build
  had 7,677 approvals and 4,589 residual sites.
* All 469 cases passed on optimized native, ASan/UBSan, Pilot and Wasm.
  These cover 297 original vectors, eight private cases, 29 typed input
  replays, three typed boundary cases and 132 floating-point comparisons.
  Two additional Swift argument replays passed on the same four targets. Both Swift programs ran
  successfully under the original test target and the K argument driver.
* Native differential runs matched 1,000,521 AHAP inputs (25,419 accepted,
  975,102 rejected) and 1,000,000 manifests (230,380 accepted, 769,620
  rejected). Both the JSON and the typed input reader checked each
  manifest. The total number of input examples is 2,000,521.
* The checks refused 17 explicit implementation faults, one Swift flag
  change and seven adapter bypasses. The live adapter tests also verify
  foreign-call returns. The sampled kmutate checks refused 32 of 32,
  with zero timeouts. They covered up to four changes per file
  with seed 41. Twelve samples were rerun for manifest, value and AHAP.
  Twenty were carried with their original pin. The original typed-input
  survey missed an odd trailing word. A new test caught it on the rerun.
  The constant-only Unicode table had no candidates and
  was checked separately against all scalar values.
* The scratch adapter passed all 11 in-scope unit tests and both Apple
  playback tests. The macOS dependency passed 128 tests in 14 suites
  with 77 ignored. This includes its separate 13-pass library run.
* The repository gate passed, including 22 cap regressions and the
  reference check. The benchmark and noise control are in baseline.json
  and noise.json. Median time for 20,000 mixed validations was 18.92 ms
  in Rust and 22.56 ms in K. Peak RSS was 2,359,296 and 2,211,840 bytes
  respectively. K took longer in all seven pairs.

## Blocker and scope

The final linked library run reported 423 passed, one failed, 43 ignored
and one filtered. The earlier unfiltered run in initial-library.json
reported 424 passed, one failed and 43 ignored.
The failing test reproduced in isolation against the original Rust
bodies. The repeatable check follows the lead's exclusion of the unrelated
test that attempts to signal PID 1. The first run included that test and
the OS denied its signal. The same ratchet remains enabled in every run.

```
ratchets::tests::a_proxy_far_above_earlier_readings_passes_and_remains_in_the_result
apple/tool/src/ratchets_tests.rs:119:51
Swift has 23066 lines, ceiling 23000; reduce its source
stock    FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 467 filtered out
linked   FAILED. 423 passed; 1 failed; 43 ignored; 0 measured; 1 filtered out
```

The Swift sources and their ceiling are outside this group's assignment.
The group runs its own integration target and the wider tool library.
Other Apple tool integration targets belong to the lead and other groups.
The K job depends on externally supplied plan facts and host file effects.
The immutable receipt log can repeat CPU work as it grows. See README.md
for the interface, research.md for the limits and NOTES.md for the plan
projection request. The local alias is checked and the join succeeds.
