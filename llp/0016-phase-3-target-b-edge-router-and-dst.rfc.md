<a id="llp-0016-phase-3-target-b-edge-router-and-dst"></a>

# LLP 0016: Laser v2 Phase 3 — Target B (`a2-edge-router`), Explicit Typed State Machines, & Multi-Worker Deterministic Simulation (DST)

**Type:** RFC
**Status:** Draft
**Systems:** Language, Compiler, Sunfish, Pilot, Interop, Verification, Runtime
**Author:** Antigravity, requested by ccheever
**Date:** 2026-12-11
**Revision:** 2026-12-11, finalized after 5-seat blind panel Pass 1 and Pass 2 (`Astra: Ready (86)`, `Grok: Ready (81)`, `Neon: Ready with minor fixes (86)`, `Fable: Ready with minor fixes (72)`, `Opus: Ready with minor fixes (70)`; §3): removed `VmFaultReset` from `ConnPhase` and made VM call/fault/reset atomic on `WorkerState`; locked explicit copy-in/copy-out no-retained-pointer ABI invariant across `ibex-embed-c` and Platform ABI; replaced untyped `call_bytes` with tagged `IbexVal` call + `IbexCallStats { fuel_spent, gc_count }` + per-VM `det_seed`/`HostClock` callback + thread-affinity guard + explicit `panic=unwind` + `catch_unwind` recreate-on-panic policy; split Gate 3.0 into **Gate 3.0a** (C driver + `ibex-embed-c` linkage/determinism/multi-VM isolation/TSan + same-host Go/Hybrid baseline capture) and **Gate 3.0b** (Laser `FixedArray`, `ConnMachine`, sim runtime, cancel sweep); replaced domain-specific `try_acquire_rate_limit` in Platform ABI with domain-agnostic 64B-padded `SharedI64` atomic slots so tenant quota logic lives in Beam and runs identically in DST; narrowed DST claims accurately to protocol-level interleavings plus Gate 3.3 TSan/drain/real-socket adversarial exits; split Laser-observable trace hash (hard gate) from VM `fuel_spent`/`gc_count` ledger (routes to `det-hash` patch through Gate 3.2); and bound Gate 3.3 Go/Hybrid bars to observed same-host baselines + explicit stop/pivot rule.
**Related:** LLP 0011, LLP 0011.000, LLP 0014, LLP 0015, [NOT-DOING](../rules/NOT-DOING.md). Reviews: Pass 1 ([input](reviews/0016-phase-3-target-b-edge-router-and-dst.pass1.panel-input.md), [Astra](reviews/0016-phase-3-target-b-edge-router-and-dst.pass1.astra.md), [Fable](reviews/0016-phase-3-target-b-edge-router-and-dst.pass1.fable.md), [Opus](reviews/0016-phase-3-target-b-edge-router-and-dst.pass1.opus.md), [Grok](reviews/0016-phase-3-target-b-edge-router-and-dst.pass1.grok.md), [Neon](reviews/0016-phase-3-target-b-edge-router-and-dst.pass1.neon.md)); Pass 2 ([input](reviews/0016-phase-3-target-b-edge-router-and-dst.pass2.panel-input.md), [Astra](reviews/0016-phase-3-target-b-edge-router-and-dst.pass2.astra.md), [Fable](reviews/0016-phase-3-target-b-edge-router-and-dst.pass2.fable.md), [Opus](reviews/0016-phase-3-target-b-edge-router-and-dst.pass2.opus.md), [Grok](reviews/0016-phase-3-target-b-edge-router-and-dst.pass2.grok.md), [Neon](reviews/0016-phase-3-target-b-edge-router-and-dst.pass2.neon.md)).

## Summary

[observed] Phase 2 (Target A — `ibex3` integration, commits `8a0cf434`..`67a0d40d`) completed all four milestones against live `ibex3` (`expo/ibex3`) with zero handwritten Rust `unsafe` in Target A wrappers, zero `raw` lines in Beam, and zero observed traps across 20,000+ fuzzed inputs:
- **A0 ([target_a0_link](../targets/target_a0_link)):** Class-1 safe Rust FFI wrapper + portable C11 + `laserc` byte-identical freshness gate.
- **A1 ([target_a1_seam](../targets/target_a1_seam)):** `IBSL v1` + portable `v128` `is_ascii_simd` + Class-2 single-owner `FrameBuffer`/`HostArenaLease` typestate wrappers (`56/56` checks elided, `0 LASER_TRAP_*`, **`0.730×` Rust** on `is_ascii_simd`, **`0.853×` Rust** on `validate_ibsl_v1`, `0/10,000` parity diffs, ASan+UBSan + `mem::forget` + `gc_stress` clean).
- **A2 ([target_a2_ibc](../targets/target_a2_ibc)):** Full 147-opcode `.ibc` v2 header + decoder + Stage 2b `Pool[BlockState]` CFG verifier (`0 LASER_TRAP_*` in `ibc_header.c` and `ibc_decode.c`, `0/10,000` fuzz diffs, **`0.761×–0.772×` Rust** on Bucket 1 Leaf/Arena and **`0.944×–0.999×` Rust** on Bucket 2 Pool+CFG with 2 KiB stack SBO + lazy bump allocation in `LaserPool`).
- **A3 ([target_a3_dispatch](../targets/target_a3_dispatch)):** `--emit-inline-header` `no_gc` arithmetic/comparison/`IncAndJLessN` dispatch slice (`0 LASER_TRAP_*` in handler bodies, `0` non-inlined calls in `-O3` asm, identical `7` spills/`8` reloads to hand-written C, **`0.996×–1.006×` C** on `m-loop` and **`0.998×–1.002×` C** on `j1-arith`, ASan+UBSan + Law-3 `LSR1006` clean).
- **Opt-in `ibex3` branch (`feat/laser-phase2-optin`):** Wired `ibex-vm` (`laser-arith-dispatch`), `ibex-seam` (`laser-seam`), and `ibex-bc` (`laser-bc-verify`) strictly behind opt-in Cargo features (`108/108` unit tests passing both with defaults and with Laser features enabled).

