# Apple tool native packages

Keep shipping Rust. The scoped port covers 12 files at Exact3 fa6a2bcc
on Laser 3214567e. The shared build and simulator work below still
prevent crate-wide rung 3. See [the audit response](AUDIT-RESPONSE.md) for F1 through F5.

| Highest rung | Files | Rust lines |
| --- | ---: | ---: |
| 2 | 10 | 3,242 |
| 1 | 2 | 850 |
| 0, 3 or 4 | 0 | 0 |
| Total | 12 | 4,092 |

[Coverage](coverage.csv) counts whole files, including remaining Rust.
Five complete sources account for 1,097 lines. Three replayed test
files account for 727. Four partial files account for 2,268.

## Four remaining files

The lane BLOCKERS.md names each dependency and gives the size of the
affected file. [The examples](repro/proof.json) pass on this compiler.
They show missing shared inputs or services. The compiler accepted all
three examples. See [the lead requests](NOTES.md).

* **local.rs** (1,017) needs a live plan and provider loan with validated
  grants and release receipts. K now owns provider rows, target conflicts,
  sources, requested view checks and ordered compile requests. Rust
  still loads schemas, checks commands and handles access, release and receipt data. The lead owns
  the shared types. See [resolve.lsrk](repro/resolve.lsrk).
* **frameworks.rs** (296) needs the resident owner's recursive directory
  copy with canonical containment checks. K stores images, checks the
  dependency order and schedules copying, aliases, cleanup and thinning.
  Rust still inspects the tree, checks aliases and vtool output and
  decodes the plist with serde_json. See [tree.lsrk](repro/tree.lsrk).
* **sdk.rs** (229) needs the same resident::copy_dir operation for
  resources. K now owns the three sorted stores, conflict errors, lock
  decisions, SwiftPM arguments, archive and search paths and destination
  pairs. Rust still checks publication conditions, formats host errors
  and executes filesystem and xcrun requests.
* **tests/native_views.rs** (726) needs an isolated CoreSimulator device
  set. The default Simulator::fresh_named creates state outside the lane.
  Both active tests and the plan comparisons for nine iOS scenarios
  passed. The nine UI cases remain unverified. See
  [simulator.lsrk](repro/simulator.lsrk).

## Verification after the independent audit

[The clean check](evidence.json) ran on macOS arm64 from archived
revision bdc5b216b2 with Xcode and a warm offline Cargo target.
A separate release build with the Rust tree variables unset produced
the same K input digest and Lean counts. The four private base files
match snapshot 007. The seven schema files match the integrated sources.

| Lean build | Approved | Residual |
| --- | ---: | ---: |
| Packages release | 1,666 | 1,042 |
| Packages and symbols | 2,208 | 1,337 |
| Wasm tests | 10,971 | 1,134 |

* The Rust harvest passed both probes. Each replay arm passed 804
  recorded comparisons and 20 private checks. The arms were optimized
  native, native ASan with UBSan, Pilot and Wasm. All 59 deliberate
  mutations failed named cases. These include m7 and m8 and separate
  m10 checks for the two writers.
* Twelve million generated comparisons matched the Rust reference.
  Five million covered compiler jobs. Seven million covered discovery,
  admission, provider rows, requested views, staging, SDK storage and
  SwiftPM. [Another million map sets](route-probe.json) were each
  compared for route generation and URL schemes. Counts include repeats.
* The [sampled mutations](oracle/audit-samples.json) on nine files
  yielded 43 refusals and two equivalent changes. Earlier runs are
  archived by pin. The historical timeouts earn no credit.
* The audit checked 8 unchanged Rust test sources or sections
  and 32 named forwarding requirements. All 39 required ABI returns
  were observed. All 39 compiled binding bypass variants failed
  their scalar challenges. Six byte challenges reached actual host
  outputs. The source pins rejected 49 call-site edits and
  9 original file replacements. See [scope](AUDIT-RESPONSE.md).
