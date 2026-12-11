# Panel Review — LLP 0016 (Pass 1): Neon (Independent Blind `self` Subagent)

- **Family:** Google DeepMind (Neon / Antigravity `self` subagent, `conversation://7130f232-01f2-4e56-b269-ec07fa63296a`)
- **Provider / Runtime:** Fresh blind `self` subagent (zero shared conversation context, single `read_file` of frozen input only)
- **Date:** 2026-12-11
- **Redacted:** No
- **Method:** Independent blind Pass 1 panel review over frozen [panel-input](0016-phase-3-target-b-edge-router-and-dst.pass1.panel-input.md); zero visibility into author session, codebase, or other panel seats.

---

## Fundamental Issues (Most Serious First)

### 1. The proposed 8-function `ibex-embed-c` ABI is incomplete, Law-3-unsound across `yield`, and mismatched with both `a2-edge-router` and `ibex3`

**The issue:** Four load-bearing defects sit directly in Decision 1's proposed C ABI (§1.1):
1. **Unusable `PARKED_IO` protocol:** `ibex_embed_vm_step_call_i32` can return `IBEX_STEP_PARKED_IO (2)`, yet has *no out-parameter describing what I/O operation the VM parked on* (op kind, target/key, payload, correlation ID). The host reactor literally cannot know what I/O to execute before calling `ibex_embed_vm_resume`.
2. **Data-model mismatch and missing AOT parity:** `a2-edge-router` passes structured webhook payloads/JSON into `evalPolicy` and extracts structured verdicts (`from_js`), and Gate 3.3 benchmarks against Rust-Ibex-Hybrid in both `--mode interp` and `--mode aot`. Yet the ABI only loads `.ibc` bytecode and only passes `const int32_t *args -> int32_t`—discarding the verified `IBSL v1` + `FrameBuffer` seam that Phase 2 A1 already built for this exact boundary.
3. **Memory-safety hole in `pin_bytes` + hidden GC surgery:** Passing a raw `(const uint8_t *ptr, uint32_t len)` pointing into `conn.rx_buf` (`Own[ByteBuf]`, a *growable* buffer reused across pipelined Keep-Alive reads) across a `yield` cannot be checked by Law 3 (no `Slice`/`View` may stay live across `yield`, so `conn.rx_buf` remains mutable/growable/compactable while pinned → UAF). Worse, "copy-on-promotion on reclaim" assumes `ibex-heap` already supports GC-integrated external pinned buffers that synchronously copy surviving JS references on host reclaim—which is invasive GC/VM work, not a "~180–250 LOC additive crate."
4. **Unverified resumable-VM assumption & missing panic boundary:** The RFC observes that `a2-edge-router/hybrid` uses synchronous `set_fuel_budget` + `call_value`, yet assumes `ibex-vm` supports cooperative mid-call pause/resume across fuel slices and `HostPromise` I/O, and omits `catch_unwind`/abort guards on `extern "C"` entry points.

**Why it is fundamental:** This 8-function seam is the architectural spine for Gates 3.0–3.3. If it cannot express `evalPolicy`'s real inputs/outputs, cannot describe parked I/O, requires unbudgeted `ibex-vm`/`ibex-heap` surgery, or cannot run `--mode aot`, Gate 3.0 will either test a synthetic toy contract unrelated to Target B or stall on upstream VM rewrites.

**What to do instead:**
- Replace `int32_t *args` + raw `pin_bytes` with Phase 2 A1's **single-owner `FrameBuffer` / `HostArenaLease` + `IBSL v1` (or fixed typed call frame)** boundary: Laser moves *exclusive ownership* of an immutable, non-moving request buffer into the VM lease (never a raw pointer into growable `rx_buf`) and reclaims ownership back on completion/abandonment.
- Add an explicit `IbexIoRequest` out-struct to `step`/`resume`—and verify *first* in Gate 3.0 whether `ibex-vm` already supports resumable fuel-pause and `HostPromise` parking without deep VM surgery (if not, either scope that upstream VM work explicitly or keep `evalPolicy` single-turn fuel-bounded for Target B).
- Support loading both `.ibc` and precompiled `ibex-aot` modules in the template constructor so Gate 3.3 `--mode aot` comparisons are apples-to-apples, and guard every `extern "C"` function with `catch_unwind` + explicit error codes.

