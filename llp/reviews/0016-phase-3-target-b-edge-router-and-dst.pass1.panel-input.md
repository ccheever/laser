You are one reviewer on a panel. Do not spawn agents, clone anything, run remote commands, or edit files. Read only.

IMPORTANT: you have no tools in this session (or must not invoke tools/emit XML tool tags). Review strictly from the frozen document text below.

---
<a id="llp-0016-phase-3-target-b-edge-router-and-dst"></a>

# LLP 0016: Laser v2 Phase 3 — Target B (`a2-edge-router`), Unified Non-Blocking `machine`/`yield`, & Deterministic Simulation (DST)

**Type:** RFC
**Status:** Draft
**Systems:** Language, Compiler, Sunfish, Pilot, Interop, Verification, Runtime
**Author:** Antigravity, requested by ccheever
**Date:** 2026-12-11
**Related:** LLP 0011, LLP 0011.000, LLP 0014, LLP 0015, [NOT-DOING](../rules/NOT-DOING.md)

## Summary

[observed] Phase 2 (Target A — `ibex3` integration, commits `8a0cf434` through `277c7b33` + `LaserPool` SBO) completed all four milestones against live `ibex3` (`expo/ibex3`) with zero handwritten Rust `unsafe`, zero `raw` lines in Beam, and zero observed traps across 20,000+ fuzzed inputs:
- **A0 ([target_a0_link](../targets/target_a0_link)):** Class-1 safe Rust FFI wrapper + portable C11 + `laserc` byte-identical freshness gate.
- **A1 ([target_a1_seam](../targets/target_a1_seam)):** `IBSL v1` + portable `v128` `is_ascii_simd` + Class-2 single-owner `FrameBuffer`/`HostArenaLease` typestate wrappers (`56/56` checks elided, `0 LASER_TRAP_*`, **`0.730×` Rust** on `is_ascii_simd`, **`0.853×` Rust** on `validate_ibsl_v1`, `0/10,000` parity diffs, ASan+UBSan + `mem::forget` + `gc_stress` clean).
- **A2 ([target_a2_ibc](../targets/target_a2_ibc)):** Full 147-opcode `.ibc` v2 header + decoder + Stage 2b `Pool[BlockState]` CFG verifier (`0 LASER_TRAP_*` in `ibc_header.c` and `ibc_decode.c`, `0/10,000` fuzz diffs, **`0.761×` Rust** on Bucket 1 Leaf/Arena and **`0.944×` Rust** on Bucket 2 Pool+CFG after adding 2 KiB stack SBO + lazy bump allocation to `LaserPool`).
- **A3 ([target_a3_dispatch](../targets/target_a3_dispatch)):** `--emit-inline-header` `no_gc` arithmetic/comparison/`IncAndJLessN` dispatch slice (`0 LASER_TRAP_*` in handler bodies, `0` non-inlined calls in `-O3` asm, identical `7` spills/`8` reloads to hand-written C, **`0.996×–1.006×` C** on `m-loop` and **`0.998×–1.002×` C** on `j1-arith`, ASan+UBSan + Law-3 `LSR1006` clean).

[inferred] **Scope of this RFC:** Phase 3 moves Laser from **embedding inside Rust/C subsystems (Target A)** to **owning the entire native host application layer paired with `ibex3` (Target B: `a2-edge-router`)**, exercising four architectural load-bearers not yet tested by Target A:
1. **Stackless `machine`/`yield` lowering + abandonment bulk-cancellation** over Law-3-clean flat connection frames in `Pool[Conn]`.
2. **One unified non-blocking I/O & platform protocol** (`std::platform::os` `epoll`/`kqueue` vs. `std::platform::sim` FoundationDB-style seeded DST with virtual time, `buggify`, and `assert_sometimes!`).
3. **Narrow `ibex3` host-embedding & determinism contract** (scheduled turn atoms, `RealmTemplate` pooling, deterministic clock/RNG/GC triggers, and honest host boundary).
4. **Target B (`a2-edge-router`) head-to-head against Go and Rust-Ibex-Hybrid** (`ibex3` `bench/go-vs-ibx/track2/a2-edge-router`), gated by a mandatory **Phase-3.0 Vertical Slice Gate** before full HTTP/1.1 + HMAC-SHA256 + benchmark work begins.

