<a id="llp-0014-laser-v2-phase-2-and-beyond"></a>

# LLP 0014: Laser v2 Phase 2 Implementation Plan (Live `ibex3` Target A: A0 → A2 → A1 → A3) & Post-A2 Roadmap Sketches

**Type:** RFC
**Status:** Active
**Systems:** Language, Compiler, Sunfish, Pilot, Interop, Verification, Runtime
**Author:** Antigravity, requested by ccheever
**Date:** 2026-12-11
**Revision:** 2026-12-11, ratified into `llp/foundation/` at ccheever's request after completing all four Phase 2 milestones (A0–A3 green + opt-in `ibex3` branch `feat/laser-phase2-optin`; Phase 3 promoted to [LLP 0016](0016-phase-3-target-b-edge-router-and-dst.rfc.md)); previously finalized after Pass 2 blind 3-family panel review (`Astra: Ready (85)`, `Fable: Ready with minor fixes (78)`, `Grok: Ready with minor fixes (74)`; §4.2): fixed compositional linearity (containers holding `LinearProtocol` elements are linear on normal paths; cancellation drops run only on abandonment), fixed cancellation-consumer arity (self-contained single-argument moved token `cancel(move tok)`), made Class 2 cross-FFI token ownership strictly single-owner move (zero double-cancel), tightened A2's zero-trap/residual gate + staged oracle + Tier-2 container exercise gate, split A1's deterministic corpus parity from `IBEX_GC_STRESS=1` survival testing, added an explicit Phase 2 `ibex3`-side change contract (portable generated `.c`/`.h` in A0, Rust-owned heap backing in A1, opt-in feature flag on a branch for A3), and fixed A3's stop rule to guard non-escaping `IbexDispatchCtx` scalar promotion on any `m-loop` regression.
**Related:** LLP 0011, LLP 0011.000, LLP 0012, LLP 0013, [NOT-DOING](../rules/NOT-DOING.md). Reviews: Pass 1 ([input](reviews/0014-laser-v2-phase-2-and-beyond.pass1.panel-input.md), [Astra](reviews/0014-laser-v2-phase-2-and-beyond.pass1.astra.md), [Fable](reviews/0014-laser-v2-phase-2-and-beyond.pass1.fable.md), [Grok](reviews/0014-laser-v2-phase-2-and-beyond.pass1.grok.md)); Pass 2 ([input](reviews/0014-laser-v2-phase-2-and-beyond.pass2.panel-input.md), [Astra](reviews/0014-laser-v2-phase-2-and-beyond.pass2.astra.md), [Fable](reviews/0014-laser-v2-phase-2-and-beyond.pass2.fable.md), [Grok](reviews/0014-laser-v2-phase-2-and-beyond.pass2.grok.md)).

## Summary

[observed] Phase 0 ([LLP 0011.000](0011.000-laser-v2-core-spec.spec.md)), Phase 1 (`727e5872`), and Phase 2.0 hardening (`3b699518`) delivered a working zero-external-crate `laserc` vertical slice (`1.3 MiB` release binary, `0.21–3.33 ms` check+verify deleting `3/3` checks on `slab_scan.lsr` and `8/8` on `http_head.lsr`, `32.5 ms` cold / `0.32 ms` warm Sunfish builds, **4,000-execution 3-arm differential fuzzer green**, multi-module `.lsri` early cutoff + shallow `lld` linking green, and single-compiled layout-descriptor `LaserArena`/`LaserPool` green under Clang ASan/UBSan).

[confirmed] ccheever, 2026-12-11: **Scope of this RFC:** This document specifies the **binding Phase 2 plan (Target A: live `ibex3` integration)** in exact technical detail with per-gate stop/pivot rules (§§1–2; implemented & verified across `targets/target_a0_link`, `target_a1_seam`, `target_a2_ibc`, and `target_a3_dispatch`), and records historical sketches for Phase 3 (now promoted to [LLP 0016](0016-phase-3-target-b-edge-router-and-dst.rfc.md)) and Phase 4 (§3).

---

## 1. Mandatory Pre-A2 Compiler & Ownership Contracts

