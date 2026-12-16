# Apple tool ordering handoff

The four assigned paths cover 806 pinned Rust lines. Coverage is by
highest evidenced rung for the behavior named in coverage.csv.

| Rung | Files | Lines |
| --- | ---: | ---: |
| 0 | 0 | 0 |
| 1 | 0 | 0 |
| 2 | 4 | 806 |
| 3 | 0 | 0 |
| 4 | 0 | 0 |

One source file (402 lines) is complete at the host request boundary.
All three Rust test files (404 lines) are replayed. No partial or
untouched rows remain. The lead aggregate matches all four rows.

## Audit changes

K interns each requested name once and checks each original position.
For oversized projections it accepts bounded windows, keeps u64 offsets
and decides addresses and errors. K also selects the diagnostic path
and supplies the zero-write and index-unavailable text. The host lends
buffers, projects public values and executes I/O and ticket requests.
See [the audit response](AUDIT-RESPONSE.md) for the fixes and limits.

## Verification on 3214567e49

* Optimized native, ASan/UBSan, Pilot and Wasm each passed 104 ordering
  tests and 142 fixtures, including 126 launch cases. Without a Rust
  tree the build passed all 104 ordering and 140 committed fixture tests.
  The full check adds the two live dependency graphs.
* Lean approved 355 of 512 production sites and 1,148 of 1,868 launch
  harness sites. The Wasm runs approved 903 of 1,192 ordering and
  1,317 of 2,035 fixture sites. Remaining checks stay at runtime.
* The Rust comparison passed one million parses and a million maps on
  each of the indexed and windowed paths. A sparse 4 GiB map, nine
  reduced projection limits and three large duplicate workloads passed.
  The launch oracle checked a million JSON inputs (50,553 refused) and
  a million scene comparisons.
* All 16 ordering and three launch bypasses failed as intended. The
  auditor's header edit failed three named cases. The fixture tests
  detected all 29 targeted edits. The refreshed and retained sweeps
  rejected 81 of 84 sampled edits. The three equivalents are explained
  in mutation-survivors.tsv.
* Eight standalone Rust tests passed. All 12 assigned Cargo tests passed.
  Four inline tests call the adapter directly. The other eight have
  separate K replays. No claim is made for production Swift emission.
* The dependent exact-macos suite passed 128 tests across 14 suites
  with 77 ignored. A fresh copy passed `./check.sh differential`.
  [Evidence](evidence.json) uses that run for rungs 1 and 2 and the
  full check for integration. Both runs had identical production hashes.
  Only the ordering Wasm approvals changed after the last test edits.
* The 60-second npm check timed out. All four components passed
  separately, including 22 cap tests and 2,288 checked references.
  The run used macOS arm64. Linux was not tested.

## Why rung 3 is open

The library reported 423 passed, one failed, 43 ignored and one
filtered. The stock Rust control failed the identical case, with 467
filtered. Both Cargo commands returned 101. The default group command
writes both results and exits nonzero.

    ratchets::tests::a_proxy_far_above_earlier_readings_passes_and_remains_in_the_result
    Swift has 23066 lines, ceiling 23000; reduce its source

The excluded lib_tests.rs case sends SIGTERM to PID 1. The lane
permits signaling only processes it started. Other groups' external
suites were outside this run. The lane also prohibited reviewers, so
Astra 6.3, Fable and Neon seats remain open. No shared type changes
or compiler fixes are required for the assigned rows.

## Performance decision

Keep shipping Rust. Eleven paired samples gave median K/Rust ratios
of 3.70 for parse, 3.15 for map, 3.47 combined and 0.96 for 100,000
repeated names against 100,000 live lines. The last 95% interval was
0.68–1.36. The ordinary workloads regressed and the repeat result is
unresolved. See [research.md](research.md#audit-paired-measurements)
for memory, uncertainty and the limits of the comparison. No Swift
link was timed.