---

## 1. Fundamental Architectural Decisions (For Panel Scrutiny)

### 1.1 Decision 1 — Host Entry Point & `ibex3` Embedding Boundary (Pure C-Linked `libibex_embed.a` vs. Thin Rust Host Shim)

[observed] `ibex3`'s production `a2-edge-router` hybrid (`bench/go-vs-ibx/track2/a2-edge-router/hybrid/src/main.rs`) is 757 lines of Rust: ~560 lines of HTTP/1.1 Keep-Alive parsing/framing/buffering/response writing + worker thread pool, ~120 lines of CLI/listener/rate-limit plumbing, and ~60 lines driving `ibex-vm::Vm` (`init_vm`, `set_fuel_budget`, `call_value`, `from_js`). `ibex3` itself is implemented in Rust (`ibex-vm`, `ibex-heap`, `ibex-bc`, `ibex-aot-rt`) with no pre-existing C-callable `ibex_vm_*` staticlib crate (`crates/ibex-native-abi` targets guest/mobile bindings, not host server embedding).

[inferred] **Proposed Design (Option A — Narrow C-ABI `ibex-embed-c` Staticlib Driven by Pure Laser `main`):**
- Add a tiny (~180–250 LOC) additive Rust crate `ibex-embed-c` (`crate-type = ["staticlib"]`) exporting strictly **8 opaque-handle C ABI functions** for host embedding:
  1. `ibex_embed_template_new(const uint8_t *ibc, size_t len, uint32_t det_seed, IbexEmbedTemplate **out) -> int32_t` (verifies `.ibc`, compiles/captures locked-down `RealmTemplate`, seeds deterministic clock/RNG/hasher when `det_seed != 0`).
  2. `ibex_embed_vm_new(const IbexEmbedTemplate *tmpl, uint32_t max_heap_bytes, uint64_t fuel_budget, IbexEmbedVm **out) -> int32_t` (allocates pooled `Vm` shell).
  3. `ibex_embed_vm_reset(IbexEmbedVm *vm, const IbexEmbedTemplate *tmpl, uint64_t fuel_budget) -> int32_t` (in-place ~33 µs `reset_from_template`).
  4. `ibex_embed_vm_step_call_i32(IbexEmbedVm *vm, uint32_t fn_slot, const int32_t *args, uint32_t argc, uint64_t fuel_slice, int32_t *out_i32) -> int32_t` returning `IBEX_STEP_DONE (0) | IBEX_STEP_PAUSED_FUEL (1) | IBEX_STEP_PARKED_IO (2) | IBEX_STEP_OOM (3) | IBEX_STEP_ERR (4)`.
  5. `ibex_embed_vm_resume(IbexEmbedVm *vm, const uint8_t *io_bytes, uint32_t io_len, uint64_t fuel_slice, int32_t *out_i32) -> int32_t` (settles pending `HostPromise` or resumes fuel-paused turn).
  6. `ibex_embed_vm_pin_bytes(IbexEmbedVm *vm, const uint8_t *ptr, uint32_t len, uint32_t *out_lease_id) -> int32_t` + `ibex_embed_vm_reclaim_lease(IbexEmbedVm *vm, uint32_t lease_id) -> int32_t` (backed by Rust/Laser-owned non-moving buffer pinned until reclaim/reset; copy-on-promotion on reclaim).
  7. `ibex_embed_vm_abandon(IbexEmbedVm *vm) -> void` (aborts any parked turn, cancels pending host leases/promises, resets/poisons cleanly without unwinding).
  8. `ibex_embed_vm_free` / `ibex_embed_template_free`.
- **Laser owns `main` and 100% of router, HTTP/1.1, HMAC-SHA256, JSON, rate-limiting, scheduler, and DST code** — linking directly against cached `libibex_embed_c.a` via Sunfish (`< 2 s` Laser-clean release build, `< 200 ms` dev incremental rebuild, zero Cargo invocation in the Laser inner loop!).
- **Explicit fallback (Option B, per `LLP 0014 §3.1`):** If linking `libibex_embed_c.a` into a pure-Laser binary hits Rust `std` allocator/panic/CRT symbol collisions on Linux/macOS that take > 1 day to resolve, keep the exact same 8-function boundary driven from a <= 40 LOC Rust `main()` shim (zero business/HTTP/router logic and zero handwritten `unsafe` in Rust; re-labeled honestly in the final report).

