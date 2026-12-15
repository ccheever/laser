# exact-tui-stub lead report

The port remains partial at rung 2. At compiler pin 335a4d45 and
Exact3 pin fa6a2bcc the seven group tables account for 19 paths once.
The lead owns all seven groups. The original types.lsrk and the
publication order of its fields are unchanged.

| Highest rung | Files | Rust lines | Status |
| --- | ---: | ---: | --- |
| 0 | 5 | 2,708 | lib.rs and four integration test files untouched |
| 1 only | 0 | 0 | |
| 2 complete | 2 | 298 | wake.rs and serve_js/helpers.rs |
| 2 partial | 12 | 11,083 | K decisions or state with remaining Rust work |
| 3 | 0 | 0 | No dependent crate |
| 4 | 0 | 0 | |
| Total | 19 | 14,089 | |

## Shared interfaces

SEAMS.tsv lists 63 interfaces. Three have consumers in the integrated
port. The other 60 are published and tested. There are no open entries.
The counts include 23 payloads, 13 maps, 10 storage owners, 10 objects
and 7 callbacks. See EXPORTS.md for the stable API, LEAD-NOTES.md for
each group's imports and NEEDS.md for other crates' types.

| Adopted seam | Lines originally waiting | Consumer and coverage change |
| --- | ---: | --- |
| OwnedText | 11,331 | Typed byte spans for policy and payloads |
| SecurityPolicy | 2,514 | Host and origin rows, admission and VM effect control complete serve_js/helpers.rs with OwnedText |
| ArtifactBytes | 7,775 | Received bundles and kernel overrides in ipc.rs. Header codecs and I/O still pending |

The inventory ranks overlapping waiting sets at the start of this
pass. Exactly one additional file, serve_js/helpers.rs at 248 lines,
moved from partial to complete. wake.rs already held 50 complete
lines. The other rows expose storage and callback selection for
future use. None received credit for its Rust consumer's full size.

## Verification

The full ./check.sh passed. The table counts each distinct K suite
once. Repeated focused checks, individual sibling checks and the 20
original record round trips are excluded. Generated comparisons are
per operation. Several operations use the same generated input.

| Suite | Tests per arm | Rust vector assertions | Generated comparisons | Explicit faults caught |
| --- | ---: | ---: | ---: | ---: |
| Reload and surface | 78 | 941 | 8,000,000 | 55 |
| Serve | 12 | 210 | 3,000,000 | 5 |
| Kernel | 27 | 829 | 0 | 6 |
| Build | 6 | 162 | 4,000,000 | 5 |
| Worker | 6 | 144 | 0 | 5 |
| Driver | 10 | 352 | 4,000,000 | 6 |
| Joined shared rows, helpers and received payloads | 78 | 0 | 3,000,000 | 0 |
| Total | 217 | 2,638 | 22,000,000 | 82 |

Tests passed on native O3, native ASan/UBSan, Pilot and wasm32 under
Node. The linked helper probe also matched 88 VM observations. The
new generated checks cover a million policies, a million bundles and
a million kernel payloads. The net library compiled offline. No TCP
test ran. Both the unmodified and adapted packages passed the same
15 default Rust tests. They reached 41 of the 57 K exports in the
adapted package. Combined probes reached all 57. The original harvest
matched 689 assertions. Early-return controls were rejected for every
export. Substitution after K returned also failed for ten bindings,
covering the two complete files and the new IPC payload path.

The compiler verified the two release archives with RUST_TREE unset.
Reload and surface had 1,277 Lean approvals and 503 residual checks.
The joined archive had 1,517 approvals and 587 residual checks. All
22 vendor files matched the providers, including base snapshot 006.
The root run rebuilt the sibling contracts after the incremental
checks recorded for each publication. See evidence.json, the group
evidence files, shared/contracts.json and the shared samples.

All 62 cumulative import graphs passed on the three K arms and Wasm.
The final graph had 70 tests. The policy uses the same text layout.
Its six helper tests and the two received payload tests bring the
joined count to 78. Recomputing the source digests and case counts
matched every entry in shared/prefixes.json.

