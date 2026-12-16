# Vulkan windows group report

The nine assigned files are partially ported. Their line counts are scope,
not a measure of how much Rust can be removed. All results are for Darwin
arm64 with Rust 1.100.1, Exact3 fa6a2bcc and Laser 3214567e. The complete
pins and commands are in evidence.json. The group directory is
laser/examples/exact3/gpu/vulkan/windows.

| Highest evidence | Source | Test | Total |
|---|---:|---:|---:|
| Rung 1 only | 0 | 0 | 0 |
| Rung 2 for selected behavior | 5 files, 2,235 lines | 4 files, 1,851 lines | 9 files, 4,086 lines |
| Rung 3 | 0 | 0 | 0 |
| Rung 4 | 0 | 0 | 0 |

No file is complete or fully replayed. The K owners select configuration
and rotation, issue window, chain and Xlib requests, preserve live and
retired identities, construct image and acquire rows, and manage shaders,
pools, descriptor leases, draw order and cleanup. The local index stack,
list enumeration, cache storage and deadline loop replace Rust helpers.
README.md, ABI.md, coverage.csv and research.md describe the boundaries.

## Checks

* ./check.sh passed 28 Rust harness cases including two isolated unchanged
  pin tests over the adapter. The other 26 generated 1,082 vectors including
  the inherited 178. All 122 K tests passed on native O3, ASan with UBSan,
  Pilot and Node wasm32. All 12 deliberate bypasses failed as required.
  Native Lean approved 502 of 723 sites with 221 residual. Wasm replay
  approved 1,304 of 1,561 with 257 residual.
* The ten added implementation files refused 400 of 400 seeded mutations
  on 3214567e. The original windows.lsrk retains 40 of 40 on 2f0700f0
  under the lead's archive rule. The checker verifies saved inputs and
  reruns changed campaigns. No outstanding sampled survivors.
* ./check.sh link passed for 55 explicitly listed sources in 15 manifests
  and 30 shared modules plus the original schema. Both native64 and
  wasm32 approved 3,101 of 4,609 sites with 1,508 residual. The native
  archive passed the same 28 cases, capture digest and 12 bypass checks.
  See link-evidence.json. This check cannot validate missing entries.
* ./check.sh bench produced seven alternating pairs of 500,000 transform
  calls. The checksum was 23,527,663 throughout. The initial baseline
  in oracle/rotation.csv has Rust at 3.26–3.46 ms and K at 1.29–1.41 ms,
  with a 2,129,920-byte process peak for both. Repeat samples varied.
  These timings include different argument copying and no GPU work.
* Repository npm run check passed the budget checks, 22 of 22 tests,
  issue format and LLP references. git diff --check passed.

## Open failures and dependencies

The root inventory command ../check.sh build stopped with

    workers/join.txt omits ['workers/compiler.lsrk', 'workers/compiler_owner.lsrk', 'workers/handoff.lsrk', 'workers/warm_queue.lsrk']

An initial join limited to core, adapter and windows also failed with

    vulkan.lsrk: K line 1561: [LSR0102] unknown K function `gv_workers_number`
    vulkan.lsrk: K line 1562: [LSR0102] unknown K function `gv_workers_append`

The full explicit manifests supply those helpers. The workers directory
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
object lifetime, window renewal, device loss, fence completion, complete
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
