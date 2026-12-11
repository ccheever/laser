You are one reviewer on a 5-seat Pass 2 panel reviewing a revised RFC. Do not spawn agents, clone anything, run remote commands, or edit files. Read only.

IMPORTANT: you have no tools in this session (or must not invoke tools/emit XML tool tags). Review strictly from the frozen document text below.

---
<a id="llp-0016-phase-3-target-b-edge-router-and-dst"></a>

# LLP 0016: Laser v2 Phase 3 — Target B (`a2-edge-router`), Explicit Typed State Machines, & Multi-Worker Deterministic Simulation (DST)

**Type:** RFC
**Status:** Draft
**Systems:** Language, Compiler, Sunfish, Pilot, Interop, Verification, Runtime
**Author:** Antigravity, requested by ccheever
**Date:** 2026-12-11
**Revision:** 2026-12-11, revised after 5-seat blind panel Pass 1 (`Astra gpt-6-astra max`, `Fable claude-fable-5-1 xhigh`, `Opus claude-opus-5-5 xhigh`, `Grok grok-4.7 xhigh`, `Neon blind self`; §4): inverted Decision 2 to make explicit typed state-machine `sum`/`record` + dependency-ordered `@cancel` the primary Phase-3 path (deferring compiler `machine fn`/`yield` desugaring until a second state machine demands it), simplified Decision 1 to a synchronous run-to-completion `ibex-embed-c` C ABI matching `a2-edge-router/hybrid`'s real `evalPolicy` + warm VM reuse + `catch_unwind` guards (deferring resumable `PARKED_IO` / `VmLease` pooling to a dedicated future turn-protocol RFC), replaced `SO_REUSEPORT` with deterministic round-robin acceptor handoff to `N` plain-value workers simulated together inside `--platform=sim`, narrowed Decision 4 to canonicalized boundary-trace determinism + explicit Gate-3.0 50-run cross-process audit, cut Tier-0 `AllocCap` attenuation from Phase 3, fixed dependency-ordered abandonment cancellation, and split Gate 3.0 into a true single-mechanism sim-only vertical slice.
**Related:** LLP 0011, LLP 0011.000, LLP 0014, LLP 0015, [NOT-DOING](../rules/NOT-DOING.md). Reviews: Pass 1 ([input](reviews/0016-phase-3-target-b-edge-router-and-dst.pass1.panel-input.md), [Astra](reviews/0016-phase-3-target-b-edge-router-and-dst.pass1.astra.md), [Fable](reviews/0016-phase-3-target-b-edge-router-and-dst.pass1.fable.md), [Opus](reviews/0016-phase-3-target-b-edge-router-and-dst.pass1.opus.md), [Grok](reviews/0016-phase-3-target-b-edge-router-and-dst.pass1.grok.md), [Neon](reviews/0016-phase-3-target-b-edge-router-and-dst.pass1.neon.md)).

## Summary

[observed] Phase 2 (Target A — `ibex3` integration, commits `8a0cf434`..`277c7b33` + `LaserPool` SBO) completed all four milestones against live `ibex3` (`expo/ibex3`) with zero handwritten Rust `unsafe` in Target A wrappers, zero `raw` lines in Beam, and zero observed traps across 20,000+ fuzzed inputs:
- **A0 ([target_a0_link](../targets/target_a0_link)):** Class-1 safe Rust FFI wrapper + portable C11 + `laserc` byte-identical freshness gate.
- **A1 ([target_a1_seam](../targets/target_a1_seam)):** `IBSL v1` + portable `v128` `is_ascii_simd` + Class-2 single-owner `FrameBuffer`/`HostArenaLease` typestate wrappers (`56/56` checks elided, `0 LASER_TRAP_*`, **`0.730×` Rust** on `is_ascii_simd`, **`0.853×` Rust** on `validate_ibsl_v1`, `0/10,000` parity diffs, ASan+UBSan + `mem::forget` + `gc_stress` clean).
- **A2 ([target_a2_ibc](../targets/target_a2_ibc)):** Full 147-opcode `.ibc` v2 header + decoder + Stage 2b `Pool[BlockState]` CFG verifier (`0 LASER_TRAP_*` in `ibc_header.c` and `ibc_decode.c`, `0/10,000` fuzz diffs, **`0.761×` Rust** on Bucket 1 Leaf/Arena and **`0.944×` Rust** on Bucket 2 Pool+CFG after adding 2 KiB stack SBO + lazy bump allocation to `LaserPool`).
- **A3 ([target_a3_dispatch](../targets/target_a3_dispatch)):** `--emit-inline-header` `no_gc` arithmetic/comparison/`IncAndJLessN` dispatch slice (`0 LASER_TRAP_*` in handler bodies, `0` non-inlined calls in `-O3` asm, identical `7` spills/`8` reloads to hand-written C, **`0.996×–1.006×` C** on `m-loop` and **`0.998×–1.002×` C** on `j1-arith`, ASan+UBSan + Law-3 `LSR1006` clean).
- **Opt-in `ibex3` branch (`feat/laser-phase2-optin`):** Wired `ibex-vm` (`laser-arith-dispatch`), `ibex-seam` (`laser-seam`), and `ibex-bc` (`laser-bc-verify`) strictly behind opt-in Cargo features (`108/108` unit tests passing both with defaults and with Laser features enabled).

