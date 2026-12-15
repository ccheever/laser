# Apple tool diagnostics

All six assigned files reached rung 2 at Exact3 fa6a2bcc, Laser
91ed8193 and rustc 1.100.1 on macOS. The library and six integration targets
fail on the original Rust code and on the K overlay. Rung 3 remains blocked.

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
  approved 1,831 of 2,778 sites. The 149-source graph with controls,
  symbols and selection built with 5,562 of 8,866 approved. All
  residual checks remain active. All 13 vendored files matched.
* The native optimized, sanitizer and Pilot builds passed 864
  diagnostics assertions, including 240 original vectors, 382 raw
  JSON cases and four typed field comparisons. Wasm passed the same
  864 checks with 3,953 of 5,310 sites approved. The six additional
  selection plans passed the same three arms. A changed selection
  decision failed three plans.
* All nine million generated comparisons matched. The nine categories
  were raw decoding, field transfer, app parsing, command errors,
  dispatch, terminal output, lossy UTF-8 and compiler Display and Debug.
* The targeted controls caught 29 original faults and eight format
  or schema changes. The scalar survey rejected 180 of 180 sampled
  faults across 15 implementation files, with no timeouts. See
  research.md for past survivors.
* The eight paired classification samples each covered 1,048,576
  calls. Rust took 0.873 ms and K took 1.157 ms at the median.
  Combined peak RSS was 4,915,200 bytes. See oracle/pairs.csv.
* The repository check passed the budgets, 22 cap tests, issue format
  and validation of 2,030 references.

## Integrated checks

The nine assigned library tests and four binary tests passed. The
label test ran separately against the joined providers with six
successful calls each to request, presentation, stamp and refusal output. All 19
binding bypasses broke the probe. CLI stdout, stderr and exit code
matched on 33 cases with fixed argv[0] and normalized elapsed digits.

The complete exact-macos dependent passed 128 tests across 14 suites
with 77 ignored. The exact-session-ios pool and exchange subset
passed 26. A prior unfiltered iOS library attempt passed 43, failed
two and ignored 38. The shorter scratch path resolved SUN_LEN. The
other failure was E0463 for the missing aarch64-apple-ios-sim standard
library. No toolchain installation was attempted.

The 66 Cargo integration targets passed 217 tests, failed six and
ignored 290. The six failing targets ran again with the original Rust
production modules. Those six targets each gave identical outcomes
in both runs, totaling 17 passes, six failures and 71 ignored. The
messages matched after removing scratch prefixes. The counts exclude
nested re-executions. See integration.json and baseline.json.

The additional Cargo run started under Laser 9d7587d8. The new
compiler and cold build produced the same archive and bindings
byte for byte. Their SHA-256 digests are in both integration.json
and evidence.json. The primary checker reran under 91ed8193.

## Blockers and limits

The full Apple library passed 424 tests, failed one and ignored 43.
These counts include the nine selected library tests. The failing
test was ratchets::tests::a_proxy_far_above_earlier_readings_passes_and_remains_in_the_result.
The isolated unmodified Rust control and K overlay both exited 101
and reported the same finding. The default checker wrote evidence.json
and exited 1. Both additional Cargo commands wrote their results and
also exited 1.

    Swift has 23066 lines, ceiling 23000; reduce its source

All 98 top-level Swift files matched the pin in both scratch trees.
The Swift source and the ratchet belong to other groups. Rerun the
integrated check after the upstream source meets its ceiling.

The six other failures are outside diagnostics.

| Cargo target | Failure on the pin and overlay |
| --- | --- |
| compile_products | The Caltrain assertion expects older advice. The build suggests bundling app.ibc. |
| list | Reports.swift no longer has the row-recycle fixture's header and offset line. |
| origin_startup | The fixture cannot find its expected DispatchQueue deadline statement. |
| row_raster_host_sim, row_raster_link | Swift cannot resolve bindLinkMenu in ApplierApply.swift at line 751. |
| vectors | The SVG fixture hook expected one matching view and found zero. |

The macOS host cannot test Windows build-host enforcement. The
ignored qualification requires a live simulator. The three Windows prebuild inputs reached K dispatch.
The refusal tests checked the TERM arguments and probed permission and
existence with signal zero. No successful live TERM is claimed.
