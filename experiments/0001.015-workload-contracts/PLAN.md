# Workload contract experiment

Date: 2026-10-20 Pacific. Owner: Codex, requested by ccheever.
Proposal: [LLP 0001.015](../../llp/0001.015-cross-workload-contracts.rfc.md).

This plan was written before implementation or measurement. The user authorized
the experiment code, remote execution, and resulting RFC. This is a bounded
surrogate experiment, not a Laser compiler, production library, or new CI gate.

## Questions and acceptance criteria

1. **Lifecycle:** can an explicit operation owner keep retained backing and
   callback metadata alive until retirement while logical close prevents new
   application use? Exercise a real libcurl pause/resume/cancel boundary and a
   deterministic delayed-completion model. Compare accepted bytes to an
   independent payload oracle. Require no duplicated bytes, use after release,
   early slot reuse, or application callbacks after close. Deliberately broken
   variants must be detected. Queue limits include retained bytes. Actual curl
   behavior and the abstract delayed-completion host are separate evidence.
2. **Revisions:** can a small incremental index publish only complete results
   for the inputs it observed, including missing inputs and generator identity?
   Compare each answer over 1,000 synthetic modules with an independent full
   recomputation. Include body edits, interface edits, missing-file creation,
   delete/recreate, edit/undo, cancellation during discovery, and stale worker
   completion. Deliberately missing dependency/revision checks must fail the
   oracle. Count reused/recomputed entries and retained snapshots; no throughput
   claim about rust-analyzer, Bazel, or Laser follows from this toy.
3. **Durability:** can an immutable object plus conditional root publication
   distinguish non-publication, durable acknowledgement, and uncertain outcome?
   Exercise real POSIX file operations and child-process interruption at named
   boundaries, plus an explicit volatile/durable storage model for power-loss
   schedules. An independent recovery reader validates object closure and
   operation identity. Conflicting writers cannot silently overwrite; retry
   after a lost acknowledgement cannot duplicate an operation. Missing flushes,
   early acknowledgement, and incorrect rollback reports must be detected.
   Killing a process is not a power-loss test and will be reported separately.

## Execution and comparison

Use the existing Hetzner `expo-build-1000` / `expose-builder-pixel` host, whose
warm experiment workspace is `/home/ccheever/projects/fire-experiments/lanes`.
Preflight found 96 logical CPUs, about 239 GB available memory, 46 GB free disk,
and load about 8.3. Reserve only a new bounded subdirectory, compile at most
two jobs at a time, and run the measured lanes sequentially. Do not clone,
install packages, change host services, or touch other experiment directories.
Record source hashes, actual commands, compiler/library versions, host/load,
exit status, and child PIDs. Keep artifacts small and retrieve evidence locally.

Each lane supplies a dependency-free or system-library executable and explicit
runner, JSON observations, and a written interpretation. Where there is a
matched control, use identical data and schedule. Negative controls validate
the oracle rather than proving the candidate by construction. Exact correctness
criteria above are acceptance gates; timing, build time, copies, and memory
counts are descriptive observations, not predeclared Laser speedup targets.
No experimental thresholds will be widened after observing results.

The lifecycle integration test may use a loopback-only ephemeral socket to
exercise libcurl. It has no internet dependency, fixed port, or timing-based
ordering assumption; deterministic barriers drive failure schedules. This
adapter experiment is outside the ordinary hermetic repository gate.

## Evidence limits and handoff

C++, Rust, and Python used for prototypes are incumbent tools, not a choice
of Laser's implementation language. These experiments evaluate contracts in
host code. They cannot establish that Laser's checker rejects unsafe programs,
that its ergonomics are good, or that a foreign adapter or physical disk meets
all declared assumptions. Broader GPU, real-time, crypto, Unicode, distributed
partition, and full-application experiments remain unrun.

Review the same frozen source/evidence revision with the two code-review
families, then review the RFC's direction with the panel. Preserve reviews
actually received and distinguish findings from ratification. The resulting
RFC will map recommendations to existing Draft homes for a later integration
pass. The core language and product completion criteria are not amended here.
