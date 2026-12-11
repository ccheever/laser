# Panel Review — LLP 0016 (Pass 1): Opus (`claude-opus-5-5`, `xhigh`)

- **Family:** Anthropic Claude (Opus)
- **Provider / Runtime:** `claude -p --model opus --effort xhigh --tools ""` (`claude-opus-5-5`)
- **Date:** 2026-12-11
- **Redacted:** No
- **Method:** Independent blind Pass 1 panel review over frozen [panel-input](0016-phase-3-target-b-edge-router-and-dst.pass1.panel-input.md); zero tools, zero visibility into other panel seats.

---

# Panel review: LLP 0016 (Phase 3, Target B, machine/yield, DST)

I reviewed only the frozen text. I have no access to `ibex3`, so every claim below about its internals is **[inferred]**.

**Overall:** The direction is right. Laser should own the host, behind a narrow C seam, with sans-I/O kernels and an os/sim platform split. Four load-bearing assumptions do not hold as written, and one scope problem defeats the purpose of Gate 3.0.

---

## 1. A shared per-worker VM cannot hold suspended turns, and VM-wide abandon breaks per-connection cancellation

**Issue.** Decision 2 gives each worker one thread-local `IbexEmbedVm` shared by every `ConnMachine` on that worker. Decision 1 and Gate 3.0 let a connection `yield VmStep` while its turn is `PAUSED_FUEL` or `PARKED_IO`. That leaves the VM's interpreter stack occupied, so connection B on the same worker cannot start its own turn. `ibex_embed_vm_abandon(vm)` works on the whole VM. Cancelling connection A mid-turn would reset or poison the VM and destroy B's suspended state. A ~33 µs reset is also about half of the 70 µs p99 budget.

**Unverified dependencies.** Gate 3.0 relies on two capabilities the RFC never marks [observed]:
- resuming a fuel-paused synchronous turn from outside the VM;
- host-settled `PARKED_IO` from JavaScript.

The hybrid calls `evalPolicy` synchronously through `call_value`, so Target B does not need either one.

**Why it is fundamental.** Decisions 1 and 2 contradict each other, and Gate 3.0 is built on that contradiction.

**What I would do instead.**
- For Phase 3, make VM calls run to completion as non-yielding sections on the worker. Fuel exhaustion or OOM is terminal and maps to an error response. This is the hybrid's semantics.
- "Cancel mid-VM-turn" then becomes "cancel at the next state after the turn returns."
- Shape the call ABI from the hybrid's actual `evalPolicy` signature, probably bytes or JSON in, not `int32_t *args`.
- Defer `PARKED_IO`, `resume`, and leases until resumable turns are a real requirement. At that point, introduce a turn handle (`IbexEmbedTurn*`) with turn-scoped abandon, plus either a per-worker VM pool or proven `ibex3` support for multiple suspended turns.

## 2. DST does not model production concurrency, and the production concurrency fits the benchmark poorly

**Issue.** The two modes differ in exactly the places that matter:

| | Sim mode | OS mode |
|---|---|---|
| Threads | 1 | N |
| Accept distribution | single loop | `SO_REUSEPORT` |
| Rate-limit state | n/a | shared cross-worker atomics |

The rate limiter is the only cross-connection state in Target B, and that is exactly what DST will not see.

**Load imbalance.** With 8 connections hashed across 8 `SO_REUSEPORT` workers, the expected number of occupied workers is about 5.25. Roughly 3 cores sit idle while others serve 2–3 CPU-bound connections each. The hybrid's blocking thread-per-connection is close to optimal for an 8-connection closed loop. So the ≥0.95× req/s and ≤1.05× p99 bars are hardest in precisely the regime where a reactor buys nothing.

**Ambiguous comparison.** The bar does not say which hybrid mode (`interp` or `aot`) Laser is compared against.

**Why it is fundamental.** The two headline claims, "DST covers production" and "matches the hybrid," are each undermined by this choice.

**What I would do instead.**
- Sim runs N logical workers under one deterministic scheduler, using the same worker-loop code.
- Rate limiting goes behind a platform interface: plain integers in sim, padded atomics in os.
- Use a single acceptor that hands connections out round-robin, which gives deterministic balance and can be mirrored in sim.
- Fix the VM mode like-for-like (Laser interp vs. hybrid `--mode interp`; AOT only if `ibex-embed-c` exposes it).
- Optionally add a high-connection-count run as an informational result.

