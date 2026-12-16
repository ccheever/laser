# exact-tui-stub lead report

The port remains partial at rung 2. At compiler pin 3214567e and
Exact3 pin fa6a2bcc the seven group tables account for 19 paths once.
The lead completed reload. Six existing group directories are open for staffing.
The original types.lsrk and the
publication order of its fields are unchanged.

| Highest rung | Files | Rust lines | Status |
| --- | ---: | ---: | --- |
| 0 | 4 | 2,679 | Four integration test files untouched |
| 1 only | 0 | 0 | |
| 2 complete | 4 | 1,617 | lib.rs, reload.rs, wake.rs and serve_js/helpers.rs |
| 2 partial | 11 | 9,793 | K decisions or state with remaining Rust work |
| 3 | 0 | 0 | No dependent crate |
| 4 | 0 | 0 | |
| Total | 19 | 14,089 | |

## Shared interfaces

SEAMS.tsv lists 63 interfaces. Six have consumers in the integrated
port. The other 57 are published and tested. No shared type is missing.
The counts include 23 payloads, 13 maps, 10 storage owners, 10 objects
and 7 callbacks. See EXPORTS.md for the stable API, LEAD-NOTES.md for
each group's imports and NEEDS.md for other crates' types.

| Adopted seam | Lines originally waiting | Consumer and coverage change |
| --- | ---: | --- |
| OwnedText | 11,331 | Typed byte spans for policy, payloads and retained diagnostics |
| SecurityPolicy | 2,514 | Host and origin rows, admission and VM effect control complete serve_js/helpers.rs with OwnedText |
| ArtifactBytes | 7,775 | Received bundles and kernel overrides in ipc.rs. Header codecs and I/O still pending |
| ReloadDiagnostic | 6,765 | Delivered status retains UTF-8 bytes with K field ranges and optional values |
| ReloadHook | 2,745 | Callback requests after generation detachment |
| TimerHooks | 2,745 | Timer installation requests for an available VM target |

Waiting sets overlap. The original source lengths remain fixed in
SEAMS.tsv. Each source file is counted once. All six
open groups have directories, partial ports and independent checks.
The directory rule leaves no further group eligible for the lead.

## Verification

The full ./check.sh passed. The table counts each distinct K suite
once. Repeated focused checks, individual sibling checks and the 20
original record round trips are excluded. Generated comparisons are
per operation. The eight feature vectors compare generated declarations
with rustc projections of the original facade. Several operations use the same generated input.

| Suite | Tests per arm | Rust vector assertions | Generated comparisons | Explicit faults caught |
| --- | ---: | ---: | ---: | ---: |
| Reload and surface | 78 | 941 | 8,000,000 | 55 |
| Serve | 12 | 210 | 3,000,000 | 5 |
| Kernel | 27 | 829 | 0 | 6 |
| Build | 6 | 162 | 4,000,000 | 5 |
| Worker | 6 | 144 | 0 | 5 |
| Driver | 10 | 352 | 4,000,000 | 6 |
| Joined shared rows, helpers and received payloads | 78 | 0 | 3,000,000 | 0 |
| Reload controllers and facade | 33 | 8 | 0 | 0 |
| Total | 250 | 2,646 | 22,000,000 | 82 |

Tests passed on native O3, native ASan/UBSan, Pilot and wasm32 under
Node. The linked helper probe also matched 88 VM observations. The
new generated checks cover a million policies, a million bundles and
a million kernel payloads. The net library compiled offline. No TCP
test ran. Both the unmodified and adapted packages passed the same
15 default Rust tests. They reached 49 of the 67 K exports in the
adapted package. Combined probes reached all 67. The original harvest
matched 689 assertions. Early-return controls were rejected for every
export. Replacing a successful K answer was detected for 39 bindings,
covering four complete files and the IPC payload path. For reload.rs
the comparison covers all 28 exports, both before and after the call.
The module declaration probe runs at build time on constant feature
sets. The live VM trace includes callback throws, detachment before
reentry, duplicate settlement and listener removal.

The compiler verified the two release archives with RUST_TREE unset.
Reload and surface had 1,313 Lean approvals and 546 residual checks.
The joined archive had 1,667 approvals and 661 residual checks. All
24 vendor files matched the providers, including base snapshot 007.
The root run rebuilt the sibling contracts after the incremental
checks recorded for each publication. See evidence.json, the group
evidence files, shared/contracts.json and the shared samples.

All 62 cumulative import graphs passed on the three K arms and Wasm.
The final graph had 70 tests. The policy uses the same text layout.
Its six helper tests and the two received payload tests bring the
shared count to 78. The 33 new cases bring the combined run to 111. Recomputing the source digests and case counts
matched every entry in shared/prefixes.json.

The repository check passed all 22 budget tests. Its LLP scan found
zero errors and zero unchecked references. An independent tally of
the seven new K implementations matched their mutation ledgers.

On update 7, 259 of 260 sampled changes were refused. At dispatch
action 10 both possible continuations return zero for every input.
See reload/mutation-survivors.tsv. No mutation timed out.

Only edited K implementations received new mutation sweeps. On
update 6, of 1,752 samples, 1,692 failed the valid-input tests, 59 more failed the
separate boundary probe and one policy change was equivalent. See
shared/mutation-survivors.tsv. The earlier pin's samples remain 752
refused out of 760, with eight equivalents. Neither series counted
a timeout as a refusal.

## Timing

The ring benchmark ran nine optimized triples of 200,000 pushes.
Median wall times were 5.049 ms for Rust, 5.259 ms for repeated Rust
and 8.027 ms for K. All arms reported 16,515,072 bytes peak RSS.
The K median was 59.0% higher than the Rust median. All 27 runs
produced checksum 25001850000. See bench.csv.

The update 6 receive benchmark in build/bench.csv matched all output checks
and showed a regression. Comparing median times, K took 5.54 times
as long at 64 bytes, 43.03 times at 4 KiB and 67.41 times at 64 KiB.
Every child reported 14,155,776 bytes peak RSS. The benchmark includes
the adapter and byte copies. It excludes JSON and transport. See
build/research.md for workloads and unresolved allocation costs.

## Blockers

See BLOCKERS.md for the source operations, minimal probes and observed
diagnostics. The next integration needs the following providers.

* Surface and wire still depend on Ibex object lifetimes, exceptions,
  recursive conversion, JS dispatch and terminal storage. The reload
  controller can issue synchronous VM requests. The VM, OS and
  synchronization primitives remain host services.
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

The first retention tests accepted a missing byte reservation failure
and then a missing output length guard. Independent arena limits and
a short destination now reject both. The initial snapshot loop allowed
a consumed field to reappear. Clearing the name after use caught that
mutation. Substitution of zero for the crypto profile had produced the
same trace. An alternate valid tag now changes the trace. All other
new mutation results are recorded in reload. The first boot test
reported LSR0010 until the shift was parenthesized.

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
