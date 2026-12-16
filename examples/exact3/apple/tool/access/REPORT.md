# Access group report

## Coverage

All six assigned test files, 4,764 physical Rust lines, are partial at
rung 1. Zero files reached rungs 2, 3 or 4. No file is replayed in full.
Every row contains a case requiring a real product, simulator or XCTest
observation. The original Rust files are unchanged. See coverage.csv
for the individual limits.

## Results

The standalone Lean build approved 338 sites with 310 residual.
The common adapter archive approved 9,709 with 6,044 residual.
The 507-file writer graph builds on native and Wasm with 16,750 approved
and 9,630 residual on each. See whole-join.json for its source list.

All 280 checks passed on optimized native, sanitizer, Pilot and Wasm.
The 227 local checks cover socket names, inert rows, status transitions,
duplicate counts, Swift mutations and private boundaries. The other 53
compare admission and selection on 37 inputs and checkpoint handling
on 16 inputs. The fixed replay covers 267 Rust vectors and 13 private
checks. Each of visits, posts, work, socket names and Swift seeds also
passed a million generated comparisons and 499,968 invalid UTF-8 checks.

## Seven audit steps

1. Laser `3214567e` and rustc `1.100.1` came from the running tools.
   No silent finding names apple/tool. The access helpers use no floats.
2. The clean archive at `e1546ff66d` ran with separate build directories
   on macOS arm64. A before-and-after hash comparison found all 76,911
   archived files unchanged. Linux x86-64 remains unverified.
3. Both the standalone build and the 280-case replay passed with RUST_TREE
   unset. The two replays produced byte-identical K and Wasm with and
   without Rust. All four base files match snapshot 007 byte for byte.
4. Runtime probes detected six early returns in the local generated ABI
   and six in selected provider routes. No row claims integrated coverage.
5. The six test rows match the manifest and wc -l. All remain partial
   because each needs observations unavailable on this machine.
6. The arithmetic oracle compared 30 cases under each of two modes.
   All 14 checked panics matched code 7 with untouched output. The
   unchecked build wrapped as Rust did. See research.md for precedence.
7. Fast Wasm sweeps with at most two workers refused 187 of 195 local
   mutations. Eight equivalents are in mutation-survivors.tsv. Five
   additional faults in shared decisions failed the joined vectors.

## Original Rust suites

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
final medians were 3.870 ms and 2,100,000 requested bytes for K versus
3.675 ms and 2,400,000 bytes for Rust. The earlier sample reversed the
timing order. These samples do not establish parity.
