# LLP 0001.013 experiments

[confirmed] ccheever requested running the useful GPU experiments on
2026-10-20, with existing Hetzner machines available if needed.

[inferred] This is a bounded C++/Metal demonstrator of
[LLP 0001.013](../../llp/0001.013-gpu-parallel-computation.rfc.md), not a Laser
compiler, accepted backend choice, or application port. It unblocks measurement
of residency, fusion, launch overhead, numeric contracts, and completion-owned
buffers. Language implementation, general automatic offload, device-loss
recovery, and product adoption remain deferred. No repository gate is added.

## Environment and scope

[observed] Preflight found a local Apple M5, 10 CPU cores, 10 GPU cores, 32 GB
unified memory, macOS 27, and installed Metal/Clang tools. The existing
`expo-build-1000` host reports 96 CPUs and an ASPEED display adapter, with no
`nvidia-smi`. GPU measurements therefore run locally, sequentially. This does
not establish the hardware inventory of the rest of the fleet.

[inferred] The workload is a deterministic synthetic RGBA8 image pipeline:
2x2 box downsample, per-channel integer color transform, then alpha composite
against a constant background. All rounding is specified in source and must
agree exactly. This represents the shape of a media pipeline; it is not a
profiled Exact2 or production video workload. Its data-independent operations
make synthetic images useful for isolating movement and scheduling costs.

## A. Pipeline correctness and performance

Independent Python fixtures define input bytes and expected output bytes for
small constant, patterned, random, empty, and odd-width cases. Validate every
CPU/GPU strategy against them before measuring. For larger images, compare
complete outputs to a separate scalar reference, outside the timed interval.
An intentionally wrong color coefficient must fail the same comparison.

Compare optimized fused CPU execution on one and four workers with:

- GPU fused execution over shared input/output, one completion wait.
- GPU fused execution with private buffers, initial upload and final readback.
- Three GPU stages retaining private intermediates in one submission.
- Three GPU stages with a readback, host wait, and re-upload between stages.
- Fused and three-stage execution with inputs and outputs already private;
  report these separately because their observation boundary differs.

All host-output arms begin with prepared input in CPU-addressable memory and
end with CPU-addressable completed output. Shared GPU memory is a valid route
on this machine and prevents the private-copy route from being the only GPU
comparison. Allocation and fixture generation are outside warm timings;
command encoding, submission, waiting, and declared copies are inside. The
resident arms end at device completion, and validation readback is outside
their timings. They must not be presented as host-to-host CPU speedups.

Use output sizes 16x16, 64x64, 320x180, 640x360, 960x540, and 1920x1080;
input width/height are twice the output dimensions. Perform five warmups and
30 measured rounds, shuffling arms deterministically within every round.
Record every wall-clock sample, command-buffer GPU duration, transfer byte
count, launch count, and submission count. Report median and p95. These are
single-process operation latencies on a shared laptop, not saturated throughput
or isolated hardware guarantees. Record load/thermal state and compilation
separately. Preserve failed/exploratory runs and identify any protocol amendment.

## B. Numerical and failure contracts

Compare ordered float32 summation and a fixed 256-lane reduction tree on the
CPU and real GPU. Include cancellation-prone inputs and tail lengths around
the workgroup boundary. Record bit patterns, with safe Metal math and CPU
reassociation/contraction disabled. The fixed tree must match for the finite
fixtures; disagreement between an ordered fold and that tree is expected
evidence that the operation contract matters. Probe exceptional values
separately without converting observed behavior into a portability guarantee.

Test a guarded indexed-read/add kernel with explicit unsigned overflow checks,
invalid indices, multiple failures, odd dispatch sizes, and empty work.
An atomic minimum identifies the lowest failing logical element. The host
wrapper publishes a result only when the failure record is clear. Compare
successful values and failure identities with an independent CPU oracle.
An unchecked-overflow negative control must be detected. This wrapper models
the proposed private-output boundary; it is not Laser's trap implementation.

## C. Completion-owned resources

Use a Metal shared event to hold submitted work behind an explicitly
controlled dependency. Close the application handle while work is pending,
verify rejection of further handle use and retention by the submission owner,
then release the event and drain completion. Verify output, reclamation, and
generation fencing on reuse. No timing sleeps establish correctness.
Mutate the ownership model to release on cancellation and require the invariant
check to detect it; do not deliberately submit a freed pointer to the GPU.
Metal also retains command resources by default; report that trusted adapter
behavior rather than claiming that this tests a Laser static lifetime checker.

## Reproduction and limits

The runner records commands, PIDs, source hashes, SDK/compiler versions, return
codes, and output. No system packages, global installs, service changes, or
fresh clones are required. Build artifacts stay ignored; raw JSON/logs and
small fixtures are retained. Runs stay outside the ordinary repository gate.
Source hashes bind evidence to this demonstrator, not to the Laser language.

We do not infer GPU eligibility checking, arbitrary race freedom, device-loss
recovery, discrete-GPU transfer performance, or product speedups from these
experiments. Those remain separate experiments requiring the relevant system.

## Amendment before the final comparative runs

[confirmed] ccheever also authorized Studio A and Studio B for GPU work.
[observed] Studio B is reachable and reports an M5 Ultra with 80 GPU cores,
36 CPU cores, and 256 GiB memory; Studio A was offline in the network inventory.

[inferred] The initial local run had only one- and four-worker CPU controls.
Add a control partitioned over all reported CPU cores so the larger machine
does not face an artificially constrained CPU competitor. Rerun the same
protocol on the M5 and Studio B, selecting the best measured CPU control per
size when reporting CPU/GPU ratios. Preserve the original `local-1` observations
and matching source snapshot as exploratory evidence. This adds a control;
it does not change correctness criteria, sample counts, or GPU strategies.