### 1.2 Decision 2 — Concurrency & Scheduler Model (Thread-Per-Core Event Loops + `machine`/`yield` vs. Blocking Worker Pool)

[observed] `a2-edge-router`'s Rust hybrid uses 8 OS worker threads with blocking `TcpStream::read`/`write_all` + one `Vm` per worker thread, hitting `175k req/s` / `70 µs` p99 on Apple Silicon (`9.1 MiB` RSS) vs. Go's `106k req/s` / `172 µs` p99 (`19.6 MiB` RSS). Meanwhile `LLP 0011 §2.2` mandates **one unified non-blocking execution protocol** where production (`std::platform::os`) and DST (`std::platform::sim`) drive the **exact same stackless `machine` state machines** with zero blocking libc I/O on fueled paths.

[inferred] **Proposed Design:**
- **Single-threaded event-loop core per worker (shared-nothing thread-per-core in OS mode; 1-thread deterministic loop in DST mode):**
  - Each connection is a **stackless Laser `machine`** stored in a caller-owned `Pool[ConnMachine]` (`Handle[ConnMachine]`).
  - Each `machine` suspends **only** via `yield IoReq` (`Recv`, `Send`, `VmStep`, `Sleep`, `Accept`) and resumes with `IoResp` — **obeying Law 3 strictly** (Tier-0 compile error if any `Slice`/`MutSlice`/`View` is live across `yield`).
  - **Production (`std::platform::os`):** `N` pinned worker threads (default `min(8, cores)` or `--workers N`), each owning its own `epoll` (Linux) / `kqueue` (macOS) reactor + `Pool[ConnMachine]` + thread-local `IbexEmbedVm` shell (zero cross-thread VM locking!). Listeners accept via `SO_REUSEPORT` (or 1 accept thread handing FDs over lock-free ring/pipe); per-tenant rate-limit counters use 64B cache-line-padded atomics inside a tiny audited `std::sync` C helper (`< 40` LOC).
  - **DST (`std::platform::sim`):** Compiles the **exact same `a2_router.lsr` connection `machine` and HTTP/HMAC/JSON/policy modules** with `--platform=sim`, linking an in-memory priority-queue scheduler (virtual nanosecond clock, seeded `SimRng`, adversarial 1-byte TCP splitting, partial writes, random client resets, `buggify(id)` fault injection, and `assert_sometimes!` coverage counters).
- **Risk & Honest Tradeoff:** Implementing a general `machine`/`yield` compiler pass is non-trivial. To prevent Phase-3 scope creep, we restrict Phase 3 `machine` lowering to a **flat, non-recursive coroutine transform** (explicit `machine fn` with `yield` allowed only directly inside the `machine fn` body — **no nested async call stacks** in Phase 3; helper functions like HTTP parse, HMAC, JSON parse, and response format remain ordinary synchronous Tier-1/Tier-2 `fn`s!).

### 1.3 Decision 3 — Abandonment Bulk-Cancellation & Linear Protocol Tokens Across `yield`

[observed] `LLP 0014 §1.1` established compositional linearity: a `Pool[ConnMachine]` holding `LinearProtocol` fields (`TcpSocket`, `HostArenaLease`) is itself `LinearProtocol` on normal paths, and `LaserLayoutDesc.drop_fn` invoking single-argument cancellation consumers (`close_socket(move sock)`, `reclaim_lease(move lease)`) is reachable **only from explicit abandonment / cancellation**.

[inferred] **Proposed Design:**
- Every generated `machine` frame record carries:
  - `uint32_t _state;` (resume discriminant, `0` = start, `UINT32_MAX` = done/abandoned)
  - Flat slots for every local live across at least one `yield` point (zero-initialized on creation).
  - A compiler-generated `cancel_<machine>(<MachineFrame> *f)` function switching on `f->_state` to run:
    1. Explicit `DropLocal` on live `AffineRaii` fields (`Arena`, `Pool`, `Own[ByteBuf]`) in reverse declaration order.
    2. Single-argument cancellation consumers on every live `LinearProtocol` field (`TcpSocket`, `HostArenaLease`) active at that exact `_state`.
    3. Setting `f->_state = UINT32_MAX` (idempotent; calling cancel twice is a no-op).