[inferred] **Scope of this RFC:** Phase 3 moves Laser from **embedding inside Rust/C subsystems (Target A)** to **owning the entire native host application layer paired with `ibex3` (Target B: `a2-edge-router`)**, following four focused, one-mechanism-per-gate milestones (3.0 → 3.1 → 3.2 → 3.3) converged across all 5 panel seats:
1. **Explicit typed connection state machine + dependency-ordered cancellation** in `Pool[Conn]` (Law 3 enforced automatically because `SecondClass*` views cannot live inside record/sum fields; compiler `machine fn`/`yield` desugaring deferred until a second state machine requires it).
2. **Narrow synchronous run-to-completion `ibex-embed-c` staticlib** driven by pure Laser `main`, matching `a2-edge-router/hybrid`'s real `evalPolicy` contract, warm VM reuse, and fault-only `RealmTemplate` reset (with explicit `catch_unwind` FFI guards and honest reporting of the narrow Rust FFI shim).
3. **Plain-value worker reactors** (`N = min(8, cores)` OS threads fed round-robin by 1 acceptor in `--platform=os`, and `N` logical workers interleaved inside 1 deterministic scheduler in `--platform=sim`) sharing an explicit platform-abstracted rate-limiter interface.
4. **Canonicalized boundary-trace DST** verified by a Gate-3.0 50-run cross-process determinism spike before any `ibex3` internals are touched.

---

## 1. Revised Architectural Decisions (Post-5-Seat Panel Convergence)

### 1.1 Decision 1 — Host Entry Point & Synchronous `ibex-embed-c` Boundary (5/5 Option A + Synchronous Run-to-Completion ABI)

[observed] `ibex3`'s `a2-edge-router/hybrid/src/main.rs` (757 LOC) initializes one `Vm` per worker, calls `evalPolicy(tenantId, eventCode, amount)` **synchronously** via `set_fuel_budget(100_000)` + `call_value`, and converts the packed `i32` return value (`bit 0 = allow`, `bits 31..1 = fee`). It never parks mid-turn on host I/O, never resumes a fuel-paused call, and **reuses the warm `Vm` across keep-alive requests** (avoiding the ~33 µs `reset_from_template` cost on the 46 µs/req hot path!).