The repository check passed all 22 budget tests. Its LLP scan found
zero errors and zero unchecked references. An independent tally of
the changed files matched all 65 K implementations to their samples.

Only edited K implementations received new mutation sweeps. Of 1,752
new samples, 1,692 failed the valid-input tests, 59 more failed the
separate boundary probe and one policy change was equivalent. See
shared/mutation-survivors.tsv. The earlier pin's samples remain 752
refused out of 760, with eight equivalents. Neither series counted
a timeout as a refusal.

## Timing

The ring benchmark ran nine optimized triples of 200,000 pushes.
Median wall times were 5.127 ms for Rust, 5.378 ms for repeated Rust
and 7.090 ms for K. Each peak RSS was 16,515,072 bytes. Paired K
times were 23.06% to 53.87% higher. See bench.csv.

The receive benchmark in build/bench.csv matched all output checks
and showed a regression. Comparing median times, K took 5.54 times
as long at 64 bytes, 43.03 times at 4 KiB and 67.41 times at 64 KiB.
Every child reported 14,155,776 bytes peak RSS. The benchmark includes
the adapter and byte copies. It excludes JSON and transport. See
build/research.md for workloads and unresolved allocation costs.

## Blockers

See BLOCKERS.md for the source operations, minimal probes and observed
diagnostics. The next integration needs the following providers.

* The module facade requires feature gates and public reexports.
  The compiler rejected the public import in lib.lsrk.
* Reload, surface and wire still depend on Ibex object lifetimes,
  exceptions, recursive conversion, JS dispatch and terminal storage.
* Serve needs the JS and Tokio/HTTP transport. Two net tests require
  TCP, which the lane prohibits. No network test ran.
* The raster actor still needs a VM, rooted external buffers, deadlines
  and a transferable mailbox.
* Build still needs WireHeader and WireDiag codecs, Ibex compilation,
  executable packaging, watched directories, child and socket I/O.
* Worker still needs the Promise and ticket registry, channels,
  concurrency and GC root delivery.
* Driver still needs live swap and rollback effects, embedded payload
  boot, terminal rendering and ownership transfer from the worker.
* Offline Cargo metadata has no package depending on exact-tui-stub.
  A genuine dependent test cannot run at this pin. The mixed package
  also lacks full K implementations of the above operations.

## Failures and corrections

The first shared project reported `[LSR0102] duplicate constant gr_NONE`
and `[LSR1003] aliasing conflict on ends`. The first standalone probe
reported `undefined symbol: laser_tui_policy_has`. Separate scratch
names, distinct input arrays and an explicit archive link resolved
them. The first text, policy and received payload samples left six,
five and one survivors respectively. New bounded storage, empty name
and allocation failure probes caught the differing cases. The final
samples and the contract probe are explained in research.md. A transient
Git index lock interrupted publication. Retrying from the committed
ledger preserved the order and the changes.

The first build integration saw a partially written worker directory
and printed `FileNotFoundError: [Errno 2] No such file or directory:
'oracle/probe.rs'`. An isolated checkout initially lacked
`../../host/terminal/color.lsrk`. Supplying the unchanged provider
and rerunning the committed build and worker snapshots passed. Their
adapted tests reached 34 and 37 exports respectively. The driver
vector generator originally left a trailing blank line. Removing it
and regenerating the vectors resolved the whitespace check.

The first samples missed a zero-byte reservation, a frame consisting
only of its prefix, invalid profile input and equal-deadline identity.
New vectors or private state checks covered these cases. Earlier
archive arguments, syntax, private imports, bounded search, timeouts,
Lean cutpoint failures and Wasm view invalidation are recorded with
their output and fixes in research.md, BLOCKERS.md and the group
studies. One example was `Error: laser_test_tui_args_decode` after
Wasm memory growth. Refreshing the view passed the same binary.
No compiler or vendor source was modified to resolve a failing test.
