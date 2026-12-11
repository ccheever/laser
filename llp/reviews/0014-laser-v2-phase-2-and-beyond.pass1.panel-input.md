# LLP 0014 — panel input (Pass 1 frozen packet)

**Document:** [LLP 0014](../0014-laser-v2-phase-2-and-beyond.rfc.md), Pass 1 draft (2026-12-11, SHA-256 `633b9bf221f9ea34e35246fc0302a423e887922566fc22c8a5cd2d005b0bd0f1`)
**Date:** 2026-12-11
**Seats asked:** GPT (`codex exec -m gpt-6-astra -c model_reasoning_effort="max" -s read-only`), Claude (`claude -p --model claude-fable-5-1 --effort xhigh --tools ""`), xAI (`grok -p -m grok-4.7 --reasoning-effort xhigh --deny "*"`). `muse` binary is not installed on this host, so the panel sat three per the `panel` skill.
**Method:** `panel` skill; all seats mutually blind; Pass 1 on this exact text.
**Packet SHA-256:** `6a57246382acb08c51047820a07fa68a01a1b4a6a68b3cc7cd6cc0255dfcab7d`

[observed] The text every seat received, unabridged:

---

IMPORTANT: you have no tools in this session; every tool call will be denied. Review from the text below only.

You are one reviewer on a panel (Pass 1). Do not spawn agents, clone anything, run remote
commands, or edit files. Read only.

Context. Laser v2 is an agent-native, cheaply verifiable systems language (Beam syntax) built
to pair with `ibex3` (our fast 0.87 MiB JS/TS VM), replacing Rust as the native lower half
of our stack. Phase 0 (LLP 0011.000), Phase 1 (`727e5872`), and Phase 2.0 hardening (`3b699518`)
are already implemented and passing in `crates/laser-*` (zero external crates, 1.3 MiB binary,
4,000-execution 3-arm differential fuzzer green, multi-module Sunfish early cutoff green,
layout-descriptor `LaserArena`/`LaserPool` runtime ASan/UBSan green).

Now we are entering Phase 2 (live `ibex3` Target A integration: A1 seam, A2 `.ibc` verifier,
A3 dispatch), Phase 3 (Target B pure-Laser + `ibex3` `a2-edge-router` + FoundationDB-style DST),
and Phase 4 (Tier-2 `SAT_A` SMT, Lean 4 witness checking, and Core-C lift-back TCB closure).

The Phase 2–4 RFC under review (LLP 0014, Pass 1 draft) follows verbatim:

---

<a id="llp-0014-laser-v2-phase-2-and-beyond"></a>

# LLP 0014: Laser v2 Phase 2–4 Architecture & Delivery Plan (Target A `ibex3` Integration, Target B Pure-Laser Router + DST, and TCB Closure)

**Type:** RFC
**Status:** Draft
**Systems:** Language, Compiler, Sunfish, Pilot, Interop, Verification, Runtime
**Author:** Antigravity, requested by ccheever
**Date:** 2026-12-11
**Related:** LLP 0011, LLP 0011.000, LLP 0012, LLP 0013, [NOT-DOING](../rules/NOT-DOING.md)

## Summary

