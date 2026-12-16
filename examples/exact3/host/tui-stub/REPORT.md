# exact-tui-stub lead report

The port remains partial at rung 2. The seven assignments cover all
19 Rust files exactly once at compiler pin 3214567e and Exact3 pin
fa6a2bcc.

The lead's reload and surface controllers reached rung 2. Serve is
partial. The surface lane owns surface/ at the 2eb275736a merge.
Its own adapter reports two partial rows. The independent lead
adapter in controllers/ reports the two complete rows in the aggregate.
Both adapters are exercised, with each Rust path counted once. Kernel, build, worker and driver remain open for staffing.
The names and layout of every record in types.lsrk are unchanged.

| Highest rung | Files | Rust lines | Status |
| --- | ---: | ---: | --- |
| 0 | 4 | 2,679 | Four integration test files untouched |
| 1 only | 0 | 0 | |
| 2 complete | 6 | 2,659 | lib.rs, reload.rs, wake.rs, surface_js.rs, wire.rs and serve_js/helpers.rs |
| 2 partial | 9 | 8,751 | K decisions or state with remaining Rust work |
| 3 | 0 | 0 | No dependent crate |
| 4 | 0 | 0 | |
| Total | 19 | 14,089 | |

## Shared interfaces

SEAMS.tsv lists 63 interfaces. Twenty-one have consumers in the integrated
port. The other 42 are published and tested. No shared type is missing.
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
| SurfaceJsContext | 2,221 | Session publication, generation and root indices |
| SurfaceListener | 2,221 | Named callback request, captured event length and cursor |
| SurfaceBytes | 766 | Typed or raw buffer loans copied before JS coercion |
| ValueTraversal | 276 | Per-value schema and child cursor with failure cleanup |
| LatestBinarySlot | 2,266 | Presence, charged length and wake on first publish |
| WsOutbound | 2,266 | Select text, binary, close code or drop before charging and enqueueing |
| ActiveServer | 1,395 | Select server IDs and generations before detachment |
| ActiveSocket | 1,395 | Release sockets with optional close before stopping the listener |
| PendingRequest | 1,395 | Cancel pending requests belonging to a stopped server |
| RootFrame | 6,323 | Registry callback and wire traversal root scopes |
| WakeCallback | 4,422 | Registry wake request for the installed target |
| PropertyRequest | 3,975 | Registry fields and wire coercion requests |
| CapturedLogs | 3,511 | Registry diagnostic entry before host append |
| SourceSignature | 1,731 | Per-transaction Plan signature rows |
| BudgetGuard | 871 | Reserve, retry and release bytes against the listener limit |

Waiting sets overlap. The original source lengths remain fixed in
SEAMS.tsv. Each source file is counted once. All four open groups
have directories, partial ports and independent checks.

## Joined build

The coordinator merged the production command in b69541768e.
A clean clone of origin/port/exact3 at 2eb275736a passed the actual
fleet command with an empty cache. It built the native and Wasm
artifacts in 14.565 seconds. After merging this tip and the WebSocket
work, the same test passed in 17.309 seconds. Both runs logged
only the two Lean release builds. The harness rejected any Rust,
Cargo or test invocation.

The merged lane has 139 distinct production sources with 679
top-level functions, 230 records, 11 sums and two owners. The Plan
formatter supplies num_text to both adapters. The separate surface K
check passed 35 scalar and 14 storage cases per arm and verified 26
providers. Its independent historical mutation check still fails for
four records. See Failures and corrections below.

The integration revisions 31a620780c and 9103dc16d5 have the same TUI
tree. Both exited 2 on `./check.sh build` before the fix. Commit c566ee6d12
adds the command directly on 31a620780c. The full lane includes this
commit. Empty-cache times include both Lean release builds.

| Clean checkout | Seconds | Lean per target | ABI exports | TUI exports |
| --- | ---: | ---: | ---: | ---: |
| 9103dc16d5 with just the two-file patch | 22.470 | 2,365 / 3,345 | 130 | 72 |
| 31a620780c with c566ee6d12 | 23.745 | 2,365 / 3,345 | 130 | 72 |
| Full lane at 94dde041bd | 22.658 | 2,616 / 3,636 | 154 | 89 |
| Unmodified integration at 2eb275736a | 14.565 | 2,660 / 3,687 | 157 | 92 |
| Merged lane at f2c39229a4 | 17.309 | 2,662 / 3,689 | 158 | 93 |

Only the two release builds ran. The earlier driver accepted an
incomplete graph after a group and a catalog row were removed.
The current driver reports both files. Each current checkout rejected
all 143 individual source omissions and all 62 manifest omissions. Each target also
rejected six simulated compiler failures. The full lane now invokes `./check.sh build` from both the
default check and `record` before running Rust. All four entry points
(default, check, record and build) rejected an unlisted production
file and all 12 simulated compiler errors. See research.md for the
inputs and results.

### Earlier build at aa4e82d684f

