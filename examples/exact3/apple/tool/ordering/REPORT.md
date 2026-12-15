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

The source row is complete at the host request boundary (402 lines).
K owns parsing, span selection, the live address index, diagnostics,
private staging, retries, cleanup and argument frames. Rust drives
the calls, projects public Rust values and executes file, environment
and process ticket requests. Two external test files are replayed
(213 lines). The launch test file is partial (191 lines). Only the
manifest decisions, world counts and typed plist output are covered.
No shipping change.

## Checks

* All 86 ordering and 40 fixture tests passed on each of optimized
  native, ASan/UBSan, Pilot and Wasm. Lean approved 317 of 455 native
  sites, leaving 138 runtime checks. The lead join built 207 files
  with 7,441 of 11,823 sites approved.
* One million parses and one million maps agreed with optimized Rust.
  The original and adapter each passed four standalone cases. All
  15 ABI bypasses and seven fixture mutations were detected. Of 60
  sampled K edits, 58 were rejected and two equivalent edits are
  explained in mutation-survivors.tsv.
* The Cargo overlay passed all 12 assigned tests, including four
  inline ordering cases through K. The launch and external Cargo
  cases still use Rust. Their K results come from the fixture replay.
  The exact-macos dependent passed 128 with 77 ignored.
* Build and bench passed. The default verification ran in stages,
  with identical production archives and bindings checked before
  reporting. It failed at integration. The normal checker retains
  both outputs in evidence.json and returns failure.

## Blockers and remaining work

The library reported 423 passed, one failed, 43 ignored and one
filtered. The original Rust module reproduced the same failure in
a separate exact-case run. Both Cargo commands exited 101.

    ratchets::tests::a_proxy_far_above_earlier_readings_passes_and_remains_in_the_result
    Swift has 23066 lines, ceiling 23000; reduce its source

The library test at lib_tests.rs line 123 targets PID 1 with SIGTERM.
The process fence required excluding it. The other groups' external
suites were outside this run. Rung 3 remains open. A complete launch
replay requires publication, pre-compilation validation and the Swift
and window hook implementations. No shared type changes requested.
The process-global nonce stays a host atomic behind operation 28.
See the lane BLOCKERS.md for the compiler probe and friction.

The aggregate npm run check exceeded 60 seconds. All four components
passed separately, including 22 cap tests and 2,171 LLP references.
The timeout output is in research.md. The lane forbids reviewers.
Astra 6.3, Fable and Neon seats remain open.

Keep optimized Rust. Median K/Rust across eleven pairs was 3.46 for
parse, 2.87 for map and 3.31 combined (95% interval 3.23–3.49).
Combined peak process RSS medians were 2,883,584 bytes for K and
2,850,816 for Rust. No full Swift-link timing. See research.md for
the measurements, misses and work to profile after integration.
