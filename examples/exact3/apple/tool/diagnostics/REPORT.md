# Apple tool diagnostics

All six assigned files reached rung 2 at Exact3 fa6a2bcc, Laser
9d7587d8 and rustc 1.100.1 on macOS. The library's Swift limit fails
with and without the adapter, so no row has rung 3.

| Highest rung | Files | Rust lines |
| --- | ---: | ---: |
| 0 | 0 | 0 |
| 1 | 0 | 0 |
| 2 | 6 | 1,229 |
| 3 | 0 | 0 |
| 4 | 0 | 0 |

The three complete source rows account for 750 lines. K owns failure
construction and rendering, command parsing, dispatch, receipt and
output ordering, process and file requests, artifact metadata, raw
simulator JSON and diagnostic validation. Rust lends public values,
executes the requested OS operations and calls other groups' product
owners. The three replayed test rows account for 479 lines. The
original test files matched the pin byte for byte in both workspaces.

## Differential checks

* The cold release build succeeded with an absent Rust tree. Lean
  approved 1,831 of 2,778 sites. The 131-source graph with controls,
  symbols and selection built with 4,996 of 7,815 approved. All
  residual checks remain active. All 13 vendored files matched.
* The native optimized, sanitizer and Pilot builds passed 864
  diagnostics assertions, including 240 original vectors, 382 raw
  JSON cases and four typed field comparisons. The six additional
  selection plans passed the same three arms. A changed selection
  decision failed three plans.
* All nine million generated comparisons matched. The nine categories
  were raw decoding, field transfer, app parsing, command errors,
  dispatch, terminal output, lossy UTF-8 and compiler Display and Debug.
* The targeted controls caught 29 original faults and eight format
  or schema changes. The scalar survey samples 12 changes per
  handwritten file. See research.md for past survivors and timeouts.
* The eight paired classification samples each covered 1,048,576
  calls. Rust took 0.840 ms and K took 1.264 ms at the median.
  Combined peak RSS was 4,915,200 bytes. See oracle/pairs.csv.

## Integrated checks

The nine assigned library tests and four binary tests passed. The
label test ran separately against the joined providers with six
successful calls each to request, stamp and refusal output. All 19
binding bypasses broke the probe. CLI stdout, stderr and exit code
matched on 33 cases with fixed argv[0] and normalized elapsed digits.

The complete exact-macos dependent passed 128 tests across 14 suites
with 77 ignored. The exact-session-ios pool and exchange subset
passed 26. A prior unfiltered iOS library attempt passed 43, failed
two and ignored 38. The shorter scratch path resolved SUN_LEN. The
other failure was E0463 for the missing aarch64-apple-ios-sim standard
library. No toolchain installation was attempted.

## Blockers and limits

The full Apple library passed 424 tests, failed one and ignored 43.
These counts include the nine selected library tests. The failing
test was ratchets::tests::a_proxy_far_above_earlier_readings_passes_and_remains_in_the_result.
The isolated unmodified Rust control and K overlay both exited 101
and reported the same finding.

    Swift has 23066 lines, ceiling 23000; reduce its source

All 98 top-level Swift files matched the pin in both scratch trees.
The Swift source and the ratchet belong to other groups. Rerun the
integrated check after the upstream source meets its ceiling.

The host cannot exercise Windows build-host enforcement or the live
simulator tests. The three Windows prebuild inputs reached K dispatch.
The refusal tests checked the TERM arguments and probed permission and
existence with signal zero. No successful live TERM is claimed.