[observed] Phase 0 ([LLP 0011.000](0011.000-laser-v2-core-spec.spec.md)), Phase 1 (`727e5872`), and Phase 2.0 hardening (`3b699518`) have delivered a working, zero-external-crate `laserc` vertical slice in `crates/laser-*`:
- **Compiler:** `1.3 MiB` release binary (`4.27 s` full workspace build), lossless Beam CST + idempotent `laser fmt`, strict ANF `TypedIR` with Hazelnut `Hole`/`ErrorWrap` total elaboration, Laws 1–6 + 3-level privilege lattice + linear protocol tokens (`FrameBuffer`, `HostArenaLease`) vs. affine RAII (`Arena`, `Pool`, `Own`), BMS `forall` linter, type-safe `UnclosedOctagon`/`ClosedOctagon` integer-tight prover + Farkas certificates, Pilot checked oracle + PBT falsifier, Alive2-safe C11 emitter + `@export_abi` `.h`/`.rs` generator, and BLAKE3-256 multi-module Sunfish CAS with `.lsri` early cutoff and shallow cross-`.o` linking.
- **Measured verification & build loops:** `0.21–3.33 ms` check+verify deleting `3/3` checks on `slab_scan.lsr` and `8/8` checks on `http_head.lsr`; `32.5 ms` cold dev build (`0.32 ms` warm CAS hit); **1,000 randomly generated Beam functions × 4 inputs = 4,000 live executions** passing 100% 3-arm parity (`Native -O3` == `ASan/UBSan` == `Pilot`, which already caught a real `i32::MIN % -1` semantic parity bug in Pilot!).

[inferred] **What Phase 2–4 must prove — and the single biggest risk:**
Phase 1 and Phase 2.0 proved only **Tier 1** (flat kernels, pure byte parsers, and synthetic Tier-2 runtime tests). The real thesis of Laser v2 — that it can replace Rust as the native lower half of `ibex3`, `exact3`, and `snapback6` — stands or falls on **live integration with real `ibex3` (`9fa85c9`)** and **real Tier-2 stateful systems code** (`Arena`/`Pool`/`Handle`, multi-module `.ibc` bytecode verification, `no_gc` dispatch fast paths, and an end-to-end pure-Laser + `ibex3` HTTP router with deterministic simulation).

This RFC specifies the exact technical architecture, `ibex3` integration boundaries, compiler extensions, exit gates, and stop/pivot rules for **Phase 2 (Target A: A1 → A2 → A3)**, **Phase 3 (Target B: `a2-edge-router` + DST)**, and **Phase 4 (Tier-2 `SAT_A` SMT, Lean 4 witness checking, and Edge 3/4 TCB closure)**.

---

## 1. Ground-Truth Inventory of Live `ibex3` Targets (`9fa85c9`)

[observed] Direct inspection of `expo/ibex3` (`9fa85c9`) shows why Target A must be scoped to **exact, live-linked vertical slices** rather than naively attempting to rewrite 35,000+ LOC of JS built-ins up front:

| `ibex3` Subsystem | Actual Size in `ibex3` (`9fa85c9`) | Critical Observation Affecting Laser v2 Design |
|---|---|---|
| `crates/ibex-seam/src/` | 10,616 LOC (14 files; `slab.rs` 1,336, `frame_buffer.rs` 485, `handle.rs` 549, `ffi.rs` 325) | `IBSL v1` is a clean 64-byte header + 24-byte row directory + 8B-aligned fixed-stride rows + UTF-8 string pool (`DEFAULT_DECODE_BUDGET_BYTES = 16 MiB`) + `is_ascii_simd`. Clean C ABI boundary! |
| `crates/ibex-bc/src/` | ~10,000 LOC (`format.rs` 26 KB, `verify.rs` 27 KB, `verify_core.rs` 34 KB, `verify_types.rs` 43 KB) | Two-stage verifier: Stage 1 `verify_module_header` (O(1) eager bounds/magic/section validation) and Stage 2 `verify_function` (per-function instruction stream, CFG jump targets, register bounds, constant/IC indices, exception handlers). Uses `HashMap`/`VecDeque` in Rust today — **ideal Tier-2 `Arena`/`Pool` + EverParse prove-it!** |
| `crates/ibex-vm/src/dispatch*` | 16,547 LOC of C (15 files; `dispatch.c` 1,438, `dispatch_abi.h` 1,416, `dispatch_arith.inc.c` 269) | **CRITICAL OBSERVATION:** Look at `dispatch_arith.inc.c` line 3! Current `ibex3` (`9fa85c9`) **already moved `dispatch.c` to a single computed-goto TU** (`OP_LABEL(OP_ADD, add) { ... NEXT_AT(ip + OP_LEN_ADD); }`, including `dispatch_arith.inc.c`) rather than per-opcode `musttail` functions on Clang 18! And this host has `clang 18.1.3` (no `preserve_none` until Clang 19). |

