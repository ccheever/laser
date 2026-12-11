# Panel Review — LLP 0016 (Pass 2): Opus (`claude-opus-5-5`, `xhigh`)

- **Family:** Anthropic Claude (Opus)
- **Provider / Runtime:** `claude -p --model opus --effort xhigh --tools ""` (`claude-opus-5-5`)
- **Date:** 2026-12-11
- **Redacted:** No
- **Method:** Independent blind Pass 2 panel review over frozen [pass2.panel-input](0016-phase-3-target-b-edge-router-and-dst.pass2.panel-input.md); zero tools, zero visibility into other panel seats.

---

# Pass 2 Review — LLP 0016 (revised)

The Pass 1 inversions are correct: synchronous run-to-completion, an explicit state machine first, round-robin handoff, and a boundary-trace oracle. Five fundamental issues remain. Four of them were introduced or exposed by the revisions.

---

### 1. Simulation runs N VMs on one thread, a topology no one has exercised, and the C ABI hides that question

**Issue.** The plan uses three different VM topologies:
- **Hybrid (the only proven one):** one `Vm` per OS thread.
- **`--platform=os`:** one VM per worker thread. But `WorkerState` is built as a plain value and moved into its thread, so the VM may be created on `main`. One `const IbexEmbedTemplate*` is also passed to `vm_new` and `vm_reset` from N threads at once.
- **`--platform=sim`:** N independent `IbexEmbedVm`s interleaved on one thread.

**Why it's fundamental.**
- If `ibex-vm` or `ibex-heap` has any thread-local state (atom or string interner, current-realm pointer, nursery, GC context), the simulated workers can affect each other:
  - Worker A's `fuel_spent` or GC count would depend on worker B's history.
  - Simulation would then test a coupling that does not exist under `--platform=os`.
  - Or it could corrupt state outright.
- If `Vm` is `!Send`, or `RealmTemplate` is `!Sync`, the OS plan is undefined behavior.
- Rust would normally reject both, but the C ABI erases `Send` and `Sync`. Laser cannot see the constraint.
- Gate 3.0's spike uses one worker, so it cannot detect any of this.

**Instead.**
- Make these explicit ABI contracts:
  - VM thread affinity: `vm_new` is called on the owning thread, and the shim records the thread ID and returns an error on mismatch.
  - Template sharability: either `Sync` or one template per worker. Count per-worker copies against the RSS bar.
- Extend the spike with an isolation check:
  - Run the same per-VM request sequence alone, then interleaved with 1–7 other VMs on the same thread.
  - The per-VM traces must match exactly.
- Pivot rule: if they don't match, run each simulated worker on its own OS thread under a baton-passing deterministic scheduler, where only one thread runs at a time. That keeps determinism and matches the OS topology.

### 2. Gate 3.0 is still not one mechanism, and the riskiest unknowns are needlessly behind compiler work

**Issue.** Gate 3.0 still contains all of these:
- the Rust shim
- pure-Laser-`main` linking
- two new language types (`FixedArray` and `Own[ByteBuf]`)
- the simulation runtime
- `ConnMachine`
- the cancellation sweep
- the 50-process spike

The "Day-1" spike and the "1-day" link pivot rule cannot run on day 1 if they depend on `FixedArray`, `Own[ByteBuf]`, and the simulation runtime.

There is also a contradiction introduced by the revision. §1.4 requires an "injected `HostClock::Callback`", but §1.1's 6-function ABI has only `det_seed` and no way to pass a clock function. As specified, the spike cannot be run through the specified ABI.

**Why it's fundamental.** The kill or pivot outcomes all depend only on `ibex-embed-c` plus a C caller:
- link conflicts
- cross-process nondeterminism needing `ibex3` patches on another branch
- issue #1

`laserc` emits C anyway, so a C `main` has the same link topology. Sequencing Laser-side work first spends compiler effort before the gate that can invalidate it.

**Instead.**
- **Gate 3.0a:** `ibex-embed-c` plus a ~100-line C driver. Prove:
  - linking with no Rust `main`
  - 50/50 ASLR-on boundary-hash identity
  - the multi-VM-per-thread isolation check from #1
  - template sharing under TSan
  - clock injection: either add a `(fn ptr, ctx)` clock parameter to `template_new` or `vm_new`, or state that the VM clock is derived from the seed, separate from simulated time, and never read by `evalPolicy`
- **Gate 3.0b:** Laser types, simulation runtime, `ConnMachine`, and the cancellation sweep. Start only after 3.0a passes.

### 3. The DST multi-worker claim exceeds what the simulation can observe, and the real concurrency code has no correctness gate