---

### 2. A singular thread-local `IbexEmbedVm` per reactor worker contradicts cooperative multiplexing of paused/parked JS turns (and breaks 1-thread DST)

**The issue:** Decision 2 (§1.2) pairs a `Pool[ConnMachine]` of many concurrent connections per worker (and *all* connections on a single thread in `--platform=sim`) with a **singular** "thread-local `IbexEmbedVm` shell", while Decision 1 and Gates 3.0/3.2 require connections to yield mid-VM-turn on `IBEX_STEP_PAUSED_FUEL` and `IBEX_STEP_PARKED_IO`.

**Why it is fundamental:** One `IbexEmbedVm` instance cannot simultaneously retain a paused/parked JS call stack and heap state for Connection A while executing `evalPolicy` for Connection B. You get a forced trilemma:
- Reusing the singular VM corrupts Connection A's parked state (unsound).
- Serializing VM access behind a per-worker queue means `IBEX_STEP_PAUSED_FUEL` yields zero concurrency between JS turns and `IBEX_STEP_PARKED_IO` head-of-line-blocks *every* other connection on that worker (and the *entire* simulated world in 1-thread DST!).
- Silently giving every connection in `Pool[ConnMachine]` its own VM explodes peak RSS past Rust-Ibex-Hybrid's `9.1 MiB` (8 VMs) as soon as connection count scales.

**What to do instead:** Make VM shells an explicit, bounded **`Pool[VmSlot]`** (fixed capacity `K` per worker, e.g. `K = 1..2` per worker in 8-worker OS mode and `K = 4..8` in 1-thread DST) acquired as a **`LinearProtocol` `VmLease`** with `@cancel(abandon_and_return_vm)` and a bounded wait-queue (with explicit backpressure/timeout on exhaustion). Add a mandatory **2-connection concurrent VM pause/park test** to Gate 3.0 proving Connection B completes while Connection A is paused/parked or abandoned mid-turn.

---

### 3. Multi-threaded `SO_REUSEPORT` + raw C atomics undermines BOTH unified DST coverage and the 8-connection Keep-Alive bakeoff (and leaves per-request VM reset cost unresolved)

**The issue:** Production (`--platform=os`) runs `N` OS threads accepting via `SO_REUSEPORT`, coordinating shared per-tenant rate limits via C11 atomics (`std::sync`), and handling cross-thread `POST /__shutdown` draining—while DST (`--platform=sim`) runs a single-threaded event loop. Separately, §1.1 quotes `~33 µs` for `ibex_embed_vm_reset` (`reset_from_template`), while §1.2 notes Rust-Ibex-Hybrid hits `175k req/s` across 8 threads—which is only **`~45.7 µs` total per request per worker**.

**Why it is fundamental:** Three concrete failures converge on Gates 3.2 and 3.3:
1. **Severe load skew on the exact Gate 3.3 benchmark:** Gate 3.3 runs **`8` concurrent long-lived Keep-Alive connections** across `N = 8` workers. `SO_REUSEPORT` hashes 4-tuples pseudo-randomly into 8 listening sockets; by balls-into-bins, ~37% of workers sit idle while 1–2 workers receive 2–3 connections, causing a 2×–3× straggler penalty on throughput and p99 latency unrelated to Laser's performance. (Naive `epoll_wait` + `EAGAIN` also adds syscall overhead per Keep-Alive turn relative to 1-conn-per-thread blocking `read`/`write` unless opportunistic non-blocking I/O is used.)
2. **DST blind spot on real production concurrency:** Cross-worker atomic rate-limit races (window resets/TOCTOU) and cross-worker graceful shutdown draining (`POST /__shutdown` received on worker `i` stopping workers `0..N-1`) exist only in `--platform=os` and are never exercised by a 1-thread `--platform=sim`.
3. **Unaccounted VM reset budget:** If Laser calls `33 µs` `reset_from_template` on every request while Rust-Ibex-Hybrid reuses its worker VM across clean turns (resetting only on error/OOM/tenant switch), Laser loses >70% of its latency budget immediately. Conversely, if *both* reset every request, >70% of the bakeoff measures Rust's `ibex-vm` reset rather than Laser's host stack.

