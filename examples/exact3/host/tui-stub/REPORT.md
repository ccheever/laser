# exact-tui-stub lead report

The port is partial. The lead took all seven groups in dependency
order and kept the frozen types and path partition unchanged. Every
group has a check and evidence. The root table covers reload. The
six other tables live with their groups. Each Rust path appears once.

| Highest rung | Files | Rust lines | Status |
| --- | ---: | ---: | --- |
| 0 | 5 | 2,708 | lib.rs and four integration test files untouched |
| 1 only | 0 | 0 | |
| 2 | 14 | 11,381 | wake.rs complete, 13 source files partial |
| 3 | 0 | 0 | No dependent crate |
| 4 | 0 | 0 | |
| Total | 19 | 14,089 | |

Only the 50 lines of wake.rs are in a fully replaced source file. The
11,331 lines of partial files are their total size. K implements the
decisions listed in README.md. Rust still supplies live services and
some state and algorithms. No original test file earns replay credit.

## Verification

The following totals combine the original reload and surface replay
with the five further group suites. The two focused replays and the
20 shared-record tests are excluded to avoid counting the same cases
twice. See the root and group evidence.json files for commands and pins.

| Suite | Tests per target | Rust assertions | Generated comparisons | Explicit faults caught |
| --- | ---: | ---: | ---: | ---: |
| Reload and surface | 78 | 941 | 8,000,000 | 55 |
| Serve | 12 | 210 | 3,000,000 | 5 |
| Kernel | 27 | 829 | 0 | 6 |
| Build | 6 | 162 | 4,000,000 | 5 |
| Worker | 6 | 144 | 0 | 5 |
| Driver | 10 | 352 | 4,000,000 | 6 |
| Total | 139 | 2,638 | 19,000,000 | 82 |

All six suites passed on native O3, native ASan/UBSan, Pilot and
Wasm under Node. The generated total counts comparisons per operation.
Several operations share a generated input. The 19 implementation
modules caught 752 of 760 sampled mutations with no timeouts. The
eight equivalent changes are documented in mutation-survivors.tsv
and driver/mutation-survivors.tsv. The seeded early returns were
rejected for all 51 exports in the linked probes.

All 20 shared declarations passed through sibling consumers on all
four targets. All 22 vendor files matched their providers, including
base snapshot 006. With RUST_TREE unset, the two archives built with
1,272 Lean approvals and 504 residual checks for reload and surface
and 1,413 approvals and 540 residual checks for the joint library.

The final root check passed with the same 15 named default Rust tests
in the stock and adapted packages. The adapted tests reached 40 of
51 K exports. The separate linked probes reached every export. The
original harvest matched 689 assertions. The stock substitution
produced no K call markers. The repository checks passed, including
22 budget tests and the reference scan with zero errors and zero
unchecked references.

## Timing

The ring benchmark ran nine optimized triples of 200,000 pushes.
Median wall times were 5.774 ms for Rust, 5.493 ms for a second Rust
run and 6.632 ms for K. Each peak RSS was 14,942,208 bytes. The
paired K changes ranged from −7.15% to +36.37%. The workload covers
history and its call boundary. No performance claim extends to the
terminal, compiler or VM.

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