**Issue.**
- **What simulation actually tests.** Simulation interleaves workers only at step and event boundaries. VM calls and rate-limit operations are atomic relative to other logical workers. So DST verifies protocol-level orderings, such as which worker hits the `delta` limit first, or shutdown arriving between accept and dispatch. Those are valuable, but they are not the races §1.3 claims.
- **What simulation never touches.** The actual OS concurrency surface has no simulated counterpart:
  - acceptor→worker FD ring
  - cross-thread shutdown wakeup out of a blocked `epoll_wait`/`kevent`
  - window rollover in padded atomics
- **Gate 3.3 doesn't cover it either.** Its exits are performance, `smoke.mjs`, and the audit.
- **A possible silent divergence.** If SPEC's limit is check-then-act around `evalPolicy` (for example, count only allowed requests), the OS build has a race window the simulation structurally cannot produce.

**Why it's fundamental.** The only truly concurrent code in Target B is the least verified, while the document claims DST covers it.

**Instead.**
- Specify the platform rate limiter as a single linearizable `try_acquire` (optionally with `refund`), with its ordering relative to `evalPolicy` pinned to Hybrid's.
- Use a mutex instead of padded atomics unless profiling shows contention. One lock per ~46 µs request across 8 workers is noise, and a mutex removes rollover races.
- Restate DST's claim as covering protocol interleavings, not memory-model races.
- Add Gate 3.3 correctness exits:
  - TSan clean under bakeoff load
  - shutdown-under-load drain test
  - no-restart leak sweep against real sockets with an adversarial client (split writes, RST mid-body), mirroring Gate 3.2

### 4. Dependency-ordered cancellation fixes a hazard the revision removed and omits the invariant that now matters

**Issue.** With copy-in/copy-out `call_bytes`, worker-owned VMs, and readiness-based I/O:
- No foreign entity holds a reference into connection memory across a step boundary, so step (1) of the cancellation order has nothing to release.
- `VmFaultReset` is not a state a connection can be cancelled in. Reset is a synchronous action on the worker's VM, completed within one step.
- So Gate 3.0's "cancel at every state including `VmFaultReset`" tests an unreachable configuration.

§1.2 is also ambiguous about the representation. "Record + `ConnPhase` tag" means uniform ownership, but "each state explicitly tracks owned fields" means a sum with per-variant payloads. The sum version needs move-out-of-`inout`-sum support from LLP 0014.

**Why it's fundamental.** Without a stated invariant, nothing stops a later change from silently bringing back the use-after-free Astra caught. Examples: zero-copy `call_bytes` (external `ArrayBuffer`), io_uring, simulation retaining write buffers for delayed splits, or async VM work.

**Instead.**
- Make it an ABI contract for both `ibex-embed-c` and the platform ABI: **no call retains a pointer into caller memory past its return.**
- Choose record-with-tag (uniform ownership). Then `cancel_conn` is "close socket, drop record."
- Remove `VmFaultReset` from `ConnPhase`.
- Have Gate 3.0 test the invariant itself.
- Note that zero-copy I/O, io_uring, or resumable VM calls must reopen this section.

### 5. The bakeoff bars may be infeasible by construction, and the bytes ABI may make the compared work unequal

**Issue.**
- **The two bars may not both be reachable.** One Laser binary must achieve > 1.3× Go and ≥ 0.95× Hybrid-interp. That is only possible if Hybrid-interp is already ≳ 1.37× Go. The RFC records no Hybrid/Go baseline.
- **Laser's possible gain is capped.** Laser and Hybrid run identical `ibex3` interpreter work per request, so Laser's gain over Hybrid is bounded by the host's share of per-request time.
- **The bytes ABI may change the workload.** Hybrid calls `call_value` with three JS numbers. With `call_bytes`, either:
  - the JS side decodes bytes, so it is a different policy script and not the same work, or
  - the shim carries a per-`fn_slot` schema, which grows it past ~200 LOC and adds per-call cost.

**Why it's fundamental.** The Go bar could fail no matter how good Laser's host is, or it could pass trivially because the result is dominated by `ibex3`. Either way, Gate 3.3 would not measure Laser.

**Instead.**
- Record measured baselines in the RFC: Hybrid interp, Hybrid aot, and Go, plus Hybrid's host-vs-VM time split.
- Derive the bars from that split.
- Report host-side time per request as the Laser-attributable metric.
- On the gated path, expose a typed call that mirrors Hybrid exactly (e.g. `(i32, i32, i32) -> i32`). Keep `call_bytes` for later workloads.

---

**Verdict:** Ready with minor fixes. The direction is right. All five fixes are contract statements, gate reordering, or measurement additions, except #1, which may force the baton-passing simulation pivot if `ibex-vm` turns out to have thread-local state.

**Confidence:** 70