**What to do instead:**
- **Drop `SO_REUSEPORT`** in favor of one lightweight accept loop handing FDs **deterministically round-robin** across the `N` workers (via non-blocking ring/pipe), guaranteeing exact 1-connection-per-worker balance on Gate 3.3.
- **Simulate `N` virtual workers inside `--platform=sim`** (same single-threaded deterministic priority queue stepping `N` virtual worker reactors with seeded interleavings, simulated shared rate-limit state, and cross-worker `/__shutdown` broadcast) so DST genuinely validates the multi-worker design.
- **Audit and match `a2-edge-router/hybrid`'s exact per-request VM lifecycle** (clean reuse vs. per-request reset) before locking Gate 3.3.

---

### 4. Coupling Target B to a compiler `machine`/`yield` transform (whose `_state`-only cancellation model is unsound on branch merges) plus Tier-0 `AllocCap` attenuation is unnecessary compiler risk

**The issue:** Decisions 2, 3, and 5 bundle two major compiler/type-system features into the critical path of Target B:
1. **Unsound `_state`-only cancellation in `machine fn` lowering (§1.3):** Switching only on `f->_state` inside `cancel_<machine>` cannot determine which `LinearProtocol` or `AffineRaii` locals are initialized and unmoved when two control-flow paths with different live sets merge before a `yield` (e.g., an error response path that never acquired `HostArenaLease`/`VmLease` vs. a happy path that did, or conditional moves inside a Keep-Alive loop). Making this sound requires either per-slot drop/init flags or typestate-uniform merge checking in `laser-verify`—turning "flat coroutine lowering" into a nontrivial compiler verification problem.
2. **Premature Tier-0 `AllocCap.sub_budget` attenuation (§1.5):** Returning sub-budget bytes to a parent `AllocCap` across concurrent connections when connections close or are abandoned (essential to survive Gate 3.2's 10,000-connection no-restart sweep) requires shared mutable budget accounting + cancellation return hooks, not simple affine value splitting—and Target B's memory is already bounded by `Pool` capacity plus max header/body caps.

**Why it is fundamental:** Target B has **one** connection state machine (~5–6 states). Designing a coroutine compiler pass *before* the runtime I/O, VM-lease, and cancellation semantics are proven on a live target compounds compiler-lowering bugs with FFI/reactor/DST bugs—which Gate 3.0's own fallback rule (§2, line 122) implicitly acknowledges.

**What to do instead:**
- **Make Gate 3.0's fallback the primary path for Gates 3.0–3.2:** represent `ConnMachine` as an **explicit typed state-machine `enum ConnState` + pure `fn step(conn, IoResp) -> IoReq` + explicit `@cancel` handler**. Law 3 holds automatically with zero new CFG liveness pass (since `Pool[Conn]` cannot contain `SecondClass*` views), and cancellation is 100% sound by construction because each enum variant holds the *exact* `LinearProtocol` tokens (`TcpSocket`, `HostArenaLease`, `VmLease`) live in that state.
- Once Target B and DST are green, add `machine fn`/`yield` cleanly as a verified syntactic desugaring *directly into* that proven typed state-machine representation (Gate 3.4 or Phase 4).
- Defer Tier-0 `AllocCap.sub_budget` language machinery; use a plain runtime byte-budget counter with `@cancel` return hooks in Phase 3.

---

### 5. Decision 4's external-only `ibex3` determinism plan cannot eliminate upstream non-determinism and overclaims bit-identical heap layouts

**The issue:** §1.4 asserts that `ibex-embed-c` can achieve cross-process "bit-identical VM steps, GC cycles, heap layouts, and response byte streams" by injecting `HostClock`/`HostRng`, clearing `deadline`, and—"if any `HashMap` seed leak breaks cross-process determinism"—replacing that map's hasher "in `ibex-embed-c` or isolat[ing] it explicitly."

**Why it is fundamental:**
1. **An external wrapper crate cannot swap `std::collections::HashMap` hashers inside `ibex-vm`, `ibex-heap`, or `RealmTemplate`.** Fixing process-random SipHash requires patching upstream `ibex3` crates.
2. **Key non-determinism vectors are omitted:** Under ASLR, raw pointer addresses change every OS process—breaking any pointer-keyed hash/sort in GC root sets, shape/IC caches, or identity hashes, and making literal "bit-identical heap layouts" impossible wherever raw pointers exist in heap structures. Direct `Instant::now()`/`SystemTime::now()` calls inside VM/GC/AOT internals, background GC/compiler threads, and process-global mutable caches (`OnceLock` interners / template ID counters) can also silently break cross-process or repeated-run replay.

**What to do instead:**
- Narrow the DST replay invariant to **canonicalized observable trace hashes** (event sequence, virtual timestamps, response bytes, status codes, fuel spent, GC cycle counts—not raw heap byte layouts).
- Explicitly budget a Gate 3.0 **upstream `ibex3` determinism audit/patch** (deterministic hasher feature flag on internal maps, zero direct wall-clock/OS-RNG calls, zero pointer-address ordering, single-threaded GC mode, and zero cross-run process-global mutable state).

---

## Directional Option Choices & Confidences

1. **Decision 1 / Q1 (`ibex-embed-c` + pure Laser `main` vs. thin Rust `main`, and ABI shape):**
   - **Choice:** **Option A (pure Laser `main` + narrow C-ABI `ibex-embed-c`)**, **with a redesigned ABI** using Phase 2 A1's single-owner `FrameBuffer`/`HostArenaLease` + `IBSL v1` (or fixed typed call frame), an `IbexIoRequest` out-struct on `PARKED_IO`, `ibex-aot` template loading, and `catch_unwind` guards. Use `cdylib` (`.so`/`.dylib`) in dev mode if linking a multi-MB Rust `staticlib` blows the `< 200 ms` incremental rebuild target (keeping `staticlib` for release), and retain Option B (≤ 40 LOC Rust `main()` shim) strictly as the 1-day CRT-conflict fallback.
   - **Confidence:** **85 / 100**

2. **Decision 2 & 3 / Q2 (Flat `machine fn` + `yield` compiler lowering vs. explicit typed state-machine enum + `@cancel`):**
   - **Choice:** **Explicit typed state-machine `enum` + `fn step` + `@cancel` first** for Gates 3.0–3.2 (and defer Tier-0 `AllocCap.sub_budget` attenuation to a simple runtime budget counter); land flat `machine fn`/`yield` afterward as a verified desugaring into that exact proven state-machine representation once the runtime/FFI/DST protocol is stable.
   - **Confidence:** **88 / 100**

3. **Decision 2 / Q3 (Thread-per-core `epoll`/`kqueue` reactor vs. single-threaded first):**
   - **Choice:** **Multi-worker (`N` reactors) IS required for Gate 3.3** to match an 8-thread Rust-Ibex-Hybrid on an 8-connection CPU-bound workload, **but replace `SO_REUSEPORT` with deterministic round-robin FD handoff from 1 accept loop**, replace the singular thread-local VM with a **bounded `Pool[VmSlot]` + `VmLease`**, and **model `N` virtual workers inside `--platform=sim`** so DST exercises multi-worker shutdown and rate-limit interleavings. (Build Gate 3.0–3.1 single-worker first, then enable round-robin multi-worker for Gate 3.2/3.3.)
   - **Confidence:** **90 / 100**

4. **Decision 4 / Q4 (`ibex3` determinism under DST):**
   - **Choice:** **Canonicalized observable-trace determinism + explicit upstream `ibex3` determinism feature/patch** (deterministic map hashers, zero direct wall-clock/pointer-order/background-thread/global-cache leaks), gated by the 50-run cross-process replay check in Gate 3.0.
   - **Confidence:** **86 / 100**

5. **Q5 (Phase-3.0 Gate & Target B Scope / Bakeoff Fairness):**
   - **Choice:** **Do NOT add `Transfer-Encoding: chunked` or `Expect: 100-continue`** unless `a2-edge-router/hybrid/SPEC.md` requires them (keeping clean rejection for anti-smuggling). **DO add three load-bearing parity items to Gates 3.0/3.3:** (a) **`ibex-aot` mode support** in `ibex-embed-c` (or strict interp-vs-interp and aot-vs-aot parity), (b) **matching `a2-edge-router/hybrid`'s exact per-request VM reuse vs. reset semantics**, and (c) **a 2-connection concurrent VM-pause/park + cancel test in Gate 3.0** validating `VmLease` multiplexing.
   - **Confidence:** **87 / 100**
