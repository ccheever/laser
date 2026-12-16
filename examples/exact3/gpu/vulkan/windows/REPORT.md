# Vulkan windows group report

One of the nine assigned files is replayed. Eight are partial. All
remain at rung 2 for the behavior checked. The line totals measure file
scope. Results are for Darwin arm64 with Rust 1.100.1, Exact3 fa6a2bcc
and Laser 3214567e. The complete pins and commands are in evidence.json.
The group directory is laser/examples/exact3/gpu/vulkan/windows.

| Highest evidence | Source | Test | Total |
|---|---:|---:|---:|
| Rung 1 only | 0 | 0 | 0 |
| Rung 2 for selected behavior | 5 files, 2,235 lines | 4 files, 1,851 lines | 9 files, 4,086 lines |
| Rung 3 | 0 | 0 | 0 |
| Rung 4 | 0 | 0 | 0 |

## What moved

No row was raised in the shared-type pass. All nine requested modules
are now used. Four commits extend the largest assigned rows in order.
The portions verified below remain at rung 2.

| Row | Added behavior | Added vectors |
|---|---|---:|
| present_draw.rs | Typed errors, loss and idle state, ordered pictures, pending acquisition, encoder and view leases | 39 |
| swapchain.rs | Per-view chain lookup, retry, submission and retirement through acknowledgement | 50 |
| swapchain/surface.rs | Feature and image queries by format and usage, gated installation and acquisition | 48 |
| swapchain/chain.rs | Acquisition and presentation receipts, run and target filtering, phase and rearm | 284 |

The earlier replay of tests/support/surface_boundary.rs covers 1,247
lines. Ten unchanged test bodies supply event histories. K tracks
pending presents, render completion, retirement, fence ownership,
loss and the displayed image. Rust remains the independent judge.
The checker verifies a K route for every test name in the pin.

The other eight files cover 2,839 lines. K now stores the drawer's
encoder and view leases, WSI loss and typed injection state, format
snapshots, swapchain creation fields, timing records, Xlib references
and spare image state. It also maps readback pixels and makes fixture
fault, hold and attachment choices. The surrounding host and queue still
own native calls and integration. See coverage.csv, ABI.md and the lane's
BLOCKERS.md for each remaining boundary. The lane's repro directory
contains eight isolated host-import probes.

## Checks

* The previous check passed 1,621 vectors in 200 tests per arm.
  File checkpoints are recorded in oracle/checkpoints.csv.
* ./check.sh passed 43 Rust cases including two isolated pin tests
  over the adapter. The other 41 generated 2,042 vectors including
  the original 178. All 252 K tests passed on native O3, ASan with
  UBSan, Pilot and Node wasm32. Native Lean approved 1,121 of 1,663
  sites with 542 residual. Wasm replay approved 2,884 of 3,534
  with 650 residual.
* Skipping each of 30 exports failed as required. All 30 independent
  answer substitutions were detected. The isolated adapter refused
  four further substitutions of Rust's answer after K dispatch.
* Twenty-one files on 3214567e had 840 seeded edits. Checks refused
  825. The other 15 have individual equivalence explanations in
  mutation-survivors.tsv. The original windows.lsrk retains 40 of 40
  refusals separately on 2f0700f0. Unchanged sweep inputs reused their
  records. Changed inputs used fixed replay, at most 40 faults and two jobs.
* ./check.sh link passed for 104 sources from 15 portable manifests
  and 32 shared modules plus the original schema. Both targets approved
  5,227 of 8,042 sites with 2,815 residual. The native archive matched
  the standalone capture digest, case list and controls. See
  link-evidence.json and the staging details in NOTES.md. This
  diagnostic excludes the workers session archive.
* ./check.sh bench ran seven alternating pairs of 500,000 rotation
  calls. Checksums were 23,527,663. Rust took 3.47–3.74 ms and K took
  1.30–1.51 ms. Both peaked at 2,244,608 bytes including the runner.
  See oracle/rotation-seams.csv and the earlier rotation CSV files.
  Copying costs differ. The measurement excludes GPU work.
* Repository npm run check passed budgets, 22 of 22 tests, issue format
  and LLP references. git diff --check passed.

## Open failures and dependencies

The root inventory command ../check.sh build stopped with

    workers/join.txt omits ['workers/owner/compiler.lsrk', 'workers/owner/compiler_owner.lsrk', 'workers/owner/handoff.lsrk', 'workers/owner/warm_queue.lsrk']

