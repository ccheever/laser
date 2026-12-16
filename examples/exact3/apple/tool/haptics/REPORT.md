# Apple tool haptics

All 1,005 assigned Rust lines remain at rung 2. The two complete source
rows are ahap.rs (420 lines) and haptics.rs (541 lines). Both cases of
haptic_playback.rs (44 lines) replay through K. Rungs 0, 1, 3 and 4
have zero rows. The stock Swift ceiling failure blocks rung 3. No
shipping Rust, Swift source, compiler or ceiling changed.

Run `./check.sh` in `examples/exact3/apple/tool/haptics` with the
environment in [README.md](README.md). The check keeps the failed
integration result and exits 1. [evidence.json](evidence.json) and
[storage.json](storage.json) record macOS arm64, compiler 3214567e,
rustc 1.100.1 and Exact3 fa6a2bcc. [AUDIT-RESPONSE.md](AUDIT-RESPONSE.md)
addresses all seven findings.

## Results

* The standalone archive with stamp and probe support built with 1,031
  Lean approvals and 706 residual checks. The same command built without
  the Rust tree. All six vendored base files match snapshot 007.
* All 565 core replays passed on optimized native, ASan/UBSan, Pilot
  and Wasm. The two Swift argument tests passed separately on the same
  four targets. The core Wasm build recorded 3,216 approvals and 775
  residual checks.
* Native K matched 1,000,525 AHAP answers (24,037 accepted and 976,488
  refused) and 1,000,000 manifests (230,380 accepted and 769,620 refused).
  Each manifest ran through the JSON and typed readers. Wasm also matched
  4,096 generated AHAP answers and 1,024 manifests through both readers.
* All 27 explicit changes were refused, including the five missed by the
  earlier vectors. The Swift flag mutation, seven adapter skips and eight
  changes to returned K results all failed the designated tests. Three
  storage failure controls also refused the corresponding mutated callers.
* The nine-file kmutate sweep refused 299 of 308 changes with zero
  timeouts. Of the nine that survived ordinary inputs, three failed
  the separate storage tests above. Six equivalent edits are explained
  in [mutation-survivors.tsv](mutation-survivors.tsv).
* The scratch adapter passed all 11 scoped unit tests and both original
  playback tests. Both K-driven Swift probes compiled and ran. The
  exact-macos dependent passed 128 tests across 14 targets with 77
  ignored. Its 13 library passes are included in that total.
* The mixed benchmark took 20.96 ms in Rust and 14.43 ms in K at the
  median of seven pairs of 20,000 validations. The parser now borrows
  plain token spans. The 1 MiB path took 3.73 ms in K and 0.70 ms in
  Rust. See [research.md](research.md) for memory, noise and other sizes.

The repository gate passed all 22 cap regressions, issue formatting and
LLP reference checks. The no-Rust build also reproduced the identical
joined K source with both lane variables removed.

## Integration blockers

The tool library reported 423 passed, one failed, 43 ignored and one
filtered. The failing test reproduced in isolation with the original
Rust bodies. The repeatable check follows the lead's exclusion of an
unrelated test that attempts to signal PID 1. The earlier unfiltered
result remains in Git at 5dece5f8cf in initial-library.json. The
pre-audit report remains at 308ae0da68 in pre-change.json.

```
ratchets::tests::a_proxy_far_above_earlier_readings_passes_and_remains_in_the_result
apple/tool/src/ratchets_tests.rs:119:51
Swift has 23066 lines, ceiling 23000; reduce its source
stock    FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 467 filtered out
linked   FAILED. 423 passed; 1 failed; 43 ignored; 0 measured; 1 filtered out
```

The default lead join at e8e8008207 fails on unresolved TOML functions
with and without haptics. The previous six groups still join (250 files,
8,968 approvals and 5,435 residual checks). The 11-group build without
catalogue_inputs also passes. Disabling the obsolete TOML rename in a
scratch-only control builds all 353 sources from 12 groups. [joined.json](joined.json)
records all five runs. [NOTES.md](NOTES.md) gives the lead the change.

The Swift ceiling and shared join code are outside the three assigned
files. The group has no remaining partial or untouched rows. The host
supplies plan facts, calls the filesystem and runs Swift. Device
playback and the rest of the Apple tool integration suite remain
outside this group's checks.