Commit c82460b8af adds `./check.sh build`. A clean integration clone
fast-forwarded locally to that commit built the native archive and
wasm32 module in 13.026 seconds with an empty cache. Lean approved
2,348 of 3,247 sites on each target, leaving 899 runtime checks.
All 149 declared ABI exports, including the 84 TUI operations, were
present in both outputs. The build includes published shared modules
which the runtime archive does not yet consume.

The two build files alone also worked on aa4e82d684f in 9.526 seconds.
A command log recorded two release builds with Lean and no tests or Rust
commands. Deliberate native and Wasm compiler failures both propagated.
At 04:32 UTC on December 16 the integration branch still pointed to
aa4e82d684f. Its original command printed usage and exited 2. A clean
clone of that revision with only the build patch passed in 18.167 seconds.
A second clean clone with the full lane merged locally passed in 19.390
seconds. Each produced the same archive and Wasm bytes as its earlier
run. Those results describe the earlier snapshot.

## Verification

The full `./check.sh` passed in 8 minutes 23 seconds in scratch. The table counts each distinct K suite
once. Repeated focused checks, individual sibling checks and the 20
original record round trips are excluded. Generated comparisons are
per operation. The eight feature vectors compare generated declarations
with rustc projections of the original facade. Several operations use the same generated input.

| Suite | Tests per arm | Rust vector assertions | Generated comparisons | Explicit faults caught |
| --- | ---: | ---: | ---: | ---: |
| Reload and surface | 85 | 941 | 9,000,000 | 55 |
| Serve | 12 | 210 | 3,000,000 | 5 |
| Kernel | 27 | 829 | 0 | 6 |
| Build | 6 | 162 | 4,000,000 | 5 |
| Worker | 6 | 144 | 0 | 5 |
| Driver | 10 | 352 | 4,000,000 | 6 |
| Joined shared rows, helpers and received payloads | 78 | 0 | 3,000,000 | 0 |
| Reload controllers and facade | 33 | 8 | 0 | 0 |
| Surface and wire controllers | 22 | 0 | 0 | 0 |
| Serve queue, profiles, retirement and WebSocket output | 10 | 29 | 0 | 0 |
| Registry, transport and messages | 14 | 0 | 0 | 0 |
| Total | 303 | 2,675 | 23,000,000 | 82 |

Tests passed on native O3, native ASan/UBSan, Pilot and wasm32 under
Node. The linked helper probe matched 88 VM observations and 12,378
queue observations. The in-memory net probe compared 540 shutdown
observations, 32 admission results and 30 WebSocket outcomes. The generated checks
cover a million policies, a million bundles and a million kernel
payloads. The net library compiled offline. No TCP
test ran. Both the unmodified and adapted packages passed the same
15 default Rust tests. They reached 63 of the 93 K exports in the
adapted package. Combined probes reached all 93. The original harvest
matched 689 assertions. Early-return controls were rejected for every
export. The 77 result substitutions covered 76 distinct bindings.
Both the VM and helper probes replaced tui_surface_mount. This covers
six complete files and the IPC and serve operations described above. For reload.rs the comparison covers all 28 exports before and
after the call.
All 32 surface and wire exports also rejected both changes. Live tests
compare exact diagnostics, nested paths and root counts. The listener
test retires one generation while retaining another for the same key.
The module declaration probe runs at build time on constant feature
sets. The live VM trace includes callback throws, detachment before
reentry, duplicate settlement and listener removal.

The replay archive had 1,416 approvals and 596 residual checks.
The joined runtime archive had 2,518 approvals and 997 residual checks. All
29 root vendor files matched the providers, including base snapshot 007.
The joined build tests every sibling. Separate sibling runs verify
the original contracts by compiler, host, input and sample hashes and
repeat the individual checks when those inputs change. See
evidence.json, the group evidence files, shared/contracts.json and
the shared samples.

All 62 cumulative import graphs passed on the three K arms and Wasm.
The final graph had 70 tests. The policy uses the same text layout.
Its six helper tests and the two received payload tests bring the
shared count to 78. The 33 reload, 22 surface, ten serve and 14 storage
cases bring the combined run to 157. Recomputing the
source digests and case counts matched every entry in shared/prefixes.json.

The repository check passed all 22 budget tests. Its LLP scan found
zero errors and zero unchecked references. An independent tally of
19 controller implementations matched their mutation ledgers. Each
manifest binds the K source, test, imported siblings, dependencies,
runner and verdicts to the compiler pin. The 82 explicit faults have
separate inputs and failed test commands in the root and group evidence.
Changing the dependencies, tests, pin, shared source, exit status or
trial count invalidated reuse in an independent serve probe.