[inferred] **Important architectural consequence from inspecting `dispatch_arith.inc.c`:**
Instead of building an artificial standalone `musttail` benchmark disconnected from real `ibex3`, Target A3 should:
1. Lower Laser v2 `@dispatch_loop` / `tailcall` dispatch slices cleanly to **BOTH**:
   - **Single-TU computed-goto** (plugging *directly* into `ibex-vm`'s real `dispatch.c` ABI on Clang 18 and all platforms!), **AND**
   - **`[[clang::musttail]]` + `__attribute__((preserve_none))`** (gated on Clang ≥ 19 + `-Werror=unknown-attributes` + LLVM-IR `musttail call preserve_none` verification + zero-frame disassembly golden when Clang 19+ / Apple Clang 16+ is present).
2. That way Target A3 links **live into real `ibex-vm`** today on Clang 18 without waiting for a host compiler upgrade, while keeping the Deegen `preserve_none` path verified and ready!

---

## 2. Phase 2 — Target A: Three Live-Linked `ibex3` Subsystems (A1 → A2 → A3)

### 2.1 Compiler Extensions Required for Phase 2 (`laserc` Phase 2 Core)

To write A1, A2, and A3 in idiomatic Beam without resorting to `raw` hacks:
1. **Portable `v128` (`u8x16`) + Scalar `u64` Bit Primitives (`laser-ir`, `laser-pilot`, `laser-emit-c`):**
   - Implement the exact 12+4 surface from [LLP 0013.006](0013.006-moving-gc-dst-and-simd.research.md): `v128_load_u` (Tier-1 proves `off + 16 <= slice.len`), `v128_splat`, `and`/`or`/`xor`/`andnot`, `add_wrap`/`sub_wrap`/`sub_sat_u`, `max_u`/`min_u`, `cmpeq`/`cmpgt_u`, `shr_u<4>`, `lookup_16` (`_mm_shuffle_epi8` / `vqtbl1q_u8` / portable scalar Pilot oracle), `slide_prev<N>`, `movemask_msb`, `any_nonzero`/`all_ascii`, plus `u64` `prefix_xor` (`clmul64`), `ctz`, `popcnt`, `clear_lsb`.
   - Lower in `laser-emit-c` via `#if defined(__x86_64__)` SSE4.2/SSSE3 + `#if defined(__aarch64__)` NEON + portable C11 scalar fallback — **all tested in 3-arm parity against Pilot's exact lane-by-lane reference semantics**.
2. **First-Class Tier-2 `Arena[T]` & `Pool[T]` Surface Syntax & Lowering:**
   - Wire `Arena.new(inout alloc, budget)`, `arena.push(val)`, `arena.reset()`, `Pool.new(inout alloc, cap)`, `pool.insert(val) -> Handle[T]`, `pool.is_live(h)`, `pool.project_mut(h) -> MutView[T]`, `pool.remove(h)` onto the single-compiled layout-descriptor `LaserArena`/`LaserPool` runtime already verified under ASan/UBSan in `LASER_RT_H` (`3b699518`).
   - Emit deterministic scope-exit / early-`fail` `laser_arena_drop` & `laser_pool_drop` calls for every unmoved `OwnershipKind::AffineRaii` local (zero manual free boilerplate on early `fail` paths!), while keeping `OwnershipKind::LinearProtocol` (`FrameBuffer`, `HostArenaLease`) strictly must-consume.
3. **Byte-Reading Helpers (`read_u16_le`, `read_u32_le`, `read_u64_le`, `read_f64_le`) + Little-Endian `memcpy` Loads:**
   - First-class `TypedIR` slice reads (`SliceReadLe { width: 2|4|8 }`) whose bounds obligation `off + width <= slice.len` is discharged by Tier-1 Octagons + Farkas, emitting strict-aliasing-clean `memcpy` loads (compiled by Clang to single `mov`/`ldr` instructions!).
4. **Generated Safe Rust FFI Wrappers (`emit_rust_ffi` v2) & Multi-Module Static Archive (`lib<pkg>.a`):**
   - Upgrade `laser-emit-c`'s `.rs` emitter to generate complete safe Rust wrappers (`&[u8]` → `LaserSliceU8`, `&mut [T]` → `LaserMutSlice*`, `Result<T, ErrorCode>` from `uint32_t` trap/fail status) so `ibex3` calls Laser functions with **zero handwritten `unsafe` glue on the Rust side**!
   - Add `laser build --static-lib <entry.lsr> -o lib<name>.a` packaging Sunfish CAS `.o` objects via deterministic `ar rcsD`.
5. **Executable Lockstep Seam State Machine (`crates/laser-seam-model`):**
   - Model `FrameBuffer` (`Owned → Locked → Published → Recycled`), `HostArenaLease` (`Owned → LeasedToVm → PausedOnFuel → PromotedAndReclaimed`), and `Ptr32` (`NoGcValid → InvalidatedByMayGc → ReloadedFromRootSlot`) as an executable Rust/Pilot oracle checked in lockstep against live `ibex3` under `IBEX_GC_STRESS=1` + ASan/UBSan.

---

### 2.2 Target A1 — `ibex-seam` Core (`TypedSlab` `IBSL v1` + SIMD ASCII + `FrameBuffer` + `HostArenaLease`)

**Exact Beam modules (in `targets/target_a1_seam/`):**
1. `ibsl_v1.lsr`: Complete `IBSL v1` 64-byte header validator (`SLAB_MAGIC`, `version == 1`, `DEFAULT_DECODE_BUDGET_BYTES <= 16 MiB`, 8-byte alignment of `row_stride`/`rows_offset`/`dir_offset`, overflow-safe `row_count * row_stride` bounds — EverParse anti-malleability!), `row_rev` identity-skip directory scanner (`SLAB_DIR_ENTRY_BYTES == 24`), and zero-copy positional field readers.
2. `simd_utf8.lsr`: Portable `v128` **`is_ascii_simd`** (64-byte unrolled block OR + `all_ascii`, matching `ibex-seam`'s `is_ascii_simd`) + **`validate_utf8_simd`** (`simdutf` 3-table `lookup_16` + `slide_prev` + `sub_sat_u` from [LLP 0013.006](0013.006-moving-gc-dst-and-simd.research.md)).
3. `seam_tokens.lsr`: Linear `FrameBuffer` ping-pong publish/detach state machine + linear `HostArenaLease` turn handoff / copy-on-promotion reclaim protocol.

**Target A1 Exit Gates (head-to-head against `ibex3` `9fa85c9` `crates/ibex-seam`):**
- **Bit-exact parity:** 100% pass on `ibex-seam`'s real `IBSL v1` slab test vectors + 10,000 random fuzzed slabs (valid + malformed/truncated/overflowing) + 3-arm parity (`-O3` == ASan/UBSan == Pilot).
- **Throughput:** `is_ascii_simd` and `IBSL v1` scan + `row_rev` skip at **`≤ 1.0×` (stretch `≤ 0.90×`)** Rust `ibex-seam` wall time on this host.
- **Verification:** `100%` of hot loop bounds/overflow checks deleted at Tier 1 (`0` interior checks emitted in `-O3` C11); `0` lines of `raw` in Beam; `0` handwritten Rust `unsafe` glue (all Rust FFI generated by `laser build --emit-abi`).
- **Build & disk:** `< 200 ms` Laser-clean `-O3` build, `< 10 ms` check, `< 5 MiB` Sunfish cache footprint.

---

### 2.3 Target A2 — `ibex-bc` Two-Stage `.ibc` Bytecode Loader & Verifier (The Tier-2 Prove-It!)

**Why A2 is the most important gate in Phase 2:** A2 is the first real, non-trivial **Tier-2 systems program** — exercising multi-module Beam, `Arena[T]`, `Pool[T]`, `Handle[T]`, layout-passed generics, affine RAII auto-drop on ~20 early `fail VerifyErr.*` paths, `with ... give` single-root projections, and EverParse zero-copy binary parsing!

**Exact Beam modules (in `targets/target_a2_ibc/`):**
1. `ibc_format.lsr`: `IbcHeader` (`IBC_MAGIC`, `IBC_VERSION`, section table bounds, overflow-safe `count <= (len - pos) / elem_size`, exact consumption, trailing-byte rejection) — Stage-1 `verify_module_header`.
2. `ibc_opcodes.lsr`: `comptime`/static opcode length & operand-kind tables matching `ibex-bc/src/spec.rs`.
3. `ibc_verify_fn.lsr`: Stage-2 `verify_function` — decodes variable-width instruction stream in one pass into an `Arena[InstrMeta]`, builds a jump-target offset bitmap, verifies every register operand `< num_regs`, constant/IC/function index in bounds, exception-handler `(try_start, try_end, handler_pc)` valid instruction boundaries, and core register-type lattice joins (`RegType` via `Pool[BlockState]` + worklist in `Arena[u32]`)!

**Target A2 Exit Gates (differential-fuzzed directly against real `ibex-bc::verify`!):**
- **Differential oracle parity:** Run **100% of `ibex-bc`'s existing `verify_tests.rs` corpus** PLUS **10,000 mutated/fuzzed `.ibc` binaries** head-to-head between Laser A2 and Rust `ibex-bc::verify` — **0 accept/reject disagreements** (and 0 ASan/UBSan errors).
- **Runtime:** `≤ 1.0×` Rust `ibex-bc::verify` latency on real compiled JS/TS `.ibc` modules (expecting faster than Rust because `Arena`/`Pool` replaces `HashMap`/`VecDeque` allocations!).
- **Compile time & disk:** `< 300 ms` Laser-clean `-O3` build across all 3 modules, `< 100 ms` incremental edit to `ibc_verify_fn.lsr` with **100% Sunfish early cutoff** on unchanged `ibc_format.o` / `ibc_opcodes.o`, `< 10 MiB` cache.
- **Ergonomics audit:** Record exact LOC comparison (Laser A2 + generated Rust FFI vs. replaced Rust `ibex-bc` lines) and zero `raw` lines in A2.

---

### 2.4 Target A3 — `ibex-vm` `no_gc` Arithmetic/Control Dispatch Fast-Path Slice + Lockstep Seam Model

**Exact Beam modules (in `targets/target_a3_dispatch/`):**
1. `vm_cage.lsr`: `no_gc`-scoped `Ptr32` + `cage_load` / `cage_store_barrier` (emitting `ibex3`'s exact generational write barrier `(obj_off - TEMPLATE_END) >= NURSERY_SIZE && is_nursery_ptr(val)`), `NaN`-box helpers (`FIRST_TAG_BITS = 0xfff9_0000_0000_0000`, `f64_to_u64` canonical NaN), and `RootSlot` boundary.
2. `dispatch_arith.lsr`: Beam implementation of `ibex-vm`'s core `dispatch_arith.inc.c` fast-path handlers (`OP_MOV`, `OP_LOAD_*`, `OP_ADD`/`SUB`/`MUL`/`DIV`/`MOD`, bitwise, comparisons, counted-loop `OP_INC_AND_JLESS_N`, fuel decrement + slow-path outline), compiling cleanly via:
   - **Mode 1 (Computed-Goto Single-TU):** plugs directly into `ibex-vm` on Clang 18 (this host) and all portable targets.
   - **Mode 2 (`musttail` + `preserve_none`):** verified by the LLVM-IR gate (`musttail call preserve_none`) + zero-frame disassembly golden when Clang ≥ 19 / Apple Clang 16+ is available (honestly reporting `skipped: clang < 19` on Clang 18 rather than silently degrading!).
3. `seam_lockstep.lsr` + harness: Executable lockstep seam model running live with `ibex-vm` under `IBEX_GC_STRESS=1` exercising `FrameBuffer` detach, `HostArenaLease` across mid-turn fuel pauses, and `Ptr32` `no_gc` invalidation.

**Target A3 Exit Gates:**
- **Runtime:** Parity (`≤ 1.0×`) with `ibex-vm`'s hand-written C `dispatch_arith.inc.c` on `ibex3`'s `m-loop` / `j1` arithmetic microbenchmarks.
- **Safety & TCB:** `0` stale `Ptr32` uses across `may_gc` (statically enforced at Tier 0 by Law 3); **combined Laser `raw` + both-side FFI shim LOC strictly lower** than the replaced C/Rust slice; lockstep seam model + `IBEX_GC_STRESS=1` + ASan/UBSan 100% green.

---

## 3. Phase 3 — Target B: Pure-Laser + `ibex3` `a2-edge-router` & Unified DST

Once Target A proves Laser v2 can host and accelerate `ibex3` subsystems, Phase 3 builds the first **complete standalone systems application with zero Rust host code**:

### 3.1 Core Runtime Additions (`std::platform::{os, sim}`)
1. **One Unified Non-Blocking Event-Loop Scheduler (`machine` / `yield`):**
   - Every `io(*)` operation (`net.accept`, `net.recv`, `net.send`, `clock.sleep`, `fs.read`) lowers to the **exact same Law-3 suspension** (zero views across `yield`; connection state packed into one flat `Pool[Conn]` slot per Midori's *Asynchronous Everything*, [LLP 0012.007](0012.007-midori-and-singularity.research.md)).
   - **Production platform (`std::platform::os`):** Linux `epoll` (and macOS/iOS `kqueue`) non-blocking event loop — **zero blocking libc calls on fueled paths** (enforced as a hard failure in `laser audit`!).
   - **Simulation platform (`std::platform::sim`):** FoundationDB-style single-threaded discrete-event priority queue with **virtual-time fast-forward**, swarm-gated **`buggify(id)`** (1-byte TCP splits, short writes, client `RST`, mid-fuel `HostArenaLease` pauses, attenuated `alloc.sub_budget(...)` OOM kills), **`assert_sometimes!` hit-count CI gate**, zero-observer-effect logging, and live `ibex3` under `IBEX_GC_STRESS=1`.
2. **Affine Attenuable Capabilities (`RootCaps` → per-tenant sub-caps):**
   - `main(move caps: RootCaps)` receives platform-bound root capabilities (`alloc`, `net`, `clock`, `rng`).
   - Each tenant request derives `alloc.sub_budget(4 * MiB)` and `net.allow_hosts(...)` (Austral model); on OOM or fuel exhaustion, **abandon** the isolated `ibex3` realm (`RealmTemplate` 33 µs reset) + request `Arena` cleanly without unwinding (`BEAM`/`Midori` model).
3. **Zero-Copy HTTP/1.1 Keep-Alive Parser + Finalizer Response Serializer:**
   - Extend `examples/http_head.lsr` with full non-malleable keep-alive framing (reject duplicate `Content-Length`, `CL`+`TE` conflicts, obs-fold, bare `\n`), HMAC-SHA256 signature verification (using `@laser/std/crypto`), and EverParse's **placeholder + backpatch finalizer** into `conn.tx_buf`.
4. **Sunfish Phase 3:** Upgrade to Suspending + batched monadic constructive traces (`--platform=os` ↔ `--platform=sim` zero-thrash switching) + CI `strace` undeclared-I/O audit.
5. **Measured Dev-Backend Escape Hatch:** Evaluate flat **Copy-and-Patch over `TypedIR`** ([LLP 0013.004](0013.004-copy-and-patch-and-deegen.research.md)) **if and only if** cached Clang `-O0` + `lld` misses `< 150 ms` incremental on Target B or Pilot bottlenecks DST sweeps.

### 3.2 Target B Exit Gates (vs. Go & Rust-Ibex-Hybrid in `ibex3` `LLP 0020.024`)
- **Throughput & tail latency:** `≥ 175k req/s`, `≤ 70 µs` p99 on 20k signed HTTP/1.1 Keep-Alive requests across 8 connections (beating Go's `106k req/s` / `172 µs` p99 and matching/beating Rust-Ibex-Hybrid).
- **Build time & disk:** `< 2 s` Laser-clean `-O3` release build (against pinned `libibex3.a`), `< 200 ms` dev incremental rebuild, `< 50 MiB` Sunfish cache across worktrees.
- **Footprint:** `≤ 3.0 MiB` stripped binary, `≤ 9.0 MiB` peak RSS.
- **DST & Agent Ergonomics:** 100% bit-identical deterministic replay across simulated network faults, 1-byte TCP splits, mid-fuel `HostArenaLease` cancellation, and tenant OOM kills; `0` leaked sockets/leases/realms across 10,000-request no-restart sweeps; blind frontier agent authoring trial measures fewer repair turns and lower wall time than Rust-Ibex-Hybrid.

---

## 4. Phase 4 — Tier-2 `SAT_A` SMT, Lean 4 Witness Checking, & TCB Closure

1. **Edge 2 (`TypedIR` → Safety & Contracts):**
   - Lower BMS-validated `forall` contracts via **`SAT_A`/`SAT_M` phased instantiation** straight to quantifier-free `QF_UFLIA`/`QF_UF` (Z3/Bitwuzla), CI-tested with **Mariposa assertion shuffling + α-renaming + reseeding** and cached per-function (`FnVerifyVC`) in Sunfish.
   - Build a small **Lean 4 natively-compiled witness checker** verifying BLAST-style per-block octagon invariants + per-edge **Farkas linear-combination reflection certificates** bound to `TypedIR` + `--spec-lock` BLAKE3 hashes — **removing both `laser-verify` and Z3 from the release TCB**!
   - Prove the Phase-2 executable lockstep seam model in Lean 4 bound to the same hashes.
2. **Edge 3 (`TypedIR` → Core-C):**
   - Emit an untrusted block/variable/guard simulation map from `laser-emit-c` and build a ~1–3k LOC **cooperating Necula-style per-block symbolic lift-back validator** verifying `TypedIR ≡ Core-C` + sound `restrict` + `cage_store_barrier` emission.
   - Run **CBMC** zero-UB proof over `laser_rt.h` (pinned by SHA-256).
3. **Edge 4 (Core-C → Machine Code):**
   - Run **Alive2** asynchronously in CI over `-fno-strict-aliasing` Tier-1 kernels (honestly labeled *bounded middle-end bug-finding*), plus optional **CompCert** scalar Core-C oracle differential testing.
4. **Go/No-Go Gate on Self-Hosting & Extra Targets (Wasm/MSL):**
   - Only consider self-hosting `laserc` in Beam or adding Wasm/Metal GPU targets *after* Targets A & B hit every bar and blind agent trials confirm Beam beats Rust on end-to-end development velocity.

---

## 5. Explicit Architectural Forks for Panel Review

We specifically ask the panel to pressure-test **five directional questions** before we commit to Phase 2–4 implementation:

1. **Fork 1 — Target A3 Dispatch Integration on Clang 18 (`dispatch.c` computed-goto vs. Clang 19 `musttail`/`preserve_none`):**
   Is supporting *both* single-TU computed-goto (matching `ibex3` `9fa85c9`'s actual `dispatch.c` today on Clang 18!) AND Clang 19+ `musttail`/`preserve_none` the right pragmatic path, or should we either (a) standardize strictly on computed-goto and drop `musttail`/`preserve_none` complexity, or (b) require installing Clang 19+ and commit solely to `musttail`/`preserve_none`?
2. **Fork 2 — Live Linking Boundary with `ibex3` (Target A1–A3):**
   Should Target A link Laser `.a` libraries **into `ibex3` via Cargo `build.rs` + generated `.rs` bindings** (proving drop-in Rust replacement inside an existing Rust workspace), or build **standalone Laser benchmark harnesses that link `libibex3.a`** (avoiding Cargo during Target A iteration)? Or both (standalone harness for `< 200 ms` inner loop + one `ibex3` integration test linking the `.a`)?
3. **Fork 3 — Linear Protocol Tokens vs. Affine RAII Split (landed in Phase 2.0 `3b699518`):**
   Splitting `FrameBuffer`/`HostArenaLease` (`LinearProtocol`: must-consume on every exit) from `Arena`/`Pool`/`Own` (`AffineRaii`: single-owner move with automatic deterministic drop on scope exit/`fail`) eliminates 15× manual cleanup boilerplate in Target A2 (`.ibc` verifier). Does this split introduce any soundness, verification, or C11 codegen hazard (e.g., interaction with `tailcall`, `with` locks, or Phase-4 Lean witness checking)?
4. **Fork 4 — Order of Phase 2 Slices (A1 → A2 → A3 vs. A2 First!):**
   Since A1 (`IBSL v1` + SIMD) is mostly Tier 1 (already well-proven in Phase 1 & `.ibx.ts`), whereas **A2 (`.ibc` verifier)** is our first real Tier-2 systems program (`Arena`/`Pool`/`Handle`/multi-module/RAII), should we invert Phase 2 to **A2 first → A1 → A3** so we hit the highest-risk Tier-2 bet earliest?
5. **Fork 5 — Scope & Sequencing of Phase 3 (`a2-edge-router` + DST) vs. Phase 4 (Lean/Lift-Back):**
   Is there any load-bearing missing piece in Phase 3's unified `machine`/`yield` + `std::platform::{os,sim}` lowering (e.g., how `ibex3` turns interact with Laser's event loop, async `HostPromise`s, or TLS/crypto libraries) or in Phase 4's TCB plan that could break Target B or waste months?

---

For reference, the settled Phase 0 Core Spec (LLP 0011.000) summary & key contracts:
- Canonical Beam syntax: braces, no semicolons, `Type[T]` + `.at`/`.set`, value-returning `with ... give`, explicit `try`, explicit `move` on consuming calls, punned named args (`>=4` or adjacent same-type params), brace-free `when ... is ... => ...` contracts.
- Ownership: 3-level privilege lattice + Laws 1–6 + Phase 2.0 split between `LinearProtocol` (`FrameBuffer`, `HostArenaLease`) and `AffineRaii` (`Arena`, `Pool`, `Own`).
- Verification: Tier-0 Laws 1–6 + BMS linter, Tier-1 type-safe `Unclosed`/`Closed` integer-tight Octagons + Farkas, Pilot checked oracle, Alive2-safe C11 (`-fno-strict-aliasing`, zero-init padding), Sunfish BLAKE3 CAS.

Report only fundamental issues: wrong problem, wrong approach, a load-bearing assumption
that does not hold, a materially simpler design, or a constraint that breaks it. At most
five, most serious first. For each: the issue, why it is fundamental, and what you would
do instead.

Also give an explicit directional call (with confidence 0–100) on EACH of the 5 Forks in §5
(Fork 1: A3 dispatch on Clang 18; Fork 2: live linking boundary; Fork 3: Linear vs Affine RAII;
Fork 4: A2-first vs A1-first ordering; Fork 5: Phase 3/4 missing pieces or traps), plus an
overall verdict ("ready" / "ready with minor fixes" / "not ready").

Do not report nitpicks, naming, edge cases, or details that implementation will surface.

