# Access group report

## Coverage

All six assigned test files, 4,764 physical Rust lines, are partial at
rung 1. Zero files reached rungs 2, 3 or 4. No file is replayed in full.
Every row contains a case requiring a real product, simulator or XCTest
observation. The original Rust files are unchanged. See coverage.csv
for the individual limits.

## Results

The standalone Lean build approved 335 sites with 312 residual.
The common adapter archive approved 9,706 with 6,046 residual.
The 507-file writer graph builds on native and Wasm with 16,747 approved
and 9,632 residual on each. See whole-join.json for its source list.

All 176 checks passed on optimized native, sanitizer, Pilot and Wasm.
The 123 local checks cover socket names, inert rows, status transitions,
duplicate counts, Swift mutations and private boundaries. The other 53
compare admission and selection on 37 inputs and checkpoint handling
on 16 inputs. The generated differential passed one million inputs
per entry for visits, posts and work. Of 60 local mutations, 58 were
refused. Two equivalent changes are documented in mutation-survivors.tsv.
Five additional shared-owner mutations were refused in scratch. See
owner-mutations.json. Six independent adapter bypasses were detected.

| Unmodified tests | Stock pass / fail | Linked pass / fail | Ignored per run |
| --- | ---: | ---: | ---: |
| accessibility | 5 / 0 | 5 / 0 | 9 |
| alerts | 1 / 1 | 1 / 1 | 4 |
| test_identifiers | 0 / 0 | 0 / 0 | 1 |
| exact-apple-tool library | 419 / 5 | 419 / 5 | 43 |
| exact-macos dependent | 128 / 0 | 128 / 0 | 77 |

The dependent passed 14 suites including the empty doc-test target.
The signal case targeting PID 1 was excluded from both library runs.
Only the three assigned integration binaries were selected. Within
those binaries six cases passed, one failed and fourteen were ignored.
Matching failed tests do not qualify a row. The default checker reports
differential agreement and records each failure and command in
evidence.json. See research.md for timing, memory and remaining host work.

## Blockers

* The installed command line tools report
  `xcrun: error: SDK "iphonesimulator" cannot be located`. The alert
  Swift matrix fails before type checking. The framework test also
  reports `ld: library 'System' not found`. Selecting full Xcode for
  a query reports an unaccepted license. No license was accepted.
* Three world library tests fail during the Metal build with
  `xcrun: error: unable to find utility "metal", not a developer tool or in PATH`.
* The library's Swift ratchet reports
  `Swift has 23066 lines, ceiling 23000; reduce its source`.
* No isolated CoreSimulator service or device storage is available
  inside the lane boundary. The original tests need real iOS products,
  a CLI lease, signed probes, UIKit and XCTest. The products group
  has no implementation in this checkout. Contract plans and synthetic
  checkpoints cannot establish live publication, controller behavior,
  link-map contents, outside visibility, VoiceOver or teardown on hardware.

Resume with the products writer, a licensed SDK with Metal and a private
simulator. Repeat the named host controls, replay the real launches and
outside observations, and keep the stock ratchet visible. No ceiling,
original assertion or shared source was changed.

The clean default run matched both sets of results. Each set contained
553 passes, 6 failures, 134 ignored tests and 1 filtered test. The
standalone socket benchmark made 60,000 allocations in each arm. The
final medians were 1.904 ms and 2,100,000 requested bytes for K versus
1.720 ms and 2,400,000 bytes for Rust. The earlier sample reversed the
timing order. These samples do not establish parity.
