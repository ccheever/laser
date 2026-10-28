# TC3 structured pattern checker lane report

## What you built

[observed] Delivered TC3's three items: the frozen pattern in
[CHECKER.md](CHECKER.md), the final-program checker, and checked emission/run
integration with negative tests. The checker takes one concrete public
`ThreadgroupProgram`; it neither consults an earlier checked program nor
trusts a stale validation flag. No external Rust crates were added.

[observed] Structural dependency checking covers all branches, including dead
ones. Loop bounds are threadgroup-uniform; barriers require threadgroup-uniform
control; SIMD collectives require complete participating groups and uniform
arguments. Index/control data is immutable, affine integer arithmetic with
exact constant quotient/remainder pieces and masks. Memory data cannot control
execution or indexing. Numeric data locals remain mutable for accumulation.

[observed] Exact execution enumerates threads and loop iterations, retaining
affine threadgroup ids over rectangular regions. Unresolved masks, quotients,
and bounds split the region, eventually enumerating concrete groups if needed.
Threadgroup read/write logs reset only at full barriers; device writes retain
their own log across all intervals. Exact equality tests compare differing
affine address maps. Threadgroup and device bounds and intermediate signed
index arithmetic are checked. Default caps are 20 million work units, 4,096
regions/groups, and depth 64; hitting a cap rejects, never accepts a partial
check.

[observed] Device outputs carry an optional `DeviceBuffer.output_tile` copied
from TC1. The checker verifies the grid and every final write against the
`pid*tile + local` ownership rectangle, then checks distinct writers within
each group. This connects to TC5's
[`Tile.IR.whole_kernel_exactly_once`](../../validator-tile/Tile/WholeKernel.lean)
without claiming a lowering-refinement theorem. Programs lacking that metadata
use capped full-grid enumeration with a global address/writer log. Bindings
must name separate buffers; the host creates separate Metal allocations.

[observed] `collective.rs` supplies a general `CollectiveOperation` contract:
one full SIMD group or a declared contiguous SIMD-group set, plus typed,
rectangular read/write footprints in either memory space. The existing 8×8
matrix instructions use it. Collective footprints are checked once per
operation, with conservative conflicts against other collective events and
scalar threads. The group-set checker has positive and partial-participant
tests, ready for tc-mpp's instruction/footprint adapter.

[observed] `emit` and `print_msl` now return `Result<String>`, rechecking and
directly printing the same immutable program. `run_device` checks before any
host/compiler/GPU effects. `laser tile emit` and `run` check by default,
including reference-only runs. `--debug-skip-checks` and explicitly named
`*_debug_unchecked` APIs are the debugging escape, labeled
`DEBUG ONLY: UNCHECKED` in source and CLI results. The driver now enforces
32-lane SIMD width for all schedules, including programs using SIMD ids
without a matrix multiply.

[observed] Shared IR edits add only `DeviceBuffer.output_tile`; no instruction
variant was added. `lower.rs` changes populate that field and replace its
two strided loop constructors with uniform round loops and guarded work.
Each thread/SIMD group retains its former index sequence. Other computation
lowering is unchanged. Tests and SEMANTICS.md use the checked printer API.

## What was verified and how

[observed] `cargo build --workspace --offline` passed. The full
`cargo test --workspace --no-fail-fast --offline` passed with 839 reported
passes, zero failures, and three existing ignored tests. The tile crate has
56 passing tests. Eight pre-existing device test functions return without
device work when `LASER_TILE_DEVICE` is unset; no GPU workload was dispatched
by this lane. Strict
`cargo clippy -p laser-tile --all-targets --offline -- -D warnings` passed.

[observed] Tests include all five requested hand-built negatives: missing
write/read barrier, divergent barrier, colliding device writes, out-of-bounds
threadgroup index, and partial SIMD collective. Further tests cover collective
footprint races/bounds/storage types, inter-group device collisions, metadata
and final-program mutations, cost/overflow rejection, symbolic threadgroup
aliasing, dead-branch uniformity, complete group sets, and debug labeling.
Independent exhaustive integer oracles check affine division/remainder and
address equality, and 125 device-write mappings across six threadgroups.

[observed] The CPU-only emission corpus checks 132 shape/schedule combinations
covering all five existing example kernels, 1/7/32/64/128-thread schedules,
scalar/matrix selection, edge tiles, excess ownership extents, inactive SIMD
groups, and mixed f16/bf16/f32 staging. Four more schedules cover simultaneous,
nested, and empty carries with negative masks. Every normal emitter and
device-run path in existing tests now checks automatically.

[observed] A billion-thread write-disjointness fixture checks in one symbolic
region. Representative model cases also check in one region each: prefill
GEMM M=512,N=8192,K=2048 with 8×8×32 tiles uses 3,696,688 work units; q4 decode
M=8192,Q=64 with BM=4,BB=4 uses 1,599,000. Their two test bodies, including
rechecking during emission, completed together in 0.39 seconds on this run.
These are checker observations, not GPU performance measurements.

[observed] An edge GEMM emitted through the checked CLI with 128 threads
compiled using `xcrun metal -std=metal3.1 -fno-fast-math -c`. The updated
Objective-C driver compiled using `clang -fobjc-arc -O2 -framework Metal
-framework Foundation`. Both used module caches under `target/`; an initial
Metal compile failed because its default cache was outside the sandbox.
An initial symbolic stress test exposed excessive quotient splitting; exact
affine quotient extraction fixed it and the regression now passes.

[observed] `npm run check` passed: budgets, all 22 caps
regression tests, issue format, and LLP validation (zero errors/unchecked
references). The sandbox prevents writing the real worktree index at
`/Users/ccheever/projects/laser/.git/worktrees/tc-check/index`. To include every
new file, the gate used an isolated index and object store under this
worktree's ignored `target/`; a temporary Git wrapper applied those only to
this worktree, leaving caps-test fixture repositories unaffected. The real
index was untouched. The isolated staged diff passed `git diff --cached
--check`. All touched Rust files passed their individual `rustfmt --check`;
all tile-crate source files remain below 1,500 lines. A workspace-wide formatting probe
also exposed pre-existing formatting differences in unrelated sources, which
were left unchanged. Build/test/compiler logs and emitted MSL are under
ignored `target/tc-check-*`. No commits, pushes, stashes, clones, sub-agents,
or process killing were used.

## What is open

[observed] The orchestrator must stage the changes in the real Git index;
ordinary `git add` was blocked by the sandbox's filesystem boundary. The
temporary index used for validation contains the actual changed-file blobs,
not placeholder entries, and does not alter the repository's committed state.

[observed] tc-mpp's new instruction is not present in this worktree. Its merge
must extend the exhaustive collective adapter, structural instruction match,
and printer with the real participant/footprint contract. The generic checker
already supports synchronous device/threadgroup footprints and declared
SIMD-group sets. Asynchronous vendor operations and noncontiguous group sets
are outside version 1's frozen pattern. A new `DeviceBuffer` literal must
supply `output_tile`; printed-source callers must handle `Result<String>`.

[observed] This checker is Rust code, not formally verified. It checks races,
uniformity, ownership confinement, and bounds on the final representation;
functional preservation, complete output coverage, numerical accuracy,
vendor footprint contracts, printing, compilation, and hardware remain
trusted. GPU numerical regressions should be rerun by a device-enabled lane
after merging the emitter loop changes. No Lean or numerical-envelope changes
are included here.

[inferred] The fixed program decisions need no change. Caps and conservative
collective synchronization rules may reject safe kernels; those require an
explicit supported-pattern extension rather than unchecked shipping code.