An initial join limited to core, adapter and windows also failed with

    vulkan.lsrk: K line 1561: [LSR0102] unknown K function `gv_workers_number`
    vulkan.lsrk: K line 1562: [LSR0102] unknown K function `gv_workers_append`

The portable manifests supply those helpers. The root runner also
expects access/owner/order.txt while access/join.txt already lists its
six owner files. The workers directory
and official build are outside this group's write scope. NOTES.md records
the lead request.

The unmodified stock Vulkan library check ran with surface-tests,
frame-pacing, borrowed-presentation and runtime-creation and reported

    running 0 tests
    test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

The crate excludes Darwin. The gpu-census dependency selects Vulkan only
on Linux. No dependent test through K was possible. For rung 3 the lead
needs the native dispatch and real queue, present and flight connections,
then a supported Linux display and device run of the unmodified crate
and dependent. The current recording endpoints cannot establish native
object lifetime, window renewal, device loss, fence completion, live
event order or rendered pixels. The Rust oracle retains the full event
judge. See the lane's BLOCKERS.md for the affected files and reproducer.

## Earlier failures and resolution

The following diagnostics occurred during setup and harness development.

    error: no matching package named `naga` found
    error: failed to select a version for the requirement `wgpu-hal = "^30.0.0"` (locked to 30.0.2)
    error[E0425]: cannot find function `rotation` in this scope
    error: expected item after attributes
    error[E0432]: unresolved import `std::io`
    assertion `left == right` failed: differential gv_windows_sets
    mutated.lsrk: K line 123: imports require a native K project or a script entry
    AttributeError: 'NoneType' object has no attribute 'groups'
    native_call.lsrk: K line 1: expected fn or pub fn

One locked Cargo fetch supplied missing dependencies. Subsequent Cargo
builds were locked and offline. Staging now limits the benchmark to the
extended unit, keeps attributes with their methods and isolates the
simulated clock. The descriptor expectation now uses separate free stack
and held row offsets. The mutation builder places imports first and the
driver reads aggregate Lean counts. K emits host requests in place of
direct extern declarations. Early mutation sweeps printed SURVIVED on
boundary cases. Additional vectors and protocol tests caught them as
described in research.md. No production source was changed outside windows.

An additional inventory comparison initially reported

    TypeError: '<=' not supported between instances of 'Counter' and 'Counter'

Using multiset subtraction on this Python version confirmed every inherited
vector is included with its original multiplicity. The manifest, coverage
paths, mutation counts and native capture digests also agreed.

## Ownership pass diagnostics

The initial history encoder had an extra field in the release row.

    error[E0057]: this function takes 5 arguments but 6 arguments were supplied

Removing the extra field restored the specified tag and four arguments.
First mutation runs reported the following survivors.

    boundary.lsrk: 40 seeded, 36 refused, 0 timed out, 4 SURVIVED
    flight.lsrk: 40 seeded, 34 refused, 0 timed out, 6 SURVIVED
    wsi.lsrk: 40 seeded, 33 refused, 0 timed out, 7 SURVIVED
    pixels.lsrk: 40 seeded, 39 refused, 0 timed out, 1 SURVIVED
    past.lsrk: 40 seeded, 37 refused, 0 timed out, 3 SURVIVED
    front.lsrk: 40 seeded, 38 refused, 0 timed out, 2 SURVIVED

The second boundary run still reported one survivor on line 76. A
corrected same-chain case caught it. Additional tests cover empty
descriptor keys, preserved input fields, a stale release flag and
maximum-width fixture indices. The 14 earlier equivalents remain recorded.
Each direct host-import probe exited 2 with K line 1: expected fn or pub fn.
The full diagnostic list and rationale are in BLOCKERS.md.

## Shared-type mutation findings

The first runs exposed gaps in the new checks. The owner tests now
isolate duplicate views and chains from invalid image counts. The
format tests exercise the largest valid unsigned values. Delivery
tests cover equal and expired targets, a stale phase, an invalid
receipt and the upper bound on phase rounding. The drawer tests
distinguish width from height and check a repeated view with different
input handles. One new mutation remains equivalent. The paired leases
are either both released or both retained because they start held and
have the same serial. The calls mutate only the two temporary records.
