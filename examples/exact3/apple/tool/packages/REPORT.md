# Apple tool native packages

Keep shipping Rust. The scoped port covers 12 files at Exact3 fa6a2bcc
on Laser 3214567e. Resolver, publication and simulator dependencies
still prevent crate-wide rung 3. See [the audit response](AUDIT-RESPONSE.md) for F1 through F5.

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

* **local.rs** (1,017) needs live extension, node and binding resolution,
  grants, provider loading and release receipts. K owns the package column projection, provider rows,
  target and subscription checks, ordered maps and command preparation. Rust
  still loads schemas, checks commands and handles access, release and receipt data. See the [resolver request](NOTES.md) for the missing inputs. See [resolve.lsrk](repro/resolve.lsrk).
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

## Shared loans

No row changed status. The native_views.rs and reuse.rs rows remain
complete at rung 2. The three partial production files still need the
services listed above. The 19 published entries now feed K decisions through
the group order. No shared file was modified. The five row commits in
descending line order are a6bd21200d, 4cfde3afe3, 36c7383343, 79db9695d2
and de3006ea8b. [The interface table](README.md) lists the owners.

## Checks on the combined package implementation

The [full run](evidence.json) used Xcode and offline Cargo on macOS arm64. Both Rust harvest probes passed. The four replay
arms each passed 984 recorded cases and 25 private checks.
The arms were optimized native, native ASan with UBSan, Pilot and Wasm. All 69 deliberate faults failed named cases. The generated
comparison covered 16 million cases and [the linked route probe](route-probe.json)
compared another million map sets. The 12 plans matched byte for byte.

| Target | Passed | Ignored |
| --- | ---: | ---: |
| Native view library | 12 | 5 |
| Swift registrations and host tests | 5 | 0 |
| Native view integration | 2 | 9 |
| Native input links | 1 | 1 |
| exact-macos dependent | 128 | 77 |

The five stages passed 148 tests. The five ignored library cases ran
separately in the Swift stage. The harvest probes are counted separately.
The [source audit](adapter-audit.json) preserved eight test files or
sections and checked 33 named calls. All 40 required ABI returns were
observed. All 40 normal controls passed and all 40 variants replacing
the binding result failed. Six byte changes reached host assertions.
The source pins rejected 50 skipped-call edits and 9 original body replacements.
The [audit response](AUDIT-RESPONSE.md) and [prior run](audit-evidence.json)
record the earlier F1 through F5 evidence.

[The new sweeps](oracle/seam-samples/README.md) covered just the eight
edited implementation files. Of 40 sampled changes, 36 failed and none
timed out. The remaining four were reproduced and rejected by new cases.
The current manifest retains older samples for unchanged files. The
first full run loaded the provider cases before the two short-buffer
assertions were added and failed to reject a case writer mutation.
The successful rerun includes both assertions. Initial compiler and sweep
diagnostics appear in [the check log](gate-seams.json).

| Build | Lean approvals | Residual sites |
| --- | ---: | ---: |
| Package release | 1,887 | 1,225 |
| Linked package and symbols | 2,429 | 1,520 |
| Wasm replay | 13,017 | 1,317 |
| Full native and Wasm join, each | 16,884 | 9,731 |

The release with both Rust tree variables unset matched the package
source digest and counts. The [lead join](joined-seams.json) at 31a620780c
built all 503 files from 14 groups on both targets. It made five Wasm
smoke calls. The [six-group build](joined-seams-subset.json) also passed.
The earlier duplicate declarations in [the old join](joined-audit.json)
are resolved.

The repository command [npm run check](gate-seams.json) exceeded its
60-second budget. The individual checks passed seven budget categories,
22 cap tests, issue format and 2,475 references across 337 LLP documents.

## Costs and decision

Keep Rust in production. The [paired measurements](research.md#published-package-loans-on-3214567e)
include memory accounting and uncertainty. At 48 providers the median
[map publication](map-baseline.json) time was 7.19× (6.54–8.04)
relative to Rust. For 48 [SDK insertions](sdk-baseline.json) the ratio
was 17.89× (16.24–20.50). The [pump](baseline.json) and
[view and directory costs](costs.json) also leave parity unresolved.
Host allocation counts exclude private native allocations. End-to-end
latency and peak process memory remain unmeasured.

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