[inferred] **Settled Design (Option A — Pure Laser `main` Linking Narrow `ibex-embed-c` Staticlib):**
- Add a ~180–220 LOC additive Rust `staticlib` crate `ibex-embed-c` (with `catch_unwind` / `panic=abort` boundary guards on **every** `extern "C"` export so panics never unwind across FFI; honestly reported as the sole handwritten Rust FFI shim in `laser audit`) exposing strictly **6 synchronous C ABI functions**:
  1. `ibex_embed_template_new(const uint8_t *ibc, size_t len, uint32_t det_seed, const IbexEmbedAotTable *aot_opt, IbexEmbedTemplate **out) -> int32_t` — verifies `.ibc`, registers optional `ibex-aot` function table (`NULL` for `--mode interp`, non-null for `--mode aot` parity), captures locked-down `RealmTemplate`, and seeds deterministic `HostClock`/`HostRng` when `det_seed != 0`.
  2. `ibex_embed_vm_new(const IbexEmbedTemplate *tmpl, uint32_t max_heap_bytes, uint64_t fuel_budget, IbexEmbedVm **out) -> int32_t` — allocates one worker `Vm` shell initialized from `tmpl`.
  3. `ibex_embed_vm_call_bytes(IbexEmbedVm *vm, uint32_t fn_slot, const uint8_t *in_ptr, uint32_t in_len, uint64_t fuel_budget, uint8_t *out_ptr, uint32_t out_cap, uint32_t *out_len, uint64_t *out_fuel_spent) -> int32_t` — executes one synchronous **run-to-completion** call (supporting both compact typed frames like `(tenant_id, event_code, amount) -> (allow, fee)` and arbitrary byte/JSON payloads without limiting callers to `i32`), returning `IBEX_CALL_OK (0) | IBEX_CALL_OOF (1) | IBEX_CALL_OOM (2) | IBEX_CALL_ERR (3)`.
  4. `ibex_embed_vm_reset(IbexEmbedVm *vm, const IbexEmbedTemplate *tmpl, uint64_t fuel_budget) -> int32_t` — in-place `reset_from_template` invoked **ONLY on fault** (fuel exhaustion, OOM, uncaught exception, or template change) — **never** on the clean keep-alive fast path!
  5. `ibex_embed_vm_force_gc(IbexEmbedVm *vm, uint64_t *out_gc_count) -> int32_t` — deterministic GC hook invoked by `--platform=sim` on `buggify("gc_tick")` events to stress GC survival reproducibly.
  6. `ibex_embed_vm_free` / `ibex_embed_template_free`.
- **Dev incremental link speed:** Link `ibex-embed-c` as a prebuilt `cdylib` (`.so`/`.dylib`) in `--dev` mode if staticlib linking pushes incremental rebuilds past `< 200 ms`, keeping `staticlib` for `--release` binaries.
- **Explicit fallback (Option B):** Retain a `<= 40` LOC Rust `main()` shim strictly as a 1-day safety valve if Rust CRT/allocator linking conflicts arise on pure Laser `main`.
- **Resumable mid-turn `PARKED_IO` / `VmLease` pooling deferred cleanly:** Because `a2-edge-router` never needs mid-turn host-I/O parking and `ibex-vm` does not yet expose a multi-turn `IbexEmbedTurn*` + `IbexIoRequest` protocol, mid-turn VM suspension and `Pool[VmSlot]`/`VmLease` multiplexing move to a dedicated post-Target-B RFC once a workload actually requires async JS host calls.

### 1.2 Decision 2 — Explicit Typed State Machine + Dependency-Ordered Cancellation (5/5 Unanimous Panel Inversion!)

