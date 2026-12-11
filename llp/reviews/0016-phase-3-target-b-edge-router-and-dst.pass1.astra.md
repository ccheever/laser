# Panel Review — LLP 0016 (Pass 1): Astra (`gpt-6-astra`, `max`)

- **Family:** OpenAI Codex (Astra)
- **Provider / Runtime:** `codex exec -m gpt-6-astra -c model_reasoning_effort="max" --sandbox read-only`
- **Date:** 2026-12-11
- **Redacted:** No
- **Method:** Independent blind Pass 1 panel review over frozen [panel-input](0016-phase-3-target-b-edge-router-and-dst.pass1.panel-input.md); zero visibility into other panel seats.

---

1. **Cancellation can destroy storage while the VM still references it (§1.3).** The prescribed order drops `Arena`/`Own[ByteBuf]` before cancelling `HostArenaLease`. For a lease backed by that storage, reclamation—including copy-on-promotion—can access freed memory. Law 3 does not establish the lifetime of references retained behind the FFI boundary. This breaks the central abandonment guarantee.

   Instead, stop the parked VM turn, invalidate its references, then release backing allocations in dependency order. Leases must retain their backing storage, and abandonment must work without allocating, including during OOM. **Choice: dependency-ordered cancellation over the proposed affine-first order. Confidence: 99/100.**

2. **One VM per worker needs an explicit rule for independently suspended connections (§1.2; Gate 3.0).** A paused or parked turn retains VM state. Reusing or resetting that VM for another connection would invalidate the first turn; reserving it instead serializes that worker’s JS execution behind potentially parked I/O. Both choices materially affect scheduling, throughput, and memory. The one-request vertical slice cannot distinguish them.

   Use a bounded pool that reserves one VM for each active turn until completion or abandonment. Extend Gate 3.0 to demonstrate two interleaved requests: one parks while the other completes, followed by cancellation and safe VM reuse. Charge the additional VM memory against the benchmark budget. **Choice: pooled VMs reserved for active turns. Confidence: 95/100.**

3. **The proposed C ABI does not yet express the host-I/O protocol (§1.1).** `PARKED_IO` supplies no operation description, and `resume(bytes)` does not identify a pending operation or represent its failed completion. An implicit callback mechanism could supply these, but that mechanism would itself determine who owns I/O, capabilities, cancellation, and deterministic scheduling. This is the architectural boundary being tested, rather than incidental wrapper plumbing.

   Define a step result that exposes a host request with an operation identity, parameters, and a corresponding completion contract. Explicitly restrict outstanding requests if that simplifies the first implementation. **Choice: Option A’s narrow C ABI and Laser entry point, with this protocol defined first; retain Option B as the linking fallback. Confidence: 92/100.**

4. **Identical connection machines do not establish equivalent production and simulation concurrency (§1.2, §1.4).** Production introduces multiple workers and shared atomic rate-limit state; simulation specifies one scheduler without defining how those workers and shared operations are represented. Repeatable trace hashes establish simulator reproducibility, not coverage of production interleavings. A single-threaded simulator can model multiple workers, but that model must be explicit.

   Start with one worker in both platforms and measure whether additional workers are necessary. If they are, expose worker scheduling and shared-state operations to simulation before claiming that DST covers them. **Choice: single-worker event loop first, then measured multicore expansion with modeled interleavings. Confidence: 93/100.**

5. **The first vertical slice unnecessarily makes new coroutine lowering a prerequisite for validating the embedding design (§1.2; Gate 3.0).** It simultaneously depends on compiler-generated suspension and cancellation, VM continuations, foreign leases, and the platform protocol. The document already offers a materially simpler way to establish whether those runtime contracts work: an explicit typed state machine.

   Use that stated fallback for Gate 3.0, retaining Law-3 checks and explicit cancellation. Introduce flat `machine` lowering afterward against working state transitions and their cancellation tests. This separates establishing the execution contract from automating it. **Choice: explicit typed state enum first; flat compiler lowering afterward. Confidence: 86/100.**