- **Tier-0 Law-3 checks on `machine fn`:**
  1. No `SecondClass*` view (`Slice`, `MutSlice`, `View`, `MutView`, `Ptr32`) may be live across any `yield`.
  2. Every `LinearProtocol` local live at a `yield` point MUST have a declared single-argument cancellation consumer (`@cancel(fn_name)`).
  3. Calling `abandon(move machine)` or `pool.abandon_handle(h)` invokes `cancel_<machine>` and frees the slot deterministically — tested under ASan/UBSan + DST fault injection (client disconnect mid-header, mid-body, mid-VM-turn, fuel exhaustion, OOM).

### 1.4 Decision 4 — Deterministic `ibex3` Execution Mode for Unified DST

[observed] `ibex3` already has `HostClock::Fixed`/`Callback`, `HostRng`, `VmConfig.fuel_budget`, and deterministic fuel stepping (`fuel.rs`, `host.rs`). However, two subtle non-determinism sources remain in real `ibex3`:
1. Rust `std::collections::HashMap` (SipHash randomized per process in `VmRoots.template_cache`, `RealmTemplate`, `ShapeTable`, or `ibex-vm` maps) if iteration order ever leaks into allocation or output order.
2. Uncontrolled `IBEX_GC_STRESS=1` vs. deterministic GC trigger points (forcing GC every allocation changes timing/OOM thresholds arbitrarily unless driven predictably).

[inferred] **Proposed Design:**
- In `ibex-embed-c`'s deterministic mode (`det_seed != 0`):
  - Inject `HostClock::Callback` reading `std::platform::sim`'s virtual clock and `HostRng` backed by a deterministic SplitMix64 seeded from `det_seed`.
  - Keep `VmConfig.deadline = None` (zero wall-clock syscalls; 100% deterministic fuel units).
  - Drive GC deterministically via exact nursery-bytes / fuel-step counter (plus an opt-in `ibex_embed_vm_force_gc(vm)` hook invoked by `sim` on `buggify("gc_before_resume")` ticks) so two runs with identical `(seed, fault_profile)` execute bit-identical VM steps, GC cycles, heap layouts, and response byte streams.
  - **Audit check before Phase-3.0 exit:** Run 50 repeated DST executions across 2 separate OS processes with the same seed and assert **100% bit-identical trace hash** (transcript + response bytes + fuel spent + GC count); if any `HashMap` seed leak breaks cross-process determinism, replace that map's hasher in `ibex-embed-c` or isolate it explicitly.

### 1.5 Decision 5 — Compiler Extensions Strictly Scoped for Phase 3 (And What Stays Out)

**Adding in Phase 3 (minimum set to run Target B cleanly with zero `raw` in app code):**
1. **Flat stackless `machine fn` + `yield` lowering** in `laser-ir` + `laser-verify` + `laser-emit-c` (with Law-3 zero-views-across-yield check and state-indexed `cancel_<machine>` generation).
2. **`FixedArray[T, N]` stack arrays & `Own[ByteBuf]` growable owned byte buffer** (needed for `conn.rx_buf` / `conn.tx_buf`, SHA-256 64-byte blocks, and stack scratch without `raw`).
3. **Minimal `std::crypto::sha256` / `hmac_sha256` (pure certified Laser + optional SHA-NI/ARMv8-crypto behind scalar differential oracle)** + **minimal `std::json` / `std::http1` sans-I/O modules** (verified zero-trap `Span`-returning parsers, `certify: bounds_eliminated, no_trap` on hot loops).
4. **Swappable Platform ABI (`--platform=os` vs. `--platform=sim`)** with narrow C11 runtime implementations (`platform_os.c`: non-blocking `epoll`/`kqueue` TCP + `SO_REUSEPORT` + padded atomic counters; `platform_sim.c`: seeded virtual-time network + fault injector + `buggify` + `assert_sometimes!` ledger).
5. **Affine capability attenuation (`AllocCap.sub_budget`, `NetCap`)** enforced at Tier-0 (linear/affine capability values passed explicitly from `main`, charging `Own[ByteBuf]` and `HostArenaLease` bytes against the tenant/connection sub-budget).

