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

### Gate 3.0a — C-Driver Embed, Determinism, Multi-VM Isolation & Same-Host Baseline Spike (Zero Compiler Work!)
- **What:** Build `ibex-embed-c` (`panic = "unwind"`, 6 functions, `IbexVal`, `IbexCallStats`, per-VM `det_seed` + `HostClock` callback, thread-affinity check) + a ~100-line C driver (identical linkage topology to `laserc`'s C output) — **before touching `laserc`**.
- **Exit checks:**
  1. Pure C `main` links `libibex_embed_c.a` cleanly (1-day stop rule → Option B `<= 40` LOC Rust `main()` shim if CRT conflicts arise).
  2. **50/50 ASLR-on cross-process determinism** on Laser-observable boundary hash + compared `(fuel_spent, gc_count)` ledger.
  3. **Multi-VM-per-thread isolation check** (1 VM alone vs. 8 VMs interleaved on 1 thread produce identical per-VM traces; pivot to baton-passing 1-thread-per-VM sim if coupled).
  4. **Shared `IbexEmbedTemplate` TSan test** (8 OS threads calling `vm_new` + `vm_call` + fault `vm_reset` + caught-panic recreate concurrently, zero TSan findings) + `no-retained-pointer` ASan test (caller overwrites/frees input buffer immediately after `vm_call` returns).
  5. **Baseline capture:** Record same-host Linux numbers for `a2-edge-router/go`, `hybrid --mode interp`, `hybrid --mode aot`, `GET /health`, and Hybrid host-vs-VM µs/req split, plus confirm max body size in `smoke.mjs`/`run-track2.mjs`.

### Gate 3.0b — `FixedArray`, Explicit `ConnMachine`, & 1-Worker Sim Cancellation Slice
- **What:** Add `FixedArray[T, N]` to `laserc`, implement minimal `platform_sim.c` (1 worker) + explicit uniform-ownership `ConnMachine` (`ReadHead`, `ReadBody`, `WriteResp`, `Closing`) + `WorkerState` atomic VM call/fault-reset.
- **Exit checks:** Pure Laser binary handles 1 simulated request through live `ibex-embed-c`, survives cancellation/abandonment at every `ConnPhase` (`ReadHead`, `ReadBody`, `WriteResp`, `Closing`) + VM fault reset + caught panic recreate under Clang ASan+UBSan (`0` leaks, `0` UAF, reverse-order `WorkerState` teardown verified).

### Gate 3.1 — Verified Tier-1 Sans-I/O Kernels (`http1_parse`, `hmac_sha256`, `webhook_json`)
- **What:** Implement and verify all Target B hot-path byte/crypto/JSON kernels in pure Beam (`0` `raw` lines), matching `a2-edge-router/hybrid/SPEC.md` byte-for-byte.
- **Exit checks:** `100%` Tier-1 check deletion (`0 LASER_TRAP_*` in hot loops), 3-arm parity (`-O3 == ASan/UBSan == Pilot`), RFC 4231 HMAC-SHA256 vectors, and 10,000-case differential fuzz parity against `a2-edge-router/hybrid` (`0` disagreements, `0` traps).

### Gate 3.2 — Full Target B (`a2-edge-router`) on `N`-Worker `--platform=sim` DST Swarm
- **What:** Wire complete `a2-edge-router` (`GET /health`, `POST /__shutdown`, `POST /webhook/{alpha,beta,gamma,delta}` with Beam-authored rate limits over `SharedI64` atomic slots) across **`N = 8` logical `WorkerState`s** in `--platform=sim`.
- **Exit checks:**
  - `1,000` seeded DST runs injecting 1-byte TCP splits, Keep-Alive pipelining, half-closed sockets, disconnects at every `ConnPhase`, `buggify("gc_tick")`, tenant fuel exhaustion + reset, OOM + reset, simulated CAS contention on `delta` (limit = 3), and cross-worker `/__shutdown` broadcast.
  - **100% bit-identical cross-process Laser-observable boundary hash** on identical seeds (+ monitored `(fuel_spent, gc_count)` ledger with `det-hash` patch budget still open if any divergence surfaces under multi-VM/OOM/GC stress).
  - **`assert_sometimes!` ledger** confirming every fault/status path (`401`, `400`, `429`, `404`, partial split, CAS retry, OOF/OOM reset, mid-flight cancel, shutdown drain) executed.
  - **No-restart leak sweep:** `0` leaked sockets, `0` leaked `Pool[ConnMachine]` slots, `0` ASan/UBSan findings after 10,000 simulated connections.

### Gate 3.3 — `--platform=os` Multi-Worker Reactor, Concurrency Verification, & Same-Host Bakeoff
- **What:** Implement `platform_os.c` (`N = min(8, cores)` OS threads, round-robin acceptor FD handoff, opportunistic non-blocking I/O + `epoll`/`kqueue`, 64B-padded `SharedI64` atomics, cross-worker wakeup).
- **Correctness exit checks (closing Opus Pass 2 #3):**
  1. `bench/go-vs-ibx/track2/a2-edge-router/smoke.mjs` passes verbatim.
  2. **Clang TSan clean** under multi-connection bakeoff load.
  3. **Shutdown-under-load drain test** (`POST /__shutdown` while 8 connections are actively streaming).
  4. **Real-socket adversarial no-restart leak sweep** (split writes + client RST mid-header/mid-body across 1,000 connections under ASan+UBSan, `0` FD/memory leaks).
- **Performance, build & audit exit checks (same Linux host, `20,000` reqs, `8` Keep-Alive conns, median-of-5):**
  - Match/beat same-host Hybrid `--mode interp` (`>= 0.95×` req/s, `<= 1.05×` p99, plus host-only µs/req reported).
  - Beat same-host Go on `GET /health` and clear `> 1.3×` Go req/s / `< 0.7×` p99 on `/webhook/*` in the same VM mode (`interp` or `aot`) Hybrid uses to clear it.
  - Laser-clean builds against cached `ibex-embed-c`: `< 2 s` release (`-O3`), `< 200 ms` dev incremental (`-O0` + `lld` + Sunfish early cutoff, using `cdylib` if needed).
  - `< 50 MiB` Sunfish cache, `<= 1.0×` Hybrid stripped binary size & peak RSS.
  - `laser audit`: `0` `raw` lines in Beam app code, `0` blocking libc I/O on fueled paths, explicit LOC accounting (`platform_os.c` + `ibex-embed-c` including its `extern "C"` Rust `unsafe` boundary vs. Hybrid's 757 LOC Rust host).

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
