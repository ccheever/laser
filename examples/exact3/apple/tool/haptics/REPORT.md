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

## Results

* The standalone archive with stamp and probe support built with 1,016
  Lean approvals and 693 residual sites. The 209-source six-group build
  had 7,662 approvals and 4,578 residual sites.
* All 297 committed vectors and eight private cases passed on optimized
  native, ASan/UBSan, Pilot and Wasm. Two additional Swift argument
  replays passed on the same four targets. Both Swift programs ran
  successfully under the original test target and the K argument driver.
* Native differential runs matched 1,000,521 AHAP inputs (25,419 accepted,
  975,102 rejected) and 1,000,000 manifests (230,380 accepted, 769,620
  rejected). The two counts refer to different input families.
* The checks refused 17 explicit implementation faults, one Swift flag
  change and seven adapter bypasses. The sampled kmutate run refused
  28 of 28, with zero timeouts. It sampled up to four changes per file
  with seed 41. The constant-only Unicode table had no candidates and
  was checked separately against all scalar values.
* The scratch adapter passed all 11 in-scope unit tests and both Apple
  playback tests. The macOS dependency passed 128 tests in 14 suites
  with 77 ignored. This includes its separate 13-pass library run.
* The repository gate passed, including 22 cap regressions and the
  reference check. The benchmark and noise control are in baseline.json
  and noise.json. Median time for 20,000 mixed validations was 28.99 ms
  in Rust and 37.90 ms in K. Peak RSS was 2,375,680 and 2,211,840 bytes
  respectively. Host variability prevents a speed claim.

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