**Explicitly NOT doing in Phase 3 (remains in `NOT-DOING.md` / deferred to Phase 4):**
- TLS / HTTP/2 / HTTP/3 (Target B is plaintext HTTP/1.1 + HMAC-SHA256 only, matching `a2-edge-router/hybrid/SPEC.md`).
- General recursive/nested `async`/`await` call-stack lowering (only flat `machine fn` with synchronous helpers).
- Copy-and-Patch dev JIT (only triggered if cached Clang `-O0` + `lld` misses the `< 200 ms` Target B incremental dev build bar).
- Lean 4 witness checker, Z3 Tier-2 `SAT_A`/`SAT_M`, Core-C lift-back, or Alive2 CI (all Phase 4).

---

## 2. Mandatory Staged Execution Plan & Hard Gates

### Gate 3.0 — Phase-3.0 Vertical Slice Gate (MANDATORY BEFORE FULL ROUTER!)
Per `LLP 0014 §3.1 #3`, build and verify **ONE end-to-end live request** before implementing keep-alive, HMAC-SHA256, JSON, or rate limiting:
- A minimal `machine fn handle_one(...)` accepts one request, pins a `HostArenaLease` into live `ibex3` (`ibex-embed-c`), enters a JS turn that:
  1. hits a fuel pause (`IBEX_STEP_PAUSED_FUEL`),
  2. parks on a simulated/OS host I/O read (`IBEX_STEP_PARKED_IO`),
  3. resumes with bytes (`ibex_embed_vm_resume`), and
  4. returns a response — AND survives **cancellation mid-turn, fuel exhaustion, and OOM** cleanly under **BOTH** `--platform=os` and `--platform=sim`, plus Clang ASan+UBSan (`0` leaks, `0` UAF, `0` double-cancel) and cross-process bit-identical DST trace hash!
- **Stop/Pivot Rule 3.0:**
  - If pure-Laser linking of `libibex_embed_c.a` hits unresolved Rust CRT/allocator symbol conflicts after 1 day, pivot immediately to Decision 1 Option B (<= 40 LOC Rust `main()` shim driving the exact same Laser router + `ibex-embed-c` boundary).
  - If flat `machine`/`yield` lowering requires `> 1,500` LOC of compiler code or introduces unresolved soundness holes in Law 3 / cancellation, simplify to an explicit typed state-machine enum + `@cancel` hook before proceeding to Gate 3.1.

### Gate 3.1 — Sans-I/O HTTP/1.1, HMAC-SHA256, JSON & Rate-Limit Kernels (Verified Tier-1)
- Implement `http1_parse.lsr` (anti-smuggling: rejects dual `Content-Length`, `Transfer-Encoding` + `Content-Length`, malformed headers, oversized bodies; strong-prefix across 1-byte TCP splits), `hmac_sha256.lsr` (RFC 4231 test vectors + constant-time `ct_eq`), `webhook_json.lsr` (exact `a2-edge-router` schema + RFC-8259 response formatter).
- **Exit gate:** `100%` Tier-1 check deletion (`0 LASER_TRAP_*` in hot parsers/crypto/formatter), 3-arm parity (`-O3 == ASan/UBSan == Pilot`), and 10,000-case fuzzed HTTP/1.1 + JSON differential parity against `a2-edge-router/hybrid`.

### Gate 3.2 — Full Target B (`a2-edge-router`) on `--platform=sim` (FDB-Style DST)
- Wire the full `a2-edge-router` spec (`GET /health`, `POST /__shutdown`, `POST /webhook/{alpha,beta,gamma,delta}` with HMAC, JSON, atomic rate limits, and live `ibex3` `evalPolicy` invoked on **every** valid webhook request!).
- **Exit gate:**
  - 1,000 seeded DST runs injecting 1-byte TCP splits, pipelined keep-alive bursts, half-closed sockets, client disconnects mid-header/mid-body/mid-VM-turn, `buggify` GC triggers, tenant fuel exhaustion, and per-tenant OOM.
  - **100% bit-identical cross-process replay** on identical seeds.
  - **`assert_sometimes!` CI gate** proving every fault branch (partial header, partial body, 401/400/429/404, fuel pause, mid-turn cancel, OOM abandon) actually executed across the swarm.
  - **No-restart leak sweep:** 0 live sockets, 0 live `HostArenaLease`s, 0 live `Pool[ConnMachine]` slots, and flat RSS after draining 10,000 simulated connections under ASan+UBSan.