* The linked run passed 148 tests across five stages, including
  12 library tests and probes, 5 Swift tests,
  2 views tests, 1 active input-link test and
  128 exact-macos cases. The dependent ignored 77.
  All 12 paired fixture plan outputs were byte-identical.

## Scaling and remaining costs

The [first rerun](scale-first.json) at 3,000 files took 197.33 ms in K
and 213.97 ms in Rust. The reviewer had measured
1,415,263 ms in K. The final nine-pair comparisons follow. The
machine was shared. See [research.md](research.md) for memory, noise
and the two additional workloads.

| Workload | Size | K ms | Rust ms | Median paired K/Rust (95% interval) |
| --- | ---: | ---: | ---: | ---: |
| discovery | 200 | 10.56 | 86.29 | 0.18× (0.10–0.93) |
| discovery | 1,000 | 70.45 | 86.78 | 0.75× (0.45–1.11) |
| discovery | 3,000 | 146.24 | 177.52 | 0.85× (0.74–1.09) |
| entries | 200 | 1.71 | 1.61 | 1.19× (0.77–2.06) |
| entries | 1,000 | 7.53 | 74.10 | 0.42× (0.09–1.02) |
| entries | 3,000 | 99.66 | 188.28 | 0.55× (0.40–0.93) |

* [The SDK graph](sdk-baseline.json) cost 9.16× (7.64–9.55)
  against Rust at 48 inputs. [The pump writer](baseline.json) cost
  2.50× (2.41–3.06) against reserved Rust and
  1.10× (0.91–1.50) against shipping Rust. Peak output capacities
  were 2,048, 2,048 and 2,422 bytes for K, reserved Rust and shipping
  Rust. [The requested-view check](costs.json) took 5.62 times
  Rust's time for one matching tag and 0.17 times for 48. The
  3,000-file discovery run peaked at 611,781 bytes of host allocator
  requests in K and 611,552 in Rust. End-to-end timing and peak
  memory remain unmeasured.
* The [13-group join](joined-audit.json) at aa4e82d684 failed with
  duplicate decimal declarations from canvas and the vendored engine
  bundle. The [six-group subset](joined-audit-subset.json) built 276
  sources with 10,083 approvals and 6,089 residual sites. The two-group
  archive above runs all the linked package checks. See [NOTES.md](NOTES.md).
* [npm run check](gate-audit.json) reached its 60-second limit.
  The retry passed seven budget categories, 22 cap tests and issue
  format before the deadline expired during reference checking.
  All four components passed separately. The final standalone check
  verified 2,371 references across 337 LLP documents in 66,371 files.

## Supplemental tests with the 335a4d45 archive

* The original device test passed on the nine release products after
  publishing 50 offline archives and launching the same test binary
  in the publisher's shell. Both tests in native_input_links used the
  K live-symbol reader from the symbols group. Their product coverage
  is native only. See [device-published-test.json](device-published-test.json).
  The earlier publisher rejected a changed source list. The two Python
  launchers requested a different catalogue key and exited 101.
* The wider tool library passed 425 cases, including the two probes,
  failed one and ignored 43. One case targets PID 1 and was filtered
  under the process fence. This suite overlaps the scoped run. The
  unchanged assertion in ratchets_tests.rs:119 reported “Swift has
  23066 lines, ceiling 23000; reduce its source” on both the Rust
  reference bodies and linked build. The assertion failed identically
  again on 3214567e. See tool-evidence.json and the ratchet results.
  No budget or Swift file changed.
* Three additional AppKit tests passed with the existing pinned
  TypeScript tools, covering a cold route, provider edits and a release
  worker. The signed PDF application wrote “stale” where “visible”
  was expected at host/macos/tests/ibex.rs:440. The earlier two
  missing-tool failures are in appkit-initial.json. The isolated Rust
  reference passed the same three cases and failed the same PDF
  assertion with the same value. Both runs exited 101. Compare
  [stock-evidence.json](stock-evidence.json) and
  [appkit-evidence.json](appkit-evidence.json).