The lead’s update 7 controller samples refused 739 of 740 changes. This includes
all 320 surface samples, all 160 serve samples and 259 of 260 reload
samples. Only outbound needed a new sweep in this round. Every
final serve fault was refused by the fixed K stage. The lead’s kmutate commands
use --fast with at most 40 faults and two jobs. The final run replayed nine explicit
faults in the two updated surface files and reused the other 73
after checking the inputs. See research.md for the script changes
outside the replay paths and the exact hash comparison. The one equivalent change concerns
dispatch action 10. Both continuations return zero for every input.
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

Surface used nine triples of 20,000 operations. Each child started a
fresh VM. All checksums and retained root counts agreed. Times are
medians in milliseconds. Each range compares paired samples against
the first Rust run. RSS is median peak bytes in the same arm order.

| Workload | Rust | Rust repeat | K | K/Rust medians | K/Rust range | Repeat/Rust range | Peak RSS |
| --- | ---: | ---: | ---: | ---: | --- | --- | --- |
| resize | 26.527 | 29.013 | 46.039 | 1.74 | 0.83 to 5.65 | 0.49 to 2.20 | 22,806,528 / 22,806,528 / 22,806,528 |
| wire | 127.816 | 172.043 | 165.002 | 1.29 | 0.30 to 2.02 | 0.73 to 1.57 | 22,806,528 / 22,806,528 / 22,806,528 |

The measurements include VM work and API crossings. Shared-host
scheduling produced wide ranges even between Rust runs. Treat the
higher K medians as observations on this host. Process RSS includes
initialization and cannot isolate per-call allocation. Raw samples are
in controllers/bench.csv. The group’s signature timing is in surface/bench.csv.

A single-threaded queue benchmark used nine rotated triples of
198,048 observations, including moves, locks, atomics and the checksum.
Median times were 8.375 ms for stock Rust, 8.377 ms for repeat Rust
and 12.323 ms for K. The K median was 47.1% higher. Each child
reported 12,582,912 bytes peak RSS and checksum 2556416837562080000.
The work excludes TCP and contention. See serve/bench.csv.

The WebSocket producer trace used nine rotated triples of 30,000
calls. The Rust, repeat and K medians were 15.454, 15.741 and
16.107 ms. The interval for paired K/Rust ratios was 0.902 to
1.279. The speed comparison is inconclusive. Peak process RSS was
23,592,960 bytes throughout. See serve/outbound-bench.csv.

## Blockers

See BLOCKERS.md for the source operations, minimal probes and observed
diagnostics. Ibex, the terminal store and OS primitives remain host
services. VM allocation exhaustion, arbitrary reentry and values larger
than one u32 slice have no exhaustive differential coverage.

* Serve still needs net event dispatch, VM registration, deferred
  upgrades and a Tokio/HTTP transport provider. Two net tests require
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

The independent surface verifier reports `stale sweep inputs` for
signature, session, conversion and properties. Their K inputs match.
Their recorded launcher digests match the old function at 594a51c4b7.
The merged parent uses a new fast runner. The group owns the verifier
and needs to retain the historical runner as data. See LEAD-NOTES.md.
The parent runs the scalar replay, storage tests and live comparisons.
It excludes those four historical samples from its controller counts.
The unapplied surface patch in the lane root passed a focused check
of all nine records in scratch and rejected all three changed inputs.

The first outbound sweep reported `32 refused, 0 timed out, 4 SURVIVED`.
A direct check now observes the row's owner, token and both loan slots.
All 40 final faults failed on the fixed K replay.

The first wire check after the merge ended with
`AssertionError: ('TUI_SUBSTITUTE', 'tui_args_piece')`.
A long string alone returned zero both times. A list with a second
argument now requires a continuation. The combined comparison checks
the second value, the original text and the VM root count. All six
controls on the three new surface exports failed as intended.

The original fleet invocation printed usage because build was absent.
The first attempt at importing unused shared rows reported LSR0202 and
LSR0203. Joining those providers with public arena helpers failed at
`joined.tui_root_frame_create: Wasm Arena, Pool and Handle values must
stay inside a call`. Keeping the inlined helpers private resolved both
targets. See BLOCKERS.md for the minimal cases.

The independent tally initially reported an assertion failure at
`len(set(...)) == 68`. Deduplicating tui_surface_mount gives 67
binding names across the 68 trials. All controls passed.

The first queue sample reported two survivors and retirement reported
three. Simplified checks, exact capacity and inspection of all complete
output pairs caught the differing cases. One scratch probe lacked
TUI_CALLS and failed with `called Option::unwrap() on a None value`.
The repeated run with the call directory passed. See serve/research.md.

After integration added NumAction, the first check stopped at
`AssertionError: vendor/num/records.lsrk`. Copying the provider file
unchanged restored equality. Three mutations survived the initial
listener allocation check. The test now independently bounds the arena
and retries with exact capacity. The initial Debug sample missed short
output and malformed child ranges. The corrected sample rejected all
40 changes. A private control pointed at a preceding binary and counted
46 of 48 trials. Repeating against the new executable reached all 48.
See controllers/research.md for these probes and the earlier compile fixes.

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