Before writing Target A2, the ownership and FFI invariants below are locked in specification. **Pre-A2 implementation slice (Grok Pass 2):** only `IrStmt::DropLocal`, the uniform-move rule for `AffineRaii`, and Class-1 safe Rust FFI codegen sit on A0/A2's critical path; Class-2 typestate codegen lands in A1 and abandonment bulk-cancel lands in Phase 3 against these exact rules.

### 1.1 Explicit `TypedIR` `DropLocal`, Compositional Linearity & Self-Contained Cancellation Consumers
1. **Explicit `IrStmt::DropLocal(LocalId)` in `TypedIR`:** `laser-ir` elaboration — **never** `laser-emit-c` — inserts explicit `DropLocal` statements at lexical block exits and on every early `return`/`fail` path for every unmoved `OwnershipKind::AffineRaii` local (`Arena[T]`, `Pool[T]`, `Own[ByteBuf]` where `T` is `Copy` or `AffineRaii`), strictly **after** ending any enclosing `with` projection lock (`Law 1`). Thus Pilot, ASan/UBSan, Sunfish IR hashes, and any future lift-back/Lean checker observe the exact same cleanup operations.
2. **Uniform-move rule (zero hidden drop flags):** An `AffineRaii` local moved on one branch of an `if`/`match` must either be moved on all non-terminating branches or dropped explicitly at the end of the non-moving branch during elaboration — eliminating dynamic drop flags completely.
3. **Strict Compositional Linearity (Fable Pass 2 #1, Grok Pass 2 #2):**
   - `OwnershipKind` of a container `Arena[T]` / `Pool[T]` is **compositional**: if `T` is `Copy` or `AffineRaii`, the container is `AffineRaii` (implicit `DropLocal` on normal exits).
   - If `T` is `LinearProtocol` (or transitively contains one), **`Arena[T]` / `Pool[T]` is itself `LinearProtocol` on all normal paths!** Letting it fall out of scope or elaborating a normal-path `DropLocal` on it is a **Tier-0 compile error** (`LSR1006`). Normal code must explicitly drain or call a named consumer (`drain_all(move pool)`, `cancel_all(move pool)`).
   - The container's `LaserLayoutDesc.drop_fn` invoking element cancellation consumers is **reachable ONLY from abandonment bulk cancellation** (realm OOM/fuel kill or cancelled suspended `machine` frame in Phase 3) — never silently on ordinary `return`/`fail`!
4. **Self-Contained Cancellation Consumers (Fable Pass 2 #2):**
   - Every `LinearProtocol` type declares one total, non-allocating, non-failing **single-argument cancellation consumer** taking **only the moved token** (`cancel_frame(move f)`, `abort_lease(move lease)` — zero extra context parameters!).
   - Any handle/context needed to abort (e.g., an owned or outliving host slab/VM handle pointer) lives **inside the token struct itself**, matching `void (*drop_fn)(void *elem)` in `LaserLayoutDesc` without hidden context plumbing. (If a future type ever needs an external context pointer, `LaserLayoutDesc` must explicitly carry a typed context argument.)
5. **`tailcall` cleanup rule:** A `tailcall` is rejected at Tier 0 if any unconsumed `LinearProtocol` OR live `AffineRaii` local requiring a drop remains in the caller frame (`3b699518` already enforces this).

### 1.2 Explicit Cross-Language FFI Ownership, Single-Owner Moves & `mem::forget`-Safety Contract
Every `@export_abi` function generated by `laser build --emit-abi` declares one of **two explicit FFI ownership classes**:
1. **Class 1 — Synchronous Non-Retaining Exports (A0, A2, A1 pure kernels):** Borrowed slices (`&[u8]`, `&mut [T]`) live strictly for the duration of the synchronous C call; Laser stores zero pointers past return, performs zero callbacks into Rust, and carries `no_gc`. Safe Rust wrappers (`pub fn ...(&[u8]) -> Result<T, LaserErr>`) are sound unconditionally — even if the caller later calls `core::mem::forget`.
2. **Class 2 — Retained / Protocol-Token Exports (`FrameBuffer`, `HostArenaLease` in A1):**
   - **Single-Owner Move across FFI (Grok Pass 2 #3):** Returning or exporting a Class 2 token **moves ownership strictly across the boundary** (one side owns, one side frees — never both!). Once moved to Rust, Laser's frame no longer tracks it and Laser abandonment MUST NOT cancel it; once moved back into Laser (e.g., `reclaim`), Rust's wrapper is consumed without running `Drop`.
   - **`mem::forget` Safety (`leak, never UAF`):** Because safe Rust permits `core::mem::forget(handle)`, Phase 2 Class 2 tokens MUST be backed solely by **Rust-owned heap allocations** (`Box<[u8]>` / `Arc<[u8]>` / heap-allocated host context whose lifetime outlives every un-cancelled lease) — never borrowed stack memory and never an unverified `ibex-heap` pin ABI (pinned GC slots defer to Phase 3). If Rust `mem::forget`s the wrapper, the backing heap memory leaks cleanly and can **never UAF or double-free**.
   - Generated Rust wrappers expose explicit **typestate structs** (`WritableFrame` → `.publish()` → `PublishedFrame`, `ActiveLease` → `.reclaim()` → `OwnBuf`) with a `Drop` backstop invoking the token's single-argument cancellation consumer only while Rust owns the token.
   - Any `@export_abi` function that cannot be enforced soundly in safe Rust emits an explicit `unsafe fn` wrapper.

### 1.3 Phase 2 `ibex3`-Side Change Contract (Fable Pass 2 #4)
Phase 2 touches `ibex3` only under explicit, minimal, reversible boundaries (owned by this repo's developer, **zero default switches flipped on `ibex3` `main` at Phase 2 exit without a separate human decision**):
- **A0 & A2:** Additive integration test crate / `dev-dependency` only (`ibex3` production crates untouched). A0 commits **portable generated C11 + `.h` + `.rs`** compiled by Cargo's `cc` / `build.rs` (not a host-specific prebuilt `.a`), plus a CI freshness diff check when `laserc` is present.
- **A1:** Additive `ibex-seam` test/benchmark integration against Rust-owned heap backing (`Box<[u8]>`/`Arc<[u8]>`). No new `ibex-heap` pin/unpin ABI in Phase 2 (moved to Phase 3 prerequisites).
- **A3:** Gated strictly behind an **opt-in Cargo feature / C preprocessor flag (`IBEX_LASER_ARITH_DISPATCH=1`)** on a dedicated branch of `ibex3`; default `ibex3` builds continue compiling unmodified `dispatch_arith.inc.c`.

---

## 2. Phase 2 — Execution Order: A0 → A2 → A1 → A3

[confirmed] ccheever, 2026-12-11: Per unanimous 3/3 panel convergence across Pass 1 and Pass 2, Phase 2 executes in strict risk-first order:

### Milestone A0 — Thin First-Contact Live Link into `ibex3`
- **What:** Compile one existing Phase-1 Class-1 kernel (`examples/slab_scan.lsr` / minimal `IBSL v1` header check) via `laser build --emit-c --emit-abi` (and `--static-lib` for standalone linking), producing **portable C11 source + `.h` + safe Class-1 Rust wrapper `.rs`**. Wire a Cargo integration test crate alongside real `ibex3` that compiles the generated C via `build.rs` and tests the safe Rust wrapper end-to-end with zero handwritten `unsafe`.
- **Why first:** Proves the drop-in Rust-replacement ABI, error-code mapping, portable `build.rs` integration, and generated-artifact freshness check before writing A2.
- **Stop rule:** If Cargo `build.rs` + generated safe Rust bindings cannot compile and pass tests cleanly within 1 day, fix `laser-emit-c` FFI generation before starting A2.

---

### Milestone A2 (FIRST Real Target!) — `ibex-bc` `.ibc` Bytecode Verifier (Tier-2 Container & Arena/Pool Prove-It)

**Compiler extensions needed strictly for A2 (zero SIMD, zero Class 2 FFI on critical path):**
1. First-class `Arena[T]` & `Pool[T]` Beam syntax + explicit `TypedIR` `DropLocal` + uniform-move elaboration (§1.1) lowering onto `LASER_RT_H`'s already-tested `LaserArena` / `LaserPool`.
2. `SliceReadLe` (`read_u16_le`, `read_u32_le`, `read_u64_le`, `read_f64_le`) with Tier-1 Octagon/Farkas bounds deletion (`off + width <= slice.len`) and strict-aliasing-clean `memcpy` C11 lowering.
3. Static `comptime` / ROM lookup tables (`const OPCODE_LEN: FixedArray[u8, 256]`) for opcode widths and operand kinds.

**Exact Comparison Surface & Oracle Baseline (Closing Fable Pass 2 #3):**
- **Test-only staged oracle mode:** Build a small test-only harness calling `ibex-bc::verify` (returning `Ok | Err | UnsupportedOpcode` on the exact enumerated surface documented in `A2_SURFACE.md`).
- **Real compiled `.ibc` corpus:** Generate a real `.ibc` corpus using `ibex3`'s own compiler (`ibex-bc` / `ibex-compile` test fixtures + real JS snippets), and require Stage 2b's opcode set to cover **100% of opcodes emitted on that corpus** (or explicitly report the exclusion rate, keeping any unsupported opcode out of parity and runtime comparisons!).
- **Three modules:**
  - **Stage 1 (`ibc_header.lsr`):** Full `verify_module_header` (`IBC_MAGIC`, `IBC_VERSION`, header flags, all section table bounds, overflow-safe `count <= (len - pos) / elem_size`, exact consumption, trailing-byte rejection).
  - **Stage 2a (`ibc_decode.lsr`):** Variable-width instruction stream decoding into an **`Arena[InstrMeta]`**, valid opcode boundary table, jump-target alignment & bounds, register index bounds (`< num_regs`), constant/string/IC/function/shape table index bounds, call-window bounds, and exception-handler `(try_start, try_end, handler_pc)` valid-PC checks.
  - **Stage 2b (`ibc_cfg.lsr`):** Core CFG reachability & register-type lattice joins (`RegType`: `Unknown | Number | Bool | Cell | Any`) using **`Pool[BlockState]` + `Handle[BlockState]` + `Arena[u32]` worklist** over the enumerated opcode subset in `A2_SURFACE.md`.

**Dual Linking Harness:**
- **Inner loop (`< 200 ms`):** Standalone Laser/C harness reading `.ibc` fixtures directly + Sunfish multi-module early cutoff.
- **Acceptance gate:** Live Cargo integration test comparing Laser A2 (portable generated C/header/safe Rust wrapper) against the staged `ibex-bc::verify` oracle on `verify_tests.rs` + real compiled `.ibc` modules + **10,000 fuzzed/mutated `.ibc` modules**.

**Target A2 Exit Gates (Measurable & Non-Contradictory — Closing Fable #3 & Grok #1):**
1. **Oracle parity:** **0 accept/reject disagreements** against the staged `ibex-bc::verify` oracle across the real compiled corpus, `verify_tests.rs`, and 10,000 mutated `.ibc` inputs (`UnsupportedOpcode` tracked separately and excluded from parity) + 0 ASan/UBSan findings.
2. **Tier-2 container exercise gate (Fable Pass 2 #3):** Both `Arena[T]` (`ibc_decode.lsr` instruction table & `ibc_cfg.lsr` worklist) and `Pool[T]` + generational `Handle[T]` (`ibc_cfg.lsr` CFG block states, including live allocation, lookup, update, and `DropLocal` teardown on both `ok` and `fail` paths) MUST execute under ASan/UBSan, Pilot, and `-O3` with **0 leaks, 0 stale-handle panics, and 3-arm parity**.
3. **Zero-trap & residual-check ledger gate (Fable Pass 2 #3 & Grok Pass 2 #1):**
   - **Zero trap exits observed** across the entire real + 10,000-case malformed `.ibc` fuzz corpus (all malformed/truncated/overflowing inputs return `fail VerifyErr.*`, never `LASER_TRAP_*`), AND **zero `LASER_TRAP_*` call sites** in Stage 1 (`ibc_header.o`) + every user-validated slice read in Stage 2 (checked by symbol/object inspection of emitted C/binary, NOT overclaimed as a Tier-1 proof!).
   - **Classified residual ledger:** `laser audit` emits every remaining dynamic check in Stage 2a/2b classified as either (a) an explicit user `fail VerifyErr.*` guard, (b) an input-independent `Pool` generation check, or (c) a residual trap site with the exact prior guard Tier-1 failed to propagate.
4. **Runtime:** `≤ 1.0×` Rust staged `ibex-bc::verify` latency on the real compiled `.ibc` corpus (identical host CPU, same opcode surface).
5. **Build & disk:** `< 300 ms` Laser-clean `-O3` build across all 3 modules, `< 100 ms` incremental edit to `ibc_cfg.lsr` with **100% Sunfish early cutoff** on `ibc_header.o` / `ibc_decode.o`, `< 10 MiB` Sunfish cache, `0` lines of `raw` in Beam and `0` handwritten Rust `unsafe`.
6. **Explicit Stop/Pivot Rule:** If A2 runtime remains **`> 1.3×` Rust** after 2 profiling passes OR if Tier-2 `Arena`/`Pool` ergonomics require `> 1.5×` the LOC of the replaced Rust slice, **pause Phase 2 and trigger a panel pivot review** on Tier-2 container lowering and RAII ergonomics before starting A1.

---

### Milestone A1 (SECOND) — Live `ibex-seam` Core (Trimmed to Real Seam Needs)

[confirmed] ccheever, 2026-12-11: Cut full 3-table `validate_utf8_simd` (`simdutf`) off A1's critical path (deferring the full 12+4 `v128` surface until a real UTF-8/JSON leaf demands it). Focus A1 strictly on live `ibex-seam` hot paths:
1. `ibsl_v1.lsr`: Complete `IBSL v1` 64-byte header + 24-byte row directory validator (`SLAB_MAGIC`, `SLAB_VERSION == 1`, `DEFAULT_DECODE_BUDGET_BYTES <= 16 MiB`, 8B alignment, overflow-safe strides) + `row_rev` identity-skip batch scanner.
2. `ascii_simd.lsr`: Minimal portable `v128` subset (`v128_load_u`, `or`, `all_ascii` via `pmovmskb`/`umaxv` + scalar fallback) implementing **`is_ascii_simd`** (64-byte unrolled loop) — 3-arm Pilot-tested.
3. `seam_tokens.lsr`: `LinearProtocol` `FrameBuffer` (with single-arg `cancel_frame(move f)`) and `HostArenaLease` (with single-arg `abort_lease(move lease)`), backed strictly by **Rust-owned heap storage** (`Class 2` single-owner FFI typestate wrappers safe under `mem::forget`, §1.2) + executable lockstep state machine.

**Target A1 Exit Gates & Stop Rule (Split Determinism vs. GC Survival — Grok Pass 2 #4):**
- **Deterministic corpus parity (no GC stress):** 100% bit-exact parity against `crates/ibex-seam` on real `IBSL v1` slabs + 10,000 fuzzed slabs + 3-arm Pilot/O0/O3 parity.
- **GC stress & memory-safety survival (separate gate):** Under `IBEX_GC_STRESS=1` + ASan/UBSan (including explicit `core::mem::forget` negative tests): **0 UAF, 0 double-free, 0 double-cancel, 0 leaked leases on all paths where `Drop` runs** (exact GC interleaving determinism waits for Phase 3's seeded collector).
- **Runtime:** `is_ascii_simd` and `IBSL v1` + `row_rev` skip at **`≤ 1.0×` Rust `ibex-seam`** on identical pinned hardware.
- **Verification & Build:** `100%` of hot affine loop checks deleted at Tier 1 (`0` interior checks), `0` `raw` lines, `< 200 ms` Laser-clean `-O3` build, `< 5 MiB` cache.
- **Stop rule:** If `is_ascii_simd` or `IBSL v1` scan lags Rust `ibex-seam` by `> 1.15×` after inspecting emitted `-O3` assembly, audit `laser-emit-c`'s `restrict`/vectorization hints before moving to A3.

---

### Milestone A3 (LAST & Scoped Cleanly) — Header-Inlined `no_gc` Arithmetic Dispatch Slice for `ibex-vm`

- **One clean linking mechanism for live `ibex-vm` (`dispatch.c` computed-goto TU, gated behind `IBEX_LASER_ARITH_DISPATCH=1` on a branch, §1.3):**
  - Emit A3's `no_gc` arithmetic fast-path handlers (`OP_ADD`, `OP_SUB`, `OP_MUL`, `OP_DIV`, `OP_MOD`, bitwise, comparisons, `OP_INC_AND_JLESS_N`) as **`static inline` functions in one generated C11 header (`dispatch_arith_laser.h`)** taking a **strictly non-escaping local context struct** (`IbexDispatchCtx *ctx`, holding `regs`, `ip`, `cage_base`, `cage_limit`, `fuel_left`) and returning a compact status enum (`DISPATCH_NEXT(next_ip)` | `DISPATCH_SLOW_OP` | `DISPATCH_OUT_OF_FUEL`).
  - **Non-escaping slow-path discipline (Fable Pass 2 #5):** `dispatch.c` MUST NEVER pass `&ctx` to any non-inlined slow-path helper; slow-path calls receive explicit scalar arguments or a value copy so Clang SROA keeps `ip`, `regs`, and `fuel_left` in hardware registers across the computed-goto loop!
  - `dispatch.c`'s `OP_LABEL(...)` macros call the `static inline` Laser handler and execute `NEXT_AT(...)`, keeping 100% of handler logic in standard, verifiable C11 visible to Pilot, Tier-1 Octagons, ASan/UBSan, and future Alive2 / Core-C lift-back.
- **Drop `musttail`/`preserve_none` from Phase 2 exit gates:** Keep `@must_tail @cc(preserve_none)` emission as an opportunistic non-blocking CI check (`skipped` on Clang 18; active on Clang ≥ 19 / Apple Clang 16+).
- **Target A3 Exit Gates & Stop Rule (Fable Pass 2 #5):**
  - **Codegen & runtime parity:** `≤ 1.0×` wall time vs. hand-written `dispatch_arith.inc.c` on `ibex3`'s `m-loop` / `j1` arithmetic benchmarks, plus **0 residual interior bounds/overflow checks** and **0 stale `Ptr32` across `may_gc`** (static Tier-0 Law 3 guarantee) + `IBEX_GC_STRESS=1` survival test green.
  - **Both-side shim accounting:** Combined Laser `raw` + `dispatch.c` glue LOC strictly lower than the replaced `dispatch_arith.inc.c` lines.
  - **Stop rule (symptom-agnostic):** Trigger a signature pivot (passing explicit scalars or returning an updated `(next_ip, fuel_left, status)` value struct instead of `IbexDispatchCtx *`) on **any `> 1.10×` `m-loop` regression regardless of whether Clang inlined the handlers** (catching SROA/register-spilling regressions as well as inlining failures).

---

## 3. Non-Binding Sketches for Post-A2 Phases (Re-Reviewed by Panel After A2 Passes)

[observed] Phases 3 and 4 below are historical non-binding roadmap sketches; Phase 3 has since spun out into [LLP 0016](0016-phase-3-target-b-edge-router-and-dst.rfc.md).

### 3.1 Phase 3 Sketch — Target B (`a2-edge-router` + Unified DST)
**Explicit prerequisites that MUST land before Phase 3 begins:**
1. **`ibex3`-side C Embedding, Heap Pinning & Determinism Contract:**
   - `ibex3` must expose a narrow C ABI for: realm creation from `RealmTemplate`, **scheduled turn atoms** (`enter_turn`, `fuel_pause`, `park_on_host_io`, `resume_with_bytes`, `abandon_realm`), host promise settlement, and `ibex-heap` pinned slots / handle rooting across GC.
   - `ibex3` must expose a **deterministic build/runtime mode** (seeded hashers replacing random Rust `HashMap` seeds, injected clock/RNG, deterministic GC trigger points driven from `SimRng` rather than uncontrolled `IBEX_GC_STRESS=1`, and unified memory accounting charging VM allocations to the same tenant budget).
   - *Honest fallback:* allow a thin Rust `main` driving Laser Target B and re-label the gate from *"zero Rust host code"* to *"zero handwritten `unsafe` and zero business/router logic in Rust."*
2. **Compiler-budgeted `machine`/`yield` stackless transform:** Budget `machine`/`yield` explicitly as a **compiler lowering pass** (cross-yield liveness, Law-3 zero-views check, flat `Pool[Conn]` frame layout, explicit `AffineRaii` drops + abandonment bulk cancellation over live `LinearProtocol` fields).
3. **Explicit Transport Scope & Phase-3.0 Architecture Gate:**
   - **Plaintext HTTP/1.1 + HMAC-SHA256 only** (TLS stays in `NOT-DOING`).
   - **Mandatory Phase-3.0 Gate:** Build ONE live request that enters `ibex3`, parks on a host I/O op, resumes with bytes, and survives cancellation + fuel exhaustion + OOM cleanly under *both* `std::platform::os` and `std::platform::sim` **before** building keep-alive, HMAC, or running the same-host Go/Rust-Ibex-Hybrid bakeoff (requiring the measured hot path to enter `ibex3` on every request).

### 3.2 Phase 4 Sketch — Honest TCB Reduction & Tier-2 SMT *(Updated per [LLP 0017.000](0017.000-phase-35-soundness-extern-std-and-bakeoff.rfc.md))*
- **Never overclaim "removing `laser-verify` and Z3 from the entire TCB":**
  1. **Tier-1 Witness Checker (Priority 1 — unblocked immediately after Phase 3.5 Step 0a splits):** Ship an independent, Lean-proved Farkas + Octagon witness checker bound to `TypedIR` + `--spec-lock` BLAKE3 hashes, checking artifact-bound witnesses against fresh VCs on **every** build (including warm Sunfish cache hits). Explicitly state the reduced TCB: **VC encoder + Lean-verified checker** (VCGen remains in the TCB until mechanized `TypedIR` semantics exist).
  2. **Edge 3 Lowering Matrix & Structured Generator (Phase 3.5 Gate 3.5c) + Deferred Formal Translation Validation:** Cover lowering-table rows (`op × width × ParamMode × type × single/multi-module × cold/warm Sunfish`) plus structured well-typed random differential generation (control flow, drops, trap unwinding, aliasing, deleted-check boundary inputs) and `.lsri`/header ABI consistency first; revisit formal Core-C / LLVM-IR+Alive2 validation only after that regime stops finding bugs.
  3. **Tier-2 `SAT_A`/`SAT_M` SMT (`forall` contracts) & Alive2:** Strictly opt-in / secondary, labeled honestly as **cached bug-finding / assurance checks**.

---

## 4. Panel Review History & Dispositions (2026-12-11)

### 4.1 Pass 1 Dispositions (3/3 unanimous convergence across Astra, Fable, Grok)

| # | Pass 1 Finding / Fork | Seats | Resolution Applied |
|---|---|---|---|
| **1** | **Ordering (Fork 4):** Invert to **A0 → A2 → A1 (no `simdutf`) → A3**. | 3/3 | Adopted (§2). |
| **2** | **A3 ABI (Fork 1):** Single TU `dispatch.c` has no `.a` boundary; no `preserve_none` on Clang 18. | 3/3 | Adopted `static inline` `dispatch_arith_laser.h`; dropped `musttail`/`preserve_none` from Phase 2 gates (§2). |
| **3** | **Cross-Language FFI Safety & Dual Harness (Fork 2):** Specify retention & `mem::forget`-safety; pair standalone harness with live Cargo gate. | 3/3 | Adopted Class 1 / Class 2 FFI contract (§1.2) + dual harness (§2). |
| **4** | **Abandonment vs. Linearity (Fork 3):** Explicit `TypedIR` `DropLocal`, zero drop flags, cancellation consumers. | 3/3 | Adopted (§1.1). |
| **5** | **A2 Oracle Scope & Value Gates:** Enumerate surface, add zero-trap + residual ledger + stop rules. | Fable, Astra | Adopted (§2). |
| **6** | **Phase 3 `ibex3` Embedding/Determinism & Phase 4 Honest TCB:** Narrow binding plan to Phase 2; spell out Phase 3/4 prerequisites honestly. | 3/3 | Adopted (§3). |

### 4.2 Pass 2 Dispositions (`Astra: Ready 85`, `Fable: Ready w/ minor fixes 78`, `Grok: Ready w/ minor fixes 74`)

| # | Pass 2 Finding | Seats | Resolution Applied (Finalized Draft) |
|---|---|---|---|
| **1** | **Compositional linearity hole:** An `AffineRaii` container holding `LinearProtocol` elements must NOT silently cancel them on normal-path `DropLocal`. | **Fable #1, Grok #2** | **Fixed (§1.1 #3):** Containers holding `LinearProtocol` are themselves `LinearProtocol` on normal paths (`LSR1006` on implicit drop); `drop_fn` cancellation is reachable only from abandonment bulk cancel. |
| **2** | **Cancellation consumer arity:** `LaserLayoutDesc.drop_fn` takes only `(void *elem)` and cannot conjure `inout vm`. | **Fable #2** | **Fixed (§1.1 #4):** Cancellation consumers take strictly one moved token (`cancel_frame(move f)`, `abort_lease(move lease)`); needed handle/context lives inside the token. |
| **3** | **Class 2 single-owner FFI move:** Prevent double-cancel between Rust `Drop` and Laser abandonment. | **Grok #3** | **Fixed (§1.2 #2):** Exporting a Class 2 token moves ownership out of Laser; only the current owning side can cancel/free. |
| **4** | **A2 zero-trap gate vs. residual ledger, staged oracle, & Tier-2 exercise gate:** Don't claim Tier-1 proves zero traps on unproved residuals; align Stage 2b opcode coverage with compiled corpus; explicitly gate Tier-2 `Arena`/`Pool`. | **Fable #3, Grok #1** | **Fixed (§2 A2):** Added test-only staged oracle + corpus coverage rule, explicit Tier-2 `Arena`/`Pool` execution gate, binary zero-`LASER_TRAP_*` gate on Stage 1 + observed zero-trap fuzz gate + honest 3-way residual ledger. |
| **5** | **Phase 2 `ibex3` change surface & portable A0 artifact:** State Phase 2 `ibex3` bounds explicitly; commit portable C/header for A0; move `ibex-heap` pins to Phase 3. | **Fable #4** | **Fixed (§1.3, §1.2, §2 A0):** Added explicit §1.3 `ibex3` change contract; A0 emits portable C/header/`.rs`; A1 restricts Class 2 to Rust-owned heap; A3 behind opt-in flag on branch. |
| **6** | **A1 bit-exact parity vs. non-deterministic `IBEX_GC_STRESS=1`:** Separate deterministic parity from uncontrolled GC stress survival. | **Grok #4** | **Fixed (§2 A1):** Split deterministic corpus parity from `IBEX_GC_STRESS=1` + ASan/UBSan survival gate. |
| **7** | **A3 stop rule symptom:** Catch non-escaping `IbexDispatchCtx` SROA/spilling regressions even when Clang inlines. | **Fable #5** | **Fixed (§2 A3):** Required non-escaping `ctx` (scalars/value copy to slow paths) and triggered pivot on any `> 1.10×` `m-loop` regression regardless of inlining. |
| **8** | **Minimal pre-A2 implementation slice:** Keep Class 2 codegen in A1 and abandonment bulk-cancel in Phase 3. | **Grok closing** | **Fixed (§1 intro):** Scoped pre-A2 compiler slice strictly to `DropLocal`, uniform-move `AffineRaii`, and Class 1 Rust FFI wrappers. |