## 3. The determinism contract over-reaches and is not "additive"

**Issue.** Bit-identical heap layouts across processes are not achievable under ASLR. Likely additional traps:
- pointer-keyed or Fx-style hashing;
- system-allocator variance;
- per-thread `RandomState` seeds that increment between maps;
- lazy-static initialization order;
- GC timing that leaks into fuel accounting or OOM thresholds.

Fixing map hashers and GC triggers means changing `ibex-vm` and `ibex-heap` internals. That is unbudgeted `ibex3` work, not part of a ~200 LOC additive crate.

**Why it is fundamental.** It makes Gates 3.0 and 3.2 depend on internals of another repo.

**What I would do instead.**
- Define determinism at the boundary. The trace hash covers Laser-observable events: bytes, step codes, return values, VM-reported fuel, and lease events. Exclude addresses and heap layout.
- Before Gate 3.0, run a one-day spike: same `evalPolicy` inputs, 2 processes, ASLR on, compare transcript and fuel.
- Budget any `ibex3` changes explicitly, with sign-off from the `ibex3` owners.
- The run-to-completion design from issue 1 shrinks this surface to (input) → (result, fuel).

## 4. `machine`/`yield` should desugar to a typed state enum, not add new IR, verify, and emit concepts

**Issue.** Each part of the proposed pass already has an existing counterpart:
- An explicit state enum gets Law 3 for free, because `SecondClass` views cannot be record fields (assuming that is what second-class already means).
- `cancel_<machine>` is exactly the enum's drop glue under LLP 0014's abandonment-only `drop_fn`.
- A per-local `@cancel` requirement duplicates the type-level cancellation consumers LLP 0014 already has.

**Why it is fundamental.** It removes a second cancellation semantics and a new soundness surface, and it makes the 1,500 LOC pivot rule moot.

**What I would do instead.** Build the state-enum version first, since it is the fallback anyway. Then add `machine fn` as a front-end desugar into that enum, so `laser-verify` and `laser-emit-c` see nothing new.

## 5. Gate 3.0 is not a slice, and Phase 3 carries a feature no gate measures

**Issue.** Gate 3.0 requires:
- both platforms;
- fuel pause, park, cancel, and OOM;
- ASan/UBSan;
- cross-process DST.

That is most of the phase's infrastructure, so the gate cannot fail cheaply.

Decision 5 item 5 (Tier-0 affine `AllocCap.sub_budget`/`NetCap`) is a language-design feature that Target B does not need. Per-tenant OOM is already covered by `max_heap_bytes`, and connection buffers can use fixed caps.

**What I would do instead.**
- Gate 3.0 = sim only, one request, one run-to-completion VM call, and cancellation between states. Add os at 3.1 or 3.2.
- Move capability attenuation to its own LLP or to Phase 4.

---

## Directional choices

| Decision | My choice | Confidence |
|---|---|---|
| D1 / Q1 seam | **Option A:** pure Laser `main` with a C-ABI staticlib. Linking a Rust staticlib into a C `main` is routine: `panic=abort` or `catch_unwind` per export, plus `-lpthread -ldl -lm`. Reshape the ABI to about 6 functions with a turn-scoped call taking byte args and no resume (issue 1). Note that `ibex-embed-c` necessarily contains handwritten Rust `unsafe` at the extern boundary, so the Phase 2 "zero unsafe" headline must be re-stated honestly. | 75 |
| D2 / Q2 compiler pass | **State enum first; `machine fn` later as a desugar only** | 70 |
| D2 / Q3 concurrency | **Multi-worker non-blocking reactor** with acceptor round-robin (not `SO_REUSEPORT`), and N logical workers in sim | 65 |
| D3 cancellation | **Cancel = drop glue of the state enum.** No separate per-`_state` codegen. | 70 |
| D4 / Q4 determinism | **Boundary-transcript determinism.** Without changes to `ibex3` internals, I expect replay with heap-layout identity to fail. | 75 |
| D5 / Q5 scope | **Keep the stated exclusions, also defer capabilities, and pin VM-mode parity in the bakeoff.** Chunked encoding and `100-continue` should follow `SPEC.md`; they are not a fairness problem if the load generator never sends them. | 70 |
