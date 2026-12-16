# Apple tool native packages

Keep shipping Rust. This experiment covers 12 assigned files at Exact3
fa6a2bcc. It stops below crate-wide rung 3. The lead owns the shared
build. No reviewers ran in this lane.

| Highest rung | Files | Rust lines |
| --- | ---: | ---: |
| 2 | 10 | 3,242 |
| 1 | 2 | 850 |
| 0, 3 or 4 | 0 | 0 |
| Total | 12 | 4,092 |

Counts describe whole Rust files, including their remaining Rust code.
Three source files are complete (calls, routes, views). Two test files
are replayed (registration_tests and native_input_links). Five sources
and two test files are partial. See [coverage.csv](coverage.csv).

## Verification

The full scoped check passed on Laser 3214567e and 335a4d45.
See [evidence.json](evidence.json) and [evidence-335a.json](evidence-335a.json).
The K source, linked graph and vector hashes matched across runs.

| Lean on 3214567e | Approved | Residual |
| --- | ---: | ---: |
| Packages release | 1,303 | 796 |
| Packages and symbols | 1,845 | 1,091 |
| Wasm test module | 5,880 | 863 |

* All four targets passed 357 Rust comparisons and seven private checks
  apiece. The targets were optimized native, ASan with UBSan, Pilot
  and Wasm. The new runner requires a complete version 2 report with
  exactly the requested path and test names.
* Both runs refused all 38 deliberate faults. The separate
  sample across 18 implementation files has 71 refusals, two equivalent
  changes and two timeouts in 75 attempts. The writer and schema loop
  timeouts earn no credit. See oracle/mutations.tsv, mutation-survivors.tsv
  and [research.md](research.md).
* The adapter audit checked eight unchanged Rust test files or modules
  and 27 forwarding names. Each linked run passed 16 original tool
  tests (8 unit, 5 Swift, 2 native views and 1 input link), two extra
  probes and 128 active exact-macos tests. The dependent ignored 77.
  These 146 passes exclude all supplemental runs below.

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

* The lead's 353-source join lost base_toml_get and related functions
  when it scoped the first reader and removed its identical peer.
  With byte equality asserted and scoping disabled in scratch only,
  native and Wasm built with 13,753 approvals and 7,732 residual sites
  each. Five Wasm smoke calls passed. The unmodified six-group subset
  built 267 sources with 9,596 approvals and 5,754 residual sites.
  [NOTES.md](NOTES.md) describes the proposed shared change. The
  earlier duplicate declarations are in joined-failure.json.
* Four npm run check attempts exceeded the 60-second gate. The
  separate checks passed seven budget categories, 22 caps tests,
  issue format and 2,288 references in 337 LLP documents across
  58,256 files. See gate.json.
* The 3214567e pump writer run used 17 paired samples of 20,000 outputs.
  The K/Rust median ratio was 2.39 against reserved Rust (95% interval
  2.09–2.86) and 1.10 against shipping Rust (0.78–1.19). Peak output
  capacities were 2,048 bytes for K and reserved Rust and 2,422 for
  shipping Rust. These are buffer sizes. Integrated memory and timing
  remain unmeasured. Neither comparison establishes parity.

## What still needs an owner

* native_views.rs enters local::resolve. local.rs needs the live plan
  and schema providers, package files, grants, JSON command and receipt
  validation. The lead asks for a shared provider in ../NEEDS.md.
  The typed projection covers binding generation only.
* sdk.rs needs the SwiftPM job and resource copying. frameworks.rs
  needs plist and load-command inspection, tree checks, staging and
  tool invocation. reuse.rs needs a process and cancellation lifetime
  spanning xcrun and Swift. K already owns the interface read, compare,
  write and close sequence. AtPackages and AtPackageBuild supply
  indices. The shared build still has to own their storage and lend
  the file and process handles. See [README.md](README.md).
* tests/native_views.rs and its fixture still need nine iOS scenarios.
  They write to the shared CoreSimulator device set outside this lane.
  The probes compiled and signed temporary bundles on both platforms
  and ran the unchanged framework verifier. They cannot establish the
  UI assertions. The AppKit PDF assertion is also unresolved.

Resume with the shared build and provider stores, the lead join
correction and isolated simulator access. Keep all failed checks
visible until the unchanged tests pass.