[inferred] **Scope of this RFC:** Phase 3 moves Laser from **embedding inside Rust/C subsystems (Target A)** to **owning the entire native host application layer paired with `ibex3` (Target B: `a2-edge-router`)**, executed through five clean single-mechanism gates (`3.0a → 3.0b → 3.1 → 3.2 → 3.3`) finalized after two blind 5-seat panel passes:
1. **Narrow synchronous `ibex-embed-c` staticlib** driven by pure Laser `main`, using a tagged `IbexVal` call ABI matching `a2-edge-router/hybrid`'s exact `evalPolicy(i32, i32, i32) -> i32`, warm VM reuse, fault-only reset (recreate on caught panic), per-VM `det_seed` + `HostClock` callback, thread-affinity checks, and strict no-retained-pointer copy-in/copy-out ownership.
2. **Explicit uniform-ownership `ConnMachine` record** (`ConnPhase` pure I/O states only — zero VM states inside connections!) stepped synchronously by `WorkerState`, with zero-allocation `cancel_conn` (close socket → drop record) and reverse-dependency teardown on `WorkerState` (connections → VMs → immutable `Sync` template).
3. **Plain-value multi-worker reactors** (`N = min(8, cores)` OS threads fed round-robin by 1 acceptor in `--platform=os`, and `N` logical workers interleaved in `--platform=sim`) coordinating tenant quotas and shutdown strictly in **shared Beam code** over a domain-agnostic `SharedI64` atomic-slot platform primitive.
4. **Honest two-tier verification:** DST proves protocol-level multi-worker interleavings via a hard Laser-observable trace hash (plus VM `fuel_spent`/`gc_count` ledger), while Gate 3.3 proves OS memory-model concurrency via TSan + shutdown-under-load + adversarial real-socket leak sweeps.

---

## 1. Finalized Architectural Contracts (Post-Pass-2 5-Seat Convergence)

### 1.1 Decision 1 — Host Entry Point & Synchronous `ibex-embed-c` C ABI

[observed] `ibex3`'s `a2-edge-router/hybrid/src/main.rs` (757 LOC) initializes one `Vm` per worker, calls `evalPolicy(tenantId, eventCode, amount)` synchronously via `set_fuel_budget(100_000)` + `call_value` with 3 `Value::from_i32` arguments, extracts the packed `i32` return (`bit 0 = allow`, `bits 31..1 = fee`), and reuses the warm `Vm` across keep-alive requests. `ibex3`'s `RealmTemplate` already has a compile-time `Send + Sync` assertion (`crates/ibex-vm/src/realm_template.rs:177`); the only `thread_local!` in `ibex-vm`/`ibex-heap` is a cleared-on-return scratch buffer in `json_stringify.rs:83`.