[inferred] All 5 panel seats unanimously recommended inverting Pass 1's default: **do NOT put a compiler `machine fn`/`yield` lowering pass on Target B's critical path.**
- **Primary Phase-3 Design:** Express `ConnMachine` directly as a typed Laser `record` + explicit `ConnPhase` state tag + pure `fn step_conn(inout conn: ConnMachine, in ev: IoEvent) -> IoAction` + explicit **`cancel_conn(move conn)`** (using LLP 0014's existing compositional linearity and `LaserLayoutDesc.drop_fn` abandonment hook!).
- **Why this is strictly better for Phase 3:**
  1. **Law 3 holds automatically with zero new compiler CFG pass:** `record`/`sum`/`Pool` fields already forbid `SecondClass*` views (`Slice`/`MutSlice`/`View`), so views can never escape across `step_conn` calls by construction.
  2. **Zero branch-merge drop-flag soundness bugs:** Each state explicitly tracks owned fields, eliminating the unsound `_state`-only cancellation bug caught by Neon (#4) and eliminating duplicate `@cancel` syntax caught by Opus (#4).
  3. **Dependency-ordered abandonment cancellation (Astra #1, 99/100):** Whenever a connection is cancelled/abandoned (including during OOM), cancellation MUST run in strict **reverse dependency order** without allocating: (1) reset/release any active VM state or foreign references first, (2) close `TcpSocket` linear token, (3) release backing `Own[ByteBuf]` buffers last — never freeing backing storage while any foreign handle still references it!
- **Future `machine fn`/`yield` desugaring:** Deferred until a second or third state machine exists, at which point `machine fn` will lower strictly as a front-end desugaring into this exact proven typed state-machine representation (`laser-verify` and `laser-emit-c` see zero new primitives).

### 1.3 Decision 3 — Plain-Value Multi-Worker Reactors with Round-Robin Acceptor Handoff & Multi-Worker DST (5/5 Convergence)

[inferred] Every panel seat identified the two critical flaws in Pass 1's concurrency model: (a) 8 `SO_REUSEPORT` listeners hash 8 Keep-Alive connections unevenly (~3 idle workers, 2–3× straggler skew on Gate 3.3), and (b) thread-local VMs + single-worker `--platform=sim` left the only cross-connection state (rate limits + `/__shutdown` broadcast) completely untested by DST.

**Settled Design:**
- **Worker as a plain value (zero globals, zero thread-locals — Fable #4):** `WorkerState` holds its own `Pool[ConnMachine]`, reactor handle, and warm `IbexEmbedVm` shell.
- **Deterministic Round-Robin Acceptor Handoff (no `SO_REUSEPORT`):** One lightweight acceptor hands accepted FDs deterministically round-robin (`next_worker = (next_worker + 1) % num_workers`) via non-blocking pipe/ring to `N = min(8, cores)` workers — guaranteeing exact 1-connection-per-worker balance on Gate 3.3's 8-connection Keep-Alive workload!
- **Platform-abstracted shared rate limits & shutdown flag:** Rate-limit checks (`try_acquire_rate_limit(tenant_id)`) and graceful shutdown broadcast sit behind the platform interface:
  - `--platform=os`: 64B cache-line-padded C11 atomics (`< 40` LOC audited helper, also covered by a dedicated multi-threaded stress test).
  - `--platform=sim`: runs **`N` logical `WorkerState` instances interleaved inside ONE single-threaded deterministic priority queue** (seeded interleavings across workers, shared simulated rate-limit counters, and cross-worker `/__shutdown` broadcast!) — so DST genuinely exercises multi-worker races and shutdown draining!
- **Opportunistic non-blocking I/O:** On `--platform=os`, attempt non-blocking `read`/`write` directly before arming `epoll`/`kqueue` to avoid redundant syscalls on saturated Keep-Alive loops.

### 1.4 Decision 4 — Canonicalized Boundary-Trace Determinism + Explicit Gate-3.0 Spike (4/5 Convergence)

[inferred] Per Opus (#3), Fable (#4), Grok (#4), and Neon (#5), **bit-identical heap layouts across OS processes are impossible under ASLR** and chasing internal `HashMap` hashers blindly inside an external crate is architecturally unsound.

**Settled Design:**
- **Exact Determinism Oracle (Boundary-Trace Hash):** BLAKE3 hash over Laser-observable boundary events only: virtual timestamp, worker ID, connection event kind, response byte stream, HTTP status codes, VM call status, VM-reported `fuel_spent`, and GC cycle count — explicitly excluding raw addresses and internal heap bytes.
- **Mandatory Gate-3.0 Day-1 Determinism Spike:** Before writing router logic, execute 50 cross-process runs (ASLR ON, same seed, identical `evalPolicy` + fault sequences) through `ibex-embed-c` with injected `HostClock::Callback`, deterministic SplitMix64 `HostRng`, and `deadline = None`.
  - If 50/50 runs already produce bit-identical boundary-trace hashes (likely for `evalPolicy` + deterministic fuel/nursery thresholds), **zero `ibex-vm`/`ibex-heap` patches are needed**.
  - If any internal `HashMap` seed or GC trigger leaks into boundary trace order or fuel counts, explicitly budget a targeted opt-in `det-hash` / deterministic-GC patch on `ibex3`'s `feat/laser-phase2-optin` branch before advancing past Gate 3.0.

### 1.5 Decision 5 — Minimal Phase-3 Compiler Scope & Bakeoff Fairness Rules

**Adding in Phase 3 (strictly minimal):**
1. **`FixedArray[T, N]` stack arrays & `Own[ByteBuf]` growable owned byte buffer** (for `conn.rx_buf`, `conn.tx_buf`, SHA-256 64B blocks, and fixed scratch — zero `raw` in app code).
2. **Certified Tier-1 sans-I/O modules:** `http1_parse.lsr` (exact `a2-edge-router/hybrid/SPEC.md` compliance, including chunked transfer encoding & `Expect: 100-continue` if present in `smoke.mjs`/SPEC, plus strict anti-smuggling checks), `hmac_sha256.lsr` (RFC 4231 + constant-time `ct_eq`), and `webhook_json.lsr` (JSON field extractor + compact RFC-8259 response formatter).
3. **Swappable Platform ABI (`--platform=sim` first, then `--platform=os`):** narrow C11 runtime implementations (`platform_sim.c`: N-worker deterministic priority queue, virtual time, 1-byte TCP splits, `buggify`, `assert_sometimes!` counters; `platform_os.c`: `epoll`/`kqueue` + round-robin acceptor + padded atomic rate limits).

**Explicitly Deferred Out of Phase 3 (per panel consensus):**
- **Compiler `machine fn`/`yield` lowering** (deferred until ≥ 2 distinct state machines motivate syntax sugar).
- **Tier-0 affine `AllocCap.sub_budget`/`NetCap` language machinery** (Opus #5, Fable #2, Neon #4 — use plain runtime connection/buffer byte caps + `max_heap_bytes` in Phase 3; design full capability attenuation in its own focused LLP later).
- **Mid-turn VM `PARKED_IO` / `resume` / `VmLease` pooling** (deferred until an async-JS workload needs host-settled promises mid-turn).
- **TLS / HTTP/2 / HTTP/3**, **Copy-and-Patch dev JIT** (only if Clang `-O0` + `lld` misses `< 200 ms` dev incremental), and **Phase 4 TCB closure** (Lean 4 witness checker, Z3 `SAT_A`/`SAT_M`, Core-C lift-back, Alive2).

**Bakeoff Fairness Contract (Gate 3.3):**
- **Primary gating comparison is apples-to-apples:** Laser (`--mode interp`) vs. `a2-edge-router/hybrid --mode interp` and `a2-edge-router/go` on identical Linux hardware using the exact C11 Keep-Alive load generator (`20,000` reqs, `8` connections, median-of-5).
- **AOT parity:** If `ibex-embed-c` wires `IbexEmbedAotTable` cleanly, benchmark Laser `--mode aot` vs. Hybrid `--mode aot` side-by-side; otherwise report Hybrid `--mode aot` transparently as informational rather than failing an interp-only build against AOT (Grok #5, Fable #4, Opus #2).
- **Warm VM reuse parity:** Both Laser and Hybrid reuse warm worker VMs on clean requests and reset only on fault (`evalPolicy` executed inside `ibex3` on every valid webhook request).

---

## 2. Four Single-Mechanism Milestones (Mirroring Phase 2's A0 → A3 Discipline)

### Gate 3.0 — Sim-Only Vertical Slice & Determinism Spike (ONE Mechanism!)
- **What:** Build `ibex-embed-c` (6 synchronous functions + `catch_unwind`), `FixedArray[T, N]` + `Own[ByteBuf]`, `--platform=sim` (1 worker first), and a minimal explicit-enum `ConnMachine` that accepts 1 simulated request, executes synchronous `evalPolicy` in live `ibex3`, and tests cancellation/abandonment at **every** state (`ReadHead`, `ReadBody`, `VmFaultReset`, `WriteResp`) under Clang ASan+UBSan (`0` leaks, `0` UAF, dependency-ordered cleanup verified).
- **Mandatory Spike:** Run the 50-process ASLR-on cross-process determinism check on boundary-trace hash (events, responses, `fuel_spent`, GC count).
- **Stop/Pivot Rule 3.0:** If pure Laser `main` linking `libibex_embed_c.a` hits unresolved Rust CRT/allocator conflicts after 1 day, pivot immediately to Decision 1 Option B (`<= 40` LOC Rust `main()` shim).

### Gate 3.1 — Verified Tier-1 Sans-I/O Kernels (`http1_parse`, `hmac_sha256`, `webhook_json`)
- **What:** Implement and verify all Target B hot-path byte/crypto/JSON kernels in pure Beam (`0` `raw` lines).
- **Exit gate:** `100%` Tier-1 bounds/overflow check deletion (`0 LASER_TRAP_*` in hot loops), 3-arm parity (`-O3 == ASan/UBSan == Pilot`), RFC 4231 HMAC-SHA256 vectors, and 10,000-case differential fuzz parity against `a2-edge-router/hybrid` (`0` disagreements, `0` traps).

### Gate 3.2 — Full Target B (`a2-edge-router`) on Multi-Worker `--platform=sim` DST Swarm
- **What:** Wire the complete `a2-edge-router` spec (`GET /health`, `POST /__shutdown`, `POST /webhook/{alpha,beta,gamma,delta}`) over **`N = 8` logical `WorkerState`s** inside `--platform=sim`'s single-threaded deterministic scheduler.
- **Exit gate:**
  - `1,000` seeded DST runs injecting 1-byte TCP splits, Keep-Alive pipelining, half-closed sockets, disconnects at every state, `buggify("gc_tick")`, tenant fuel exhaustion, OOM fault resets, concurrent cross-worker `delta` rate-limit races (limit = 3), and cross-worker `/__shutdown` broadcast.
  - **100% bit-identical cross-process boundary-trace hash** on identical seeds.
  - **`assert_sometimes!` ledger** proving every fault/error path (`401`, `400`, `429`, `404`, partial split, fuel OOF + reset, OOM + reset, mid-flight cancel, shutdown drain) fired in the swarm.
  - **No-restart leak sweep:** `0` leaked sockets, `0` leaked `Pool[ConnMachine]` slots, `0` ASan/UBSan findings after 10,000 simulated connections.

### Gate 3.3 — `--platform=os` Multi-Worker Reactor & Same-Host Bakeoff vs. Go & Rust-Ibex-Hybrid
- **What:** Implement `platform_os.c` (`N = min(8, cores)` threads, round-robin acceptor FD handoff, opportunistic non-blocking I/O + `epoll`/`kqueue`, 64B-padded atomic rate limits + direct parallel stress test) and pass `bench/go-vs-ibx/track2/a2-edge-router/smoke.mjs` verbatim.
- **Exit bars (same Linux host, `20,000` reqs, `8` Keep-Alive conns, median-of-5):**
  - **Throughput & p99 latency:** Beat same-host Go (`> 1.3×` req/s, `< 0.7×` p99) and match/beat same-host Rust-Ibex-Hybrid `--mode interp` (`>= 0.95×` req/s, `<= 1.05×` p99), with `--mode aot` reported side-by-side (or matched apples-to-apples if wired).
  - **Build latency (Laser-clean against cached `ibex-embed-c`):** `< 2 s` release (`-O3`), `< 200 ms` dev incremental (`-O0` + `lld` + Sunfish early cutoff).
  - **Disk & footprint:** `< 50 MiB` Sunfish cache, `<= 1.0×` Rust-Ibex-Hybrid stripped binary size & peak RSS.
  - **Honest audit (`laser audit`):** `0` `raw` lines in Beam app code, `0` blocking libc I/O on fueled paths, explicit LOC accounting for `platform_os.c` + `ibex-embed-c` (including its `extern "C"` Rust `unsafe` boundary) vs. `a2-edge-router/hybrid`'s 757 LOC Rust host.

---

## 3. Panel Review Dispositions — Pass 1 (5 Blind Seats: Astra, Fable, Opus, Grok, Neon)

### 3.1 Convergence Summary
- **Panel:** `Astra (gpt-6-astra max)` · `Fable (claude-fable-5-1 xhigh)` · `Opus (claude-opus-5-5 xhigh)` · `Grok (grok-4.7 xhigh)` · `Neon (blind self)` — **Pass 1**
- **Direction:** Strong 5/5 convergence on Target B, Option A (pure Laser `main` + narrow C staticlib), explicit typed state machine first, multi-worker round-robin reactor, and narrowed boundary-trace DST.

| # | Fundamental Issue Raised | Seats | Disposition Applied |
|---|---|---|---|
| **1** | **Explicit state enum first (invert Decision 2 default):** Don't block Target B on a compiler `machine fn`/`yield` lowering pass; Law 3 holds automatically on typed state structs, and `_state`-only cancel is unsound on branch merges. | **5 / 5** (Astra 86, Fable 75, Opus 70, Grok 81, Neon 88) | **Adopted (§1.2):** Explicit `ConnPhase` + `step_conn` + `cancel_conn` is primary; `machine fn`/`yield` deferred to a later desugaring pass. |
| **2** | **Synchronous `evalPolicy` + warm VM reuse (fix VM multiplexing & 33 µs reset contradiction):** 1 VM/worker cannot hold multiple parked turns, `PARKED_IO` lacked an `IbexIoRequest` out-struct, `ibex-vm` mid-call parking is unverified & unused by `a2-edge-router`, and 33 µs per-request reset blows the 46 µs budget. | **5 / 5** (Fable 80, Opus 75, Grok 78, Astra 95, Neon 85) | **Adopted (§1.1):** Synchronous run-to-completion `ibex_embed_vm_call_bytes` + warm VM reuse on clean turns + reset only on fault + `catch_unwind` guards. Deferred resumable `PARKED_IO` / `VmLease` pooling cleanly. |
| **3** | **Multi-worker round-robin acceptor + `N`-worker `--platform=sim`:** `SO_REUSEPORT` skews 8 Keep-Alive connections across 8 workers (~3 idle); thread-local VMs prevent simulating multi-worker rate-limit/shutdown interleavings in DST. | **5 / 5** (Opus, Fable, Grok, Neon; Astra noted modeled interleavings) | **Adopted (§1.3):** Plain-value `WorkerState`, 1 acceptor handing FDs round-robin, `N` logical workers interleaved in `--platform=sim` + platform-abstracted rate limiter. |
| **4** | **Boundary-trace determinism (drop bit-identical heap layouts):** ASLR breaks raw heap-layout identity; external crate cannot swap internal `HashMap` hashers without upstream patches. | **4 / 5** (Opus 75, Fable 70, Grok 82, Neon 86) | **Adopted (§1.4):** Narrowed oracle to canonicalized boundary-trace hash + mandatory Day-1 50-process spike in Gate 3.0 before touching `ibex3` internals. |
| **5** | **Split Gate 3.0 into a true single-mechanism slice + cut Tier-0 `AllocCap` attenuation:** Pass 1 Gate 3.0 stacked 6+ mechanisms at once; `AllocCap.sub_budget` isn't needed by Target B. | **3 / 5** (Opus, Fable, Neon) | **Adopted (§1.5, §2):** Gate 3.0 is sim-only + 1 worker + sync VM + cancel sweep + determinism spike; `AllocCap` attenuation deferred to its own LLP. |
| **6** | **Dependency-ordered abandonment cancellation (Astra single-seat P0, 99/100):** Pass 1 §1.3 dropped `Arena`/`Own[ByteBuf]` *before* cancelling `HostArenaLease` → UAF on reclaim! | **1 / 5** (Astra 99; corroborated by Neon #1 `rx_buf` UAF) | **Checked — HELD UP! Fixed (§1.2):** Strict reverse dependency order: release VM/foreign refs → close sockets → free backing `Own[ByteBuf]`/`Arena` last, zero allocation during OOM cancel. |
| **7** | **Interp vs. AOT bakeoff fairness:** One bar cannot gate interp-only Laser against Hybrid `--mode aot`. | **4 / 5** (Opus, Fable, Grok, Neon) | **Adopted (§1.5, Gate 3.3):** Gate apples-to-apples (`interp` vs. `interp`); wire optional `IbexEmbedAotTable` or report AOT side-by-side. |

### 3.2 Remaining Minor Split Noted (No Pass 2 Needed)
- **Single-worker first vs. `N`-worker from the start (Astra vs. Fable/Opus/Grok/Neon):** Reconciled cleanly by staging: **Gate 3.0 runs 1 worker in `--platform=sim`** (isolating the embed/cancel/determinism slice), **Gate 3.2 expands to `N = 8` logical workers in `--platform=sim`**, and **Gate 3.3 deploys `N = min(8, cores)` OS threads in `--platform=os`**.
- **Pause/parked I/O in Target B vs. synchronous `evalPolicy`:** Fable (`80`) and Opus (`75`) argued for synchronous run-to-completion matching `a2-edge-router` (adopted for Phase 3), while Astra (`95`) and Neon (`85`) specified the exact `Pool[VmSlot]` + `VmLease` + `IbexIoRequest` architecture required once resumable JS host-I/O is built in a follow-on milestone. Both sides agree 100% that a singular thread-local VM cannot multiplex paused turns.

---

This is Pass 2 after major Pass 1 directional revisions. Report ONLY remaining fundamental issues: wrong problem, wrong approach, a load-bearing assumption that still does not hold, a contradiction introduced by the revisions, a materially simpler design, or a constraint that breaks it. At most five, most serious first. For each: the issue, why it is fundamental, and what you would do instead.

Do not report nitpicks, naming, edge cases, or details that implementation will surface. If you have no remaining fundamental concerns, say so directly — that is a useful answer.
End with your overall verdict (Ready / Ready with minor fixes / Needs revision) and confidence (0-100).