### Gate 3.3 — Same-Host Head-to-Head Production Bakeoff (`--platform=os` vs. Go & Rust-Ibex-Hybrid)
- Run the exact `ibex3` `bench/go-vs-ibx/track2/a2-edge-router` C11 Keep-Alive load generator (`20,000` requests, `8` concurrent connections, verified `evalPolicy` in `ibex-vm` on **every** webhook request, median-of-5 trials) on the **same Linux host** against:
  1. `a2-edge-router` Go baseline (`bench/go-vs-ibx/track2/a2-edge-router/go`)
  2. `a2-edge-router` Rust-Ibex-Hybrid (`bench/go-vs-ibx/track2/a2-edge-router/hybrid`, `--mode interp` and `--mode aot`)
  3. **Laser Target B (`targets/target_b_edge_router`, `--platform=os`)**
- **Exit bars (relative to same-host baselines, honest hardware normalization):**
  - **Throughput & p99 latency:** Beat same-host Go (`> 1.3×` req/s, `< 0.7×` p99) and match/beat same-host Rust-Ibex-Hybrid (`>= 0.95×` req/s, `<= 1.05×` p99).
  - **Build latency (Laser-clean against cached `libibex_embed_c.a`):** `< 2 s` clean `-O3` release build, `< 200 ms` dev incremental rebuild (`-O0` + `lld` + Sunfish early cutoff). *(If dev incremental misses `< 200 ms`, record Clang `-O0` phase attribution before considering Copy-and-Patch.)*
  - **Disk & binary footprint:** `< 50 MiB` shared Sunfish cache, `<= 1.0×` Rust-Ibex-Hybrid stripped binary size & peak RSS.
  - **Audit (`laser audit`):** `0` `raw` lines in application code, `0` blocking libc I/O on fueled paths, explicit both-side FFI/platform LOC accounting (`platform_os.c` + `ibex-embed-c` vs. 757 LOC Rust host).

---

## 3. Open Questions for the Panel

1. **Decision 1 (`ibex-embed-c` staticlib + pure Laser `main` vs. thin Rust `main`):** Is the 8-function opaque-handle C ABI the right seam for `ibex3` hosting, or does `ibex-aot` / `RealmTemplate` / `HostArenaLease` need a different boundary shape (e.g., passing pre-registered `TypedSlab` or `FrameBuffer` handles instead of `int32_t *args`)?
2. **Decision 2 (Flat `machine fn` + `yield` compiler lowering vs. explicit library state machine):** Is adding a flat stackless `machine`/`yield` compiler pass right now justified for Target B, or would an explicit typed state enum + `@cancel` hook give 95% of the Law-3 & DST value at a fraction of the compiler risk?
3. **Decision 3 (Thread-per-core `epoll`/`kqueue` reactor vs. keeping single-threaded event loop first):** Does `a2-edge-router` (`8` concurrent connections, `20k` reqs) actually need multi-threaded `SO_REUSEPORT` in Gate 3.3 to beat Go and match Rust-Ibex-Hybrid, and does adding OS threads weaken the single-scheduler DST story unless worker scheduling is cleanly factored?
4. **Decision 4 (Determinism of live `ibex3` under DST):** Are there hidden non-determinism traps inside `ibex-vm` / `ibex-heap` / `RealmTemplate` beyond `HostClock`, `HostRng`, `deadline`, and `HashMap` seeds that will break cross-process bit-identical replay?
5. **Phase-3.0 Gate & Target B Scope:** Is anything load-bearing missing from Gate 3.0 or `a2-edge-router` (e.g., chunked transfer encoding, `Expect: 100-continue`, or `ibex-aot` mode parity with `a2-edge-router/hybrid`) that would make the same-host bakeoff unfair?

---

Report only fundamental issues: wrong problem, wrong approach, a load-bearing assumption that does not hold, a materially simpler design, a constraint that breaks it. At most five, most serious first. For each: the issue, why it is fundamental, and what you would do instead.

Do not report nitpicks, naming, edge cases, or details that implementation will surface. If you have no fundamental concerns, say so — that is a useful answer.
For any directional decision in §1/§3: state which option you would choose and your confidence as a number (0–100).