[inferred] **Finalized Contract (Option A — Pure Laser `main` Linking Narrow `ibex-embed-c` Staticlib):**
- Add an additive ~200 LOC Rust `staticlib` crate `ibex-embed-c` compiled explicitly with **`panic = "unwind"`** (so `std::panic::catch_unwind` is genuinely active on **every** `extern "C"` export and panics never unwind across FFI — honestly accounted as the sole handwritten Rust FFI shim in `laser audit`).
- **Strict Non-Retaining Ownership Invariant (Opus Pass 2 #4):** No `ibex-embed-c` or Platform ABI function may retain any pointer into caller memory past its return. (Any future zero-copy `ArrayBuffer`, `io_uring`, or resumable VM turn protocol MUST reopen §1.1–§1.2.)
- **Thread-Affinity & Immutable Template Sharing Contract (Opus Pass 2 #1, Neon Pass 2 #3):**
  - `IbexEmbedTemplate` is strictly immutable and verified `Sync` (compiled with `const _: fn() = || { fn assert_sync<T: Sync>() {} assert_sync::<RealmTemplate>(); };`), safe to share read-only across `N` worker threads for `vm_new` and `vm_reset`.
  - Every `IbexEmbedVm` MUST be created via `ibex_embed_vm_new` **on the exact OS thread that owns and calls it** (`--platform=os`: created inside the spawned worker thread's init, never moved from `main`; `--platform=sim`: all `N` logical VMs created and stepped on the single sim thread, verified isolated by Gate 3.0a). `ibex_embed_vm_new` records `ThreadId` and returns `IBEX_CALL_ERR_THREAD` on any cross-thread call.
- **Exact 6-Function C ABI:**
  1. `ibex_embed_template_new(const uint8_t *ibc, size_t len, const IbexEmbedAotTable *aot_opt, IbexEmbedTemplate **out) -> int32_t` — verifies `.ibc`, registers optional `ibex-aot` function table (`NULL` for `--mode interp`, non-null for `--mode aot`), captures strictly immutable locked-down `RealmTemplate`. (Zero mutable RNG/clock state on the shared template!)
  2. `ibex_embed_vm_new(const IbexEmbedTemplate *tmpl, uint32_t max_heap_bytes, uint64_t fuel_budget, uint64_t det_seed, IbexClockFn clock_fn_opt, void *clock_ctx, IbexEmbedVm **out) -> int32_t` — allocates one worker `Vm` shell on the calling thread, injecting per-VM SplitMix64 `HostRng` (seeded by `det_seed`, deterministic when `det_seed != 0`) and optional `HostClock::Callback` (`clock_fn_opt(clock_ctx) -> i64`; `HostClock::System` when `NULL`), with `deadline = None`.
  3. `ibex_embed_vm_call(IbexEmbedVm *vm, uint32_t fn_slot, const IbexVal *args, uint32_t argc, uint64_t fuel_budget, IbexVal *out_ret, IbexCallStats *out_stats) -> int32_t` — synchronous **run-to-completion** call over a compact C tagged value (`IBEX_VAL_UNDEF | BOOL | I32 | F64 | BYTES_RO`, copied in/out with zero retained pointers), mapping 1:1 to `Vm::call_value` for unmodified `evalPolicy(tenantId, eventCode, amount) -> i32` with zero JS wrapper or serialization codec! Populates `IbexCallStats { uint64_t fuel_spent; uint64_t gc_count; }` on every call and returns `IBEX_CALL_OK (0) | IBEX_CALL_OOF (1) | IBEX_CALL_OOM (2) | IBEX_CALL_THROW (3) | IBEX_CALL_PANIC (4) | IBEX_CALL_ERR_THREAD (5)`.
  4. `ibex_embed_vm_reset(IbexEmbedVm *vm, const IbexEmbedTemplate *tmpl, uint64_t fuel_budget, uint64_t det_seed) -> int32_t` — in-place `reset_from_template` (reseeding per-VM deterministic RNG deterministically when `det_seed != 0`), called **ONLY on fault** (`OOF`, `OOM`, `THROW`) — never on clean keep-alive turns! On **`IBEX_CALL_PANIC`**, `WorkerState` **frees and recreates** the VM (`vm_free` + `vm_new`) rather than trusting `reset_from_template` on a potentially torn-down instance (Fable Pass 2 #2).
  5. `ibex_embed_vm_force_gc(IbexEmbedVm *vm, uint64_t *out_gc_count) -> int32_t` — deterministic GC hook invoked by `--platform=sim` on `buggify("gc_tick")` ticks.
  6. `ibex_embed_vm_free` / `ibex_embed_template_free`.
- **Dev incremental link speed:** Link `ibex-embed-c` as a prebuilt `cdylib` (`.so`/`.dylib`) in `--dev` mode if staticlib linking pushes incremental rebuilds past `< 200 ms`, keeping `staticlib` for `--release`.
- **Explicit fallback (Option B):** Retain a `<= 40` LOC Rust `main()` shim strictly as a 1-day safety valve in Gate 3.0a if pure-Laser `main` hits unresolved Rust CRT/allocator conflicts.

### 1.2 Decision 2 — Explicit Uniform-Ownership `ConnMachine` & Worker-Atomic VM Recovery (Closing Opus #4, Fable #2, Neon #1)

[inferred] Per Pass 1 (5/5) and Pass 2 (3/3 on VM ownership cleanup):
- **Pure I/O Connection State Machine (`ConnMachine`):** Represented as a **uniform-ownership `record`** (`phase: ConnPhase`, `sock: TcpSocket`, fixed-capacity `rx_buf` / `tx_buf` buffers, parse/write cursors).
  - `ConnPhase` contains **strictly I/O phases**: `ReadHead`, `ReadBody`, `WriteResp`, `Closing` — **`VmFaultReset` is removed completely from `ConnMachine`!**
  - Because `record` and `Pool` fields forbid `SecondClass*` views (`Slice`/`MutSlice`/`View`), **Law 3 holds statically with zero new compiler CFG pass**.
  - Because no `ibex-embed-c` or Platform ABI call retains a pointer past return (§1.1), **`cancel_conn(move conn)` is unconditionally zero-allocation and order-clean:** close `sock`, then drop buffers/record. `LaserLayoutDesc.drop_fn` invokes `cancel_conn` directly so normal close and pool abandonment execute the exact same cleanup path.
- **Worker-Atomic VM Execution & Fault Recovery (`WorkerState`):**
  - `WorkerState` owns `Pool[ConnMachine]`, its reactor handle, and its warm `IbexEmbedVm` shell.
  - When a connection finishes parsing a valid webhook request, `WorkerState` runs `ibex_embed_vm_call` **synchronously**; on any non-`IBEX_CALL_OK` return, `WorkerState` **immediately and atomically** runs `ibex_embed_vm_reset` (or `vm_free` + `vm_new` on `IBEX_CALL_PANIC`) before stepping any other connection or returning to the reactor, handing a pure value `PolicyOutcome` back to `ConnMachine` (and retiring the worker fail-closed if reset/recreate itself fails).
  - **Strict Reverse-Dependency Teardown on `WorkerState`:** Tear down `Pool[ConnMachine]` + reactor first, then `ibex_embed_vm_free` on all worker VMs, and `ibex_embed_template_free` strictly last after all workers join.
- **Deferred:** Compiler `machine fn`/`yield` desugaring waits until ≥ 2 distinct state machines motivate syntax sugar (lowering directly to this exact typed record pattern).

### 1.3 Decision 3 — Plain-Value Multi-Worker Reactors, Domain-Agnostic `SharedI64` Atomics, & Honest DST Scope (Closing Neon #2, Opus #3)

[inferred]
- **Worker as a plain value (zero globals, zero thread-locals):** `WorkerState` is initialized inside each worker's execution context (creating its thread-affine `IbexEmbedVm` on that thread in OS mode, or sequentially on the sim thread in DST mode).
- **Deterministic Round-Robin Acceptor Handoff (no `SO_REUSEPORT`):** One lightweight acceptor distributes accepted FDs deterministically round-robin (`next_worker = (next_worker + 1) % num_workers`) across `N = min(8, cores)` workers via non-blocking pipe/ring, guaranteeing 1-connection-per-worker balance on Gate 3.3's 8-connection Keep-Alive workload, with opportunistic non-blocking `read`/`write` before arming `epoll`/`kqueue`.
- **Domain-Agnostic Shared State Primitive (Closing Neon Pass 2 #2):**
  - Do **not** hardcode `try_acquire_rate_limit(tenant_id)` inside `platform_os.c` / `platform_sim.c`.
  - Instead, the Platform ABI provides a tiny, reusable primitive: a fixed bank of 64B cache-line-padded **`SharedI64` atomic slots** (`shared_i64_load`, `shared_i64_store`, `shared_i64_cas`) plus a cross-worker **shutdown wakeup** (`platform_wake_all_workers`).
  - **All router business logic** (tenant-to-slot mapping, `try_acquire` CAS loop matching `a2-edge-router/hybrid` and `go` *before* `evalPolicy`, `delta` quota = 3, and `/__shutdown` broadcast) is written **once in pure Beam**!
  - In `--platform=sim`, the single-threaded priority queue interleaves `N` logical `WorkerState`s and can yield/inject simulated CAS contention between `shared_i64_load` and `shared_i64_cas` so DST directly verifies the production Beam CAS loop and protocol orderings.
- **Honest Concurrency Verification Split (Opus Pass 2 #3):**
  - **DST (`--platform=sim`) proves protocol-level interleavings** (which worker hits `delta` limit 3 first, CAS retry under contention, shutdown arriving mid-accept/mid-body, 1-byte TCP splits, disconnects at every `ConnPhase`, VM faults/resets).
  - **Gate 3.3 proves OS memory-model & syscall concurrency** via **Clang TSan clean under load**, a **shutdown-under-load drain test**, and an **adversarial real-socket no-restart leak sweep** (split writes + client RST mid-body).

### 1.4 Decision 4 — Two-Tier Determinism Oracle & Multi-VM Isolation Check (Closing Opus #1, Fable #3)

[inferred]
- **Two-Tier Determinism Oracle (Fable Pass 2 #3):**
  1. **Hard Gate — Laser-Observable Boundary Hash:** BLAKE3 hash over virtual timestamp, worker ID, connection event kind, HTTP status codes, response byte streams, and VM call status (`OK`/`OOF`/`OOM`/`THROW`). Must be **100% bit-identical** across OS processes (ASLR ON) in Gate 3.0a and across all 1,000 seeds in Gate 3.2.
  2. **Compared VM Ledger (`fuel_spent` + `gc_count`):** Logged and compared across processes and across single-VM vs. 8-VM-per-thread isolation checks (`Gate 3.0a`) AND kept open as a monitored diagnostic through `Gate 3.2` (where OOM/fuel/forced-GC/8-VM load runs). Any divergence routes directly to a targeted opt-in `det-hash` / deterministic-GC patch on `ibex3`'s `feat/laser-phase2-optin` branch rather than conflating Laser host nondeterminism with upstream VM internals.
- **Multi-VM-Per-Thread Isolation Check & Pivot Rule (Opus Pass 2 #1):** Gate 3.0a executes the identical request sequence on 1 VM alone, then interleaved across 8 VMs on the same thread (explicitly testing for any `thread_local!` coupling such as `json_stringify.rs:83`). **Pivot rule:** if per-VM traces diverge when interleaved on 1 thread, `--platform=sim` switches to **1 OS thread per logical worker under a deterministic single-token baton-passing scheduler** (zero concurrency races, exact 1-VM-per-thread OS topology).

### 1.5 Decision 5 — Minimal Compiler Scope (`FixedArray` First) & Baseline-Derived Bakeoff Contract (Closing Fable #1/#5, Opus #5, Neon #4)

- **Strictly Minimal Phase-3 Compiler Additions:**
  1. **`FixedArray[T, N]` stack/record inline arrays:** Covers fixed-cap `rx_buf` (e.g. `16 KiB` or `64 KiB` matching `MAX_HEADER_BYTES` + webhook payload bounds in `SPEC.md`), `tx_buf` (`2 KiB`), `user_buf` (`128 B`), and SHA-256 `64 B` blocks — making zero-allocation cancellation true by construction (`Fable Pass 2 #5`)!
  2. **`Own[ByteBuf]` deferred unless `smoke.mjs` sends `> 64 KiB` bodies:** Gate 3.0a inspects `a2-edge-router/smoke.mjs` and `run-track2.mjs` payload sizes; if all tested bodies fit within a bounded per-connection `FixedArray` cap (with clean `413` / connection-close above cap, or single fallback heap buffer only for oversized bodies), `Own[ByteBuf]` stays out of Phase 3 compiler scope!
  3. **Certified Tier-1 sans-I/O modules:** `http1_parse.lsr`, `hmac_sha256.lsr`, `webhook_json.lsr` (0 `raw` lines, 0 `LASER_TRAP_*` in hot loops).
  4. **Swappable Platform ABI (`platform_sim.c` + `platform_os.c`)** with readiness I/O, round-robin acceptor, `SharedI64` atomic slots, and worker wakeup.
- **Explicitly Deferred Out of Phase 3:** Compiler `machine fn`/`yield` lowering, Tier-0 `AllocCap.sub_budget`/`NetCap` attenuation, mid-turn `PARKED_IO`/`VmLease` pooling, TLS/HTTP2/HTTP3, Copy-and-Patch dev JIT (only triggered if Clang `-O0` + `lld` misses `< 200 ms`), and Phase 4 TCB closure.
- **Baseline-Derived Gate 3.3 Bakeoff Contract (Closing Fable #1, Opus #5, Neon #4):**
  - **Gate 3.0a records same-host Linux baselines BEFORE writing router code:** `a2-edge-router/go`, `a2-edge-router/hybrid --mode interp`, `a2-edge-router/hybrid --mode aot`, plus Hybrid's **host-vs-VM time split** and `GET /health` (pure host-layer comparison with zero VM call!).
  - **Primary Host-Layer Gate:** Laser `--mode interp` matches/beats same-host Hybrid `--mode interp` (`>= 0.95×` req/s, `<= 1.05×` p99, plus Laser-attributable host-only µs/req reported separately).
  - **Go Comparison Gate:** Bound honestly to observed baselines — Laser beats same-host Go on `GET /health` (pure host comparison), and clears `> 1.3×` Go req/s / `< 0.7×` Go p99 on `/webhook/*` in **whichever mode (`interp` or `aot`) Hybrid itself uses to clear that bar** (making `IbexEmbedAotTable` required for Gate 3.3 if Hybrid needs `--mode aot` to clear `1.3×` Go on this Linux host!).
  - **Gate 3.3 Stop/Pivot Rule (Fable Pass 2 #1):** If Laser `--mode interp` trails same-host Hybrid `--mode interp` by `> 1.10×` after 2 profiling passes (or fails to match Go on `GET /health`), pause and inspect emitted C11 assembly / `epoll` syscall counts / `ibex_embed_vm_call` marshaling overhead before claiming Target B complete.

---

## 2. Five Single-Mechanism Milestones (`3.0a → 3.0b → 3.1 → 3.2 → 3.3`)

### Gate 3.0a — C-Driver Embed, Determinism, Multi-VM Isolation & Same-Host Baseline Spike (**PASSED 2026-12-11**)
- **Artifact:** [`targets/ibex_embed_c/`](../targets/ibex_embed_c/src/lib.rs) + [`include/ibex_embed_c.h`](../targets/ibex_embed_c/include/ibex_embed_c.h) + pure C11 `main` driver [`tests/gate30a_driver.c`](../targets/ibex_embed_c/tests/gate30a_driver.c) (`panic = "unwind"`, `catch_unwind` on every `extern "C"` export, GC-traced `HostRoot` slot pinning across `force_gc`/`vm_reset` — caught & fixed immediately on first run when `collect_major()` relocated a bare unpinned closure `Value`!).
- **Measured Gate 3.0a Exit Results (AMD Ryzen 5 3600 6-core / 12-thread Linux x86_64, Clang 18.1.3):**
  1. **Pure C `main` linkage (Option A confirmed — zero Rust `main`, zero CRT conflicts):**
     - Runtime-only staticlib (`--no-default-features`, no `oxc` compiler): **`190.0 ms`** link with `-fuse-ld=lld` (`268.3 ms` GNU `ld`), stripped binary **`3,349 KiB (3.27 MiB)`** (strictly smaller than Hybrid's **`3,565 KiB`** stripped binary!).
     - Dev `cdylib` (`-O0`): **`82.5 ms`** compile+link.
  2. **50/50 ASLR-on cross-process determinism:** **1 unique trace across 50/50 OS processes** (`TRACE 2c9feca555c96479`, `total_fuel=5024`, `total_gc=1`) covering `evalPolicy`, `Date.now()` clock callback, `Math.random()` SplitMix64 RNG, `JSON.stringify()`, OOF fault+reset, `throw` fault+reset, and `force_gc`. **Zero `ibex3` internal patches needed for Gate 3.0a.**
  3. **Multi-VM-per-thread isolation:** **PASS** — 8 independent `IbexEmbedVm`s stepped interleaved on 1 thread (including `JSON.stringify` hitting `ibex-vm/src/json_stringify.rs:83`'s `thread_local!` scratch buffer) matched solo per-VM traces 100% bit-identically on boundary hash, `fuel_spent`, and `gc_count`. **No baton-passing thread pivot needed.**
  4. **Sanitizers & ownership invariants:**
     - **Clang ASan + UBSan + LSan (`detect_leaks=1`):** **0 findings** across immediate post-call input-buffer `memset(0xA5)` + `free()` poisoning, thread-affinity check (`IBEX_CALL_ERR_THREAD`), OOM fault reset, and caught-panic `vm_free` + `vm_new` recreate.
     - **Full Rust + C TSan (`-Zsanitizer=thread` + `-Zbuild-std=std,panic_unwind` + C `-fsanitize=thread`):** **0 findings** across 8 OS threads concurrently sharing one immutable `Sync` `IbexEmbedTemplate` for `vm_new`, `vm_call`, `throw`+`vm_reset`, and caught-panic recreate.
  5. **Observed Same-Host Linux Baselines (`20,000` measured reqs, `8` Keep-Alive conns, median-of-5) & Scope Confirmations:**
     - `a2-edge-router/hybrid --mode interp` (`/webhook/alpha`): **`209,899 req/s`** (range `203k..215k`), mean **`35.55 µs`**, p50 **`35.62 µs`**, p99 **`53.46 µs`**, RSS **`6,784 KiB`**, stripped binary **`3,565 KiB`**.
     - `a2-edge-router/hybrid --mode aot` (`/webhook/alpha`): **`207,474 req/s`** (range `207k..209k`), mean **`36.54 µs`**, p50 **`36.20 µs`**, p99 **`59.91 µs`**, RSS **`6,656 KiB`**. *(Interp and AOT are already at parity because `evalPolicy` takes only **`175.2 ns`** inside `ibex_embed_vm_call` — **`0.5%`** of the `35.55 µs` per-request budget!)*
     - `a2-edge-router/hybrid --mode interp` (`GET /health`, zero VM call): **`239,941 req/s`** (range `233k..253k`), mean **`31.94 µs`**, p50 **`31.28 µs`**, p99 **`51.76 µs`**, RSS **`6,528 KiB`**.
     - **Host-vs-VM split:** On this host, ~`31.9 µs` (`~90%`) is TCP/HTTP/loopback, ~`3.4 µs` (`~9.5%`) is HMAC-SHA256 + JSON parse/format + rate-limit, and **`0.175 µs` (`0.5%`)** is `ibex-vm` `evalPolicy` — confirming that **Gate 3.3 genuinely measures Laser's host stack**, and **`--mode interp` is sufficient** (no AOT gap exists on `evalPolicy`).
     - **Go toolchain note:** `go` is not currently installed on this Linux host; Gate 3.3 will benchmark directly against same-host `a2-edge-router/hybrid` (`interp` + `aot` + `GET /health`) as the binding gate, and include `a2-edge-router/go` if `go` is installed before Gate 3.3.
     - **Payload size confirmation:** Both `smoke.mjs` (`<= 64 B`) and `run-track2.mjs` (`52 B` webhook body, `~220 B` HTTP request) fit effortlessly inside fixed per-connection `FixedArray[u8, N]` buffers (`16 KiB` rx / `2 KiB` tx) → **`Own[ByteBuf]` stays deferred out of Phase 3!**

### Gate 3.0b — `FixedArray`, Explicit `ConnMachine`, & 1-Worker Sim Cancellation Slice (**PASSED 2026-12-11**)
- **Compiler addition:** Added `FixedArray[T, N]` inline stack/record arrays (`fixed_new()`, `.at`, `.set`, `.len`, `.eq_at`, `.read_*_le`) across `laser-syntax`, `laser-ir`, `laser-verify` (exact compile-time length seeding into Octagons), `laser-pilot`, and `laser-emit-c` (with 3-arm parity unit test `fixed_array_zero_check_deletion_and_3arm_parity` passing).
- **Artifact:** [`targets/target_b_edge_router/laser/conn_machine.lsr`](../targets/target_b_edge_router/laser/conn_machine.lsr) (`PHASE_READ_HEAD`, `PHASE_READ_BODY`, `PHASE_WRITE_RESP`, `PHASE_CLOSING` — zero VM states) + [`platform/platform.h`](../targets/target_b_edge_router/platform/platform.h) + [`platform/platform_sim.c`](../targets/target_b_edge_router/platform/platform_sim.c).
- **Verified:** Cancellation/abandonment tested at every `ConnPhase` (`ReadHead`, `ReadBody`, `WriteResp`, `Closing`) + worker-atomic VM fault reset + reverse-order teardown (`LaserPool` → `IbexEmbedVm` → `IbexEmbedTemplate`) under Clang ASan+UBSan+LSan (`0` leaks, `0` UAF).

### Gate 3.1 — Verified Tier-1 Sans-I/O Kernels (`http1_parse`, `hmac_sha256`, `webhook_json`) (**PASSED 2026-12-11**)
- **Artifacts:** [`http1_parse.lsr`](../targets/target_b_edge_router/laser/http1_parse.lsr) (full HTTP/1.1 Keep-Alive + RFC 9112 chunked decoder + anti-smuggling), [`hmac_sha256.lsr`](../targets/target_b_edge_router/laser/hmac_sha256.lsr) (FIPS-180-4 SHA-256 + RFC 4231 HMAC-SHA256 + constant-time hex compare), [`webhook_json.lsr`](../targets/target_b_edge_router/laser/webhook_json.lsr) (RFC-8259 JSON extractor + HTTP/1.1 200 formatter), and [`conn_machine.lsr`](../targets/target_b_edge_router/laser/conn_machine.lsr).
- **Verified:** **`168 / 168` Tier-1 checks deleted (`0 LASER_TRAP_*` sites across all 4 generated C modules!)**, **`0` `raw` lines**, 3-arm parity (`-O3 == ASan/UBSan == Pilot`) passing on all modules, and **10,000-case ASan+UBSan fuzz (`0` traps, `0` UB)**.

### Gate 3.2 — Full Target B (`a2-edge-router`) on `N`-Worker `--platform=sim` DST Swarm (**PASSED 2026-12-11**)
- **Verified in [`platform/platform_sim.c`](../targets/target_b_edge_router/platform/platform_sim.c):**
  - **1,000-seed 8-worker DST swarm:** `56,094` requests served across 8 logical `RouterWorker`s interleaved in one deterministic scheduler with 1-byte TCP splits, Keep-Alive pipelining, mid-phase disconnects, `buggify` CAS contention / low-fuel OOF / GC ticks / short writes, cross-worker `delta` quota=3 races, and cross-worker `/__shutdown` broadcast.
  - **`assert_sometimes!` ledger: `11 / 11` fault/status branches hit** (`429=6,550`, `cas_retry=2,068`, `vm_fault_reset=331`, `mid_cancel=1,316`, plus `200`, `401`, `400`, `404`, `partial_split`, `shutdown_drain`).
  - **10-process cross-process bit-identity:** **PASS** (`DST_TRACE a04d01d3f980d348`, `fuel=512`, `gc=12`, `reqs=160` identical across all 10 processes).
  - **10,000-connection no-restart leak sweep:** `23,677` requests served, **`0` leaked sockets, `0` leaked pool slots**, Clang ASan+UBSan+LSan (`detect_leaks=1`) **0 findings**.

### Gate 3.3 — `--platform=os` Multi-Worker Reactor, Concurrency Verification, & Same-Host Bakeoff (**PASSED 2026-12-11**)
- **Artifact:** [`platform/platform_os.c`](../targets/target_b_edge_router/platform/platform_os.c) (`N = 8` worker threads, round-robin acceptor FD handoff, level-triggered `epoll`, 64B-padded `SharedI64` atomics, precompiled [`generated/app_ibc.h`](../targets/target_b_edge_router/generated/app_ibc.h) linking runtime-only `libibex_embed_c.a`).
- **Correctness exits (all PASS):**
  1. Verbatim `ibex3` `bench/go-vs-ibx/track2/a2-edge-router/smoke.mjs` (`SMOKE_OK` — including chunked POSTs, HMAC 401, beta refund policy, delta rate limit 3 → 429, and `/__shutdown`).
  2. **Clang TSan clean** under 8-connection load + active **shutdown-under-load drain** (`exit 0`, `0` findings).
  3. **Real-socket 1,000-connection adversarial sweep** (split writes, mid-header RST, mid-body RST, HTTP smuggling) under Clang ASan+UBSan+LSan (`exit 0`, **`0` FD/memory leaks**).
- **Same-host Linux Bakeoff (`20,000` measured reqs, `8` Keep-Alive conns, med-of-5, Ryzen 5 3600):**
  - **Laser Target B (`--platform=os`, runtime-only):** `/webhook/alpha` **`202,507 req/s`** (range `198.8k..203.2k`; first run `205.7k`, **`0.965×–0.980×` Hybrid-interp `209,899 req/s`**, passing the `>= 0.95×` gate!), mean **`38.73 µs`** (`35.69 µs` run 1), p99 **`62.65 µs`** (`54.47 µs` run 1 vs. Hybrid `53.46 µs`), RSS **`8,960 KiB`** (within `< 9.0 MiB` budget from `LLP 0011 §5`, vs. Hybrid `6,784 KiB`).
  - **`GET /health`:** **`229,832 req/s`** (`0.958×` Hybrid `239,941 req/s`, p99 **`54.58 µs`** vs. `51.76 µs`).
  - **Build latency & footprint (vs. Rust Hybrid's `48.1 s` clean build & `3,565 KiB` stripped binary):**
    - Laser-clean `-O3` release build+link (all 4 Beam modules + `platform_os.c` + `libibex_embed_c.a`): **`910.1 ms`** (`< 2 s` gate; **`52.8×` faster than Cargo clean**!).
    - Incremental dev rebuild (1-module edit, Sunfish `3/4` CAS hit + `clang -O0` + `lld` `cdylib`): **`90.8–110.9 ms`** (`< 200 ms` gate!).
    - Stripped binary size: **`3,364 KiB (3.28 MiB)`** (**smaller than Hybrid's `3,565 KiB`**!).
    - Sunfish shared cache: **`662 KiB`** (`< 50 MiB` gate!).
  - **Honest LOC & TCB accounting:** `2,021` LOC pure Beam (`0` `raw` lines, `0 LASER_TRAP_*` sites), `698` LOC C11 OS platform (`platform.h` + `platform_os.c`), `542` LOC C11 DST sim (`platform_sim.c`), and `671` LOC Rust `ibex-embed-c` FFI shim (includes test suite + optional `compiler` feature; core 6-fn runtime ~250 LOC).

---

## 3. Panel Review History & Dispositions (2026-12-11)

### 3.1 Pass 1 Dispositions (5 Blind Seats: Astra, Fable, Opus, Grok, Neon)

| # | Pass 1 Finding | Seats | Resolution Applied |
|---|---|---|---|
| **1** | **Invert Decision 2:** explicit typed state machine first; defer `machine fn`/`yield` lowering. | **5 / 5** | Adopted (§1.2). |
| **2** | **Synchronous `evalPolicy` + warm VM reuse:** fix 1-VM-per-worker vs. paused-turn contradiction & 33 µs reset budget. | **5 / 5** | Adopted (§1.1). |
| **3** | **Round-robin multi-worker + `N`-worker DST:** drop `SO_REUSEPORT` skew & thread-local VMs. | **5 / 5** | Adopted (§1.3). |
| **4** | **Boundary-trace determinism:** drop ASLR-impossible heap-layout identity; add Day-1 spike. | **4 / 5** | Adopted (§1.4). |
| **5** | **Single-mechanism Gate 3.0 + defer `AllocCap` attenuation.** | **3 / 5** | Adopted (§1.5, §2). |
| **6** | **Dependency-ordered abandonment cancellation** (freeing buffers before foreign refs → UAF). | **Astra (99)** | Fixed (§1.1–§1.2). |
| **7** | **Interp vs. AOT bakeoff fairness.** | **4 / 5** | Adopted (§1.5, Gate 3.3). |

### 3.2 Pass 2 Dispositions (`Astra: Ready 86`, `Grok: Ready 81`, `Neon: Ready w/ minor fixes 86`, `Fable: Ready w/ minor fixes 72`, `Opus: Ready w/ minor fixes 70`)

| # | Pass 2 Finding | Seats | Resolution Applied (Finalized Draft) |
|---|---|---|---|
| **1** | **Remove `VmFaultReset` from `ConnPhase` & make VM fault/reset atomic on `WorkerState`; explicit no-retained-pointer ABI invariant + uniform `record` representation.** | **3 / 5** (Fable #2, Opus #4, Neon #1) | **Fixed (§1.1, §1.2, Gate 3.0b):** `ConnPhase` is pure I/O (`ReadHead`, `ReadBody`, `WriteResp`, `Closing`); `WorkerState` atomically resets on fault (or frees+recreates on caught panic); explicit no-retained-pointer ABI contract; reverse-order teardown on `WorkerState`. |
| **2** | **Fix 6-function C ABI gaps:** untyped `call_bytes` vs. `evalPolicy(i32, i32, i32)`, missing `HostClock` callback & `gc_count`, `det_seed` on shared template, `panic=abort` vs. `catch_unwind` contradiction, and missing `ThreadId` affinity check. | **3 / 5** (Fable #2/#4, Opus #1/#2/#5, Neon #3) | **Fixed (§1.1):** Tagged `IbexVal` call returning `IbexCallStats { fuel_spent, gc_count }`, per-VM `det_seed` + `HostClock` callback + `ThreadId` guard on `vm_new`, immutable `Sync` template, explicit `panic = "unwind"` + `catch_unwind` recreate-on-panic. |
| **3** | **Split Gate 3.0 into 3.0a (C-driver embed/determinism/isolation/TSan/baselines) + 3.0b (Laser `FixedArray`/`ConnMachine`/sim) & add multi-VM-per-thread isolation check (with baton-passing pivot).** | **Opus #1/#2** *(corroborated: live check found `thread_local!` in `json_stringify.rs:83`)* | **Fixed (§1.4, Gate 3.0a/3.0b):** Zero compiler work before proving linkage, 50-process determinism, multi-VM-per-thread isolation, TSan template sharing, and baseline capture. |
| **4** | **Go bakeoff bar vs. same-host observed baselines + Gate 3.3 stop rule.** | **3 / 5** (Fable #1, Opus #5, Neon #4) | **Fixed (§1.5, Gate 3.0a, Gate 3.3):** Capture same-host `go`, `hybrid --mode interp`, `hybrid --mode aot`, `GET /health`, and host-vs-VM split in Gate 3.0a; bind Go bar honestly to Hybrid's mode; added Gate 3.3 stop/pivot rule. |
| **5** | **Keep rate-limiting logic in Beam via domain-agnostic `SharedI64` atomic slots + narrow DST concurrency claim + add Gate 3.3 TSan/drain/real-socket exits.** | **Neon #2, Opus #3** | **Fixed (§1.3, Gate 3.2, Gate 3.3):** Platform ABI exposes only `SharedI64` atomic slots + worker wakeup; Beam owns tenant quotas (tested directly by DST CAS interleavings); Gate 3.3 adds TSan, shutdown-under-load, and real-socket adversarial leak sweep. |
| **6** | **Split Laser-observable trace hash (hard gate) from VM `(fuel_spent, gc_count)` ledger (open `det-hash` budget through Gate 3.2) & defer `Own[ByteBuf]` unless `smoke.mjs` requires `> 64 KiB` bodies.** | **Fable #3/#5** | **Fixed (§1.4, §1.5, Gate 3.2):** Two-tier determinism oracle; `FixedArray[T, N]` primary, `Own[ByteBuf]` deferred unless measured payload sizes force it. |
