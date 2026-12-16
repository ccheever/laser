# Apple tool native packages

Keep shipping Rust. The scoped port covers 12 files at Exact3 fa6a2bcc
on Laser 3214567e. The shared build and simulator work below still
prevent crate-wide rung 3. The lane brief excludes independent review.

| Highest rung | Files | Rust lines |
| --- | ---: | ---: |
| 2 | 10 | 3,242 |
| 1 | 2 | 850 |
| 0, 3 or 4 | 0 | 0 |
| Total | 12 | 4,092 |

[Coverage](coverage.csv) counts whole files, including remaining Rust.
Five complete sources account for 1,097 lines. Three replayed test
files account for 727. Four partial files account for 2,268.

## Rows raised

* **native_views.rs** (326 lines) is complete at rung 2. K builds
  the Swift source root, orders discovery, requests the iOS resolver
  and decides admission or forwards the resolver failure. The host
  executes filesystem requests. The resolver belongs to local.rs.
* **reuse.rs** (239) is complete at rung 2. K orders compiler probes,
  cache selection, SDK path publication, interface staging and clock
  and host compilation. The host supplies std::fs, swift_module_cache,
  xcrun and run_swift. See [the five Swift tests](swift-steer.json).
* **tests/native_views/fixture.rs** (364) is replayed at rung 2.
  The helpers remain original Rust. Their inputs now exercise K
  provider selection, routes, registration and pump output on both
  platforms, plus two signed bundle probes using the original verifier.
  The comparison includes six helper plans and six other caller inputs.
  See [fixture-inputs.json](fixture-inputs.json).

## Four remaining files

The lane BLOCKERS.md names each dependency and gives the size of the
affected file. [The examples](repro/proof.json) pass on this compiler.
They show missing shared inputs or services. The compiler accepted all
three examples. See [the lead requests](NOTES.md).

* **local.rs** (1,017) needs a live plan and provider loan with validated
  grants and release receipts. K now owns provider rows, target conflicts,
  sources and ordered compile requests. Rust still loads schemas, checks
  commands and handles access, release and receipt data. The lead owns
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

## Verification

The pre-edit [full check](steer-baseline.json) on 3214567e passed
364 cases per target and 146 linked tests. It rejected 38 deliberate faults.
The [new full check](evidence.json) regenerated all counts. The four
vendored base files match snapshot 007 byte for byte.

| Lean build | Approved | Residual |
| --- | ---: | ---: |
| Packages release | 1,527 | 925 |
| Packages and symbols | 2,069 | 1,220 |
| Wasm tests | 9,793 | 992 |

* Each of optimized native, ASan with UBSan, Pilot and Wasm passed 718
  comparisons and 12 private tests. Version 2 reports require the exact
  test file and case names. All 49 deliberate faults failed named tests.
* Eleven million generated cases matched the pinned Rust computations.
  Five million checked compiler jobs. Discovery, admission, providers,
  staging, SDK storage and SwiftPM each contributed one million. Host
  effects are recorded with controlled responses. These are generated
  cases, including repeated inputs. No new operation takes a float.
* [Mutation samples](oracle/steer-mutations.json) on 3214567e rejected
  23 of 24 changes across six new files. One change affects an unused
  phase-zero parameter. Earlier samples exposed missing prefix, mode,
  dependency and UTF-8 cases. The corrected suites rejected those faults.
  The 18 unchanged files retain the 335a4d45 sample of 71 refusals, two
  equivalent changes and two timeouts in 75 attempts. The writer and
  schema timeouts earn no credit. See [research.md](research.md).
* The first return audit failed despite 146 linked passes. It observed
  33 returns and missed local_views and pump. See provider-initial.json
  and provider-audit-failure.txt. The new fixture recorder exercises both.
  The final audit preserved eight test sources or modules, checked 29
  forwarding names and observed 36 distinct successful ABI returns,
  covering all 36 required names. The installed source digests rejected
  46 skipped call sites and 9 original Rust body substitutions.
* The linked run passed 147 cases. These include 16 original tool tests
  (8 unit, 5 Swift, 2 views, 1 input link), three probes and 128 active
  exact-macos tests. The dependent ignored 77. The 12 fixture plan
  outputs matched the reference byte for byte. Supplemental runs below
  overlap and do not increase this total.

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

## Shared checks and cost

* The [unmodified lead join](joined-steer.json) at 03cc742837 built
  389 sources from 12 groups on native and Wasm with 14,299 approvals
  and 8,075 residual sites each. Five Wasm calls passed with 656 exports.
  The [six-group subset](joined-steer-subset.json) built 274 sources.
  The previous duplicate declaration and missing base_toml_get failures
  remain in joined-failure.json and joined-latest-failure.json.
* The repository gate timed out at 60.09 seconds during caps tests.
  All four components passed separately. The scan covered seven budget
  categories, 22 cap tests, issue format and 2,305 references in
  337 LLP documents across 60,921 files. See [gate-steer.json](gate-steer.json)
  and the earlier attempts in gate.json.
* The [SDK graph](sdk-baseline.json) took 2.92, 5.95 and 7.92 times
  shipping Rust for 3, 12 and 48 inputs. At 48 inputs the 95% interval
  was 7.82–14.09. K retained 1,868 allocator bytes against 7,136 for
  Rust. Peak requests reached 7,433 and 7,136 respectively. These
  exclude the input paths and any private runtime allocations.
* The [pump writer](baseline.json) took 2.39 times reserved Rust
  (95% interval 2.09–2.86) and 1.10 times shipping Rust (0.78–1.19).
  Peak output capacities were 2,048, 2,048 and 2,422 bytes for K,
  reserved Rust and shipping Rust. Both section benchmarks used 17
  paired batches. Integrated timing and peak memory remain unmeasured.
  Neither benchmark establishes parity.
