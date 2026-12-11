# LLP 0014 — panel input (Pass 2 frozen packet)

**Document:** [LLP 0014](../0014-laser-v2-phase-2-and-beyond.rfc.md), Pass 2 draft (2026-12-11, SHA-256 `3ec0643840b8fb158572b661a72c36dbab5e89c5661a4ec924a430a9cbc09f49`)
**Date:** 2026-12-11
**Seats asked:** GPT (`codex exec -m gpt-6-astra -c model_reasoning_effort="max" -s read-only`), Claude (`claude -p --model claude-fable-5-1 --effort xhigh --tools ""`), xAI (`grok -p -m grok-4.7 --reasoning-effort xhigh --deny "*"`). `muse` binary is not installed on this host, so the panel sat three per the `panel` skill.
**Method:** `panel` skill; all seats mutually blind; Pass 2 on this exact revised text.
**Packet SHA-256:** `d4f8293be8979ddc531998fd323cc833d63a8bd2d086dd0ad43a6d2681361738`

[observed] The text every seat received, unabridged:

---

IMPORTANT: you have no tools in this session; every tool call will be denied. Review from the text below only.

You are one reviewer on a panel (Pass 2). Do not spawn agents, clone anything, run remote
commands, or edit files. Read only.

Context. This is Pass 2 of the panel review for LLP 0014 (Laser v2 Phase 2 Implementation Plan
and Post-A2 Roadmap Sketches). Pass 1 made six unanimous directional revisions: narrowing the
binding plan strictly to Phase 2 with per-gate stop rules (demoting Phases 3 and 4 to sketches);
reordering to A0 (thin first-contact Cargo link) -> A2 (.ibc verifier) -> A1 (ibex-seam without
simdutf on the critical path) -> A3 (static inline context-struct handlers in generated header
for dispatch.c, dropping musttail/preserve_none from Phase 2 gates); adding explicit Class 1 /
Class 2 cross-language FFI ownership & mem::forget-safe typestate contracts; locking explicit
TypedIR DropLocal, zero drop flags, compositional ownership, and LinearProtocol cancellation
consumers; scoping A2's oracle surface + zero-trap gate; and making Phase 3's ibex3 embedding/
determinism prerequisites and Phase 4's honest TCB boundary explicit.

The revised document under review (LLP 0014, Pass 2 draft) follows verbatim:

---

<a id="llp-0014-laser-v2-phase-2-and-beyond"></a>

# LLP 0014: Laser v2 Phase 2 Implementation Plan (Live `ibex3` Target A: A0 → A2 → A1 → A3) & Post-A2 Roadmap Sketches

**Type:** RFC
**Status:** Draft
**Systems:** Language, Compiler, Sunfish, Pilot, Interop, Verification, Runtime
**Author:** Antigravity, requested by ccheever
**Date:** 2026-12-11
**Revision:** 2026-12-11, revised after Pass 1 blind 3-family panel review (Astra `gpt-6-astra max`, Fable `claude-fable-5-1 xhigh`, Grok `grok-4.7 xhigh`; §6): narrowed the binding plan strictly to **Phase 2 (Target A)** with explicit per-gate stop/pivot rules and downgraded Phases 3 & 4 to non-binding post-A2 sketches; reordered Phase 2 to **A0 (thin Cargo first-contact wire) → A2 (`.ibc` verifier, Tier-2 prove-it!) → A1 (`ibex-seam` IBSL v1 + `is_ascii_simd` + seam tokens, cutting `simdutf` off the A1 critical path) → A3 (header-inlined `static inline` context-struct handlers inside `dispatch.c`, dropping `musttail`/`preserve_none` from Phase 2 gates)**; defined explicit cross-language FFI ownership & `mem::forget`-safe lease contracts; mandated explicit `TypedIR` `DropLocal` insertion, zero drop flags, compositional ownership, and declared **cancellation consumers** on `LinearProtocol` types reconciling abandonment with linearity; scoped A2's oracle surface + zero-trap value gate; and made Phase 3's `ibex3` C embedding/determinism prerequisites and Phase 4's honest TCB boundary explicit.
**Related:** LLP 0011, LLP 0011.000, LLP 0012, LLP 0013, [NOT-DOING](../rules/NOT-DOING.md). Reviews: Pass 1 [input](reviews/0014-laser-v2-phase-2-and-beyond.pass1.panel-input.md), [Astra](reviews/0014-laser-v2-phase-2-and-beyond.pass1.astra.md), [Fable](reviews/0014-laser-v2-phase-2-and-beyond.pass1.fable.md), [Grok](reviews/0014-laser-v2-phase-2-and-beyond.pass1.grok.md).

## Summary

[observed] Phase 0 ([LLP 0011.000](0011.000-laser-v2-core-spec.spec.md)), Phase 1 (`727e5872`), and Phase 2.0 hardening (`3b699518`) delivered a working zero-external-crate `laserc` vertical slice (`1.3 MiB` release binary, `0.21–3.33 ms` check+verify deleting `3/3` checks on `slab_scan.lsr` and `8/8` on `http_head.lsr`, `32.5 ms` cold / `0.32 ms` warm Sunfish builds, **4,000-execution 3-arm differential fuzzer green**, multi-module `.lsri` early cutoff + shallow `lld` linking green, and single-compiled layout-descriptor `LaserArena`/`LaserPool` green under Clang ASan/UBSan).

[inferred] **Scope of this RFC:** This document specifies the **binding Phase 2 plan (Target A: live `ibex3` integration)** in exact technical detail with per-gate stop/pivot rules (§§1–4), and records **non-binding sketches for Phase 3 (Target B) and Phase 4 (TCB closure)** (§5) to be promoted into their own RFCs and re-reviewed by the panel *after* Target A2 passes!

---

## 1. Mandatory Pre-A2 Compiler & Ownership Contracts (Closing Pass 1 Findings)

Before writing Target A2, four load-bearing invariants are locked into `laser-ir` and `laser-emit-c`:

### 1.1 Explicit `TypedIR` `DropLocal` + Zero Drop Flags + Linear Cancellation Consumers
1. **Explicit `IrStmt::DropLocal(LocalId)` in `TypedIR` (Fable Fork 3, Astra Fork 3, Grok Fork 3):** `laser-ir` elaboration — **never** `laser-emit-c` — inserts explicit `DropLocal` statements at lexical block exits and on every early `return`/`fail` path for every unmoved `OwnershipKind::AffineRaii` local (`Arena[T]`, `Pool[T]`, `Own[ByteBuf]`), strictly **after** ending any enclosing `with` projection lock (`Law 1`). Thus Pilot, ASan/UBSan, Sunfish IR hashes, and any future lift-back/Lean checker all observe the exact same cleanup operations!
2. **Uniform-move rule (zero hidden drop flags):** An `AffineRaii` local moved on one branch of an `if`/`match` must either be moved on all non-terminating branches or dropped explicitly at the end of the non-moving branch during elaboration — eliminating dynamic drop flags completely.
3. **Compositional ownership (Astra Fork 3):** An `AffineRaii` container (`Arena[T]`/`Pool[T]`) may store a `LinearProtocol` element (`FrameBuffer`, `HostArenaLease`) **only if** its `LaserLayoutDesc.drop_fn` invokes that type's declared **cancellation consumer** (see #4).
4. **Declared Cancellation Consumers Reconcile Abandonment with Linearity (Fable #3):**
   - Every `LinearProtocol` type declares one total, non-allocating, non-failing **cancellation consumer** (`cancel_frame(move f)`, `abort_lease(inout vm, move lease)`).
   - Normal execution still enforces **strict linear must-consume** at Tier 0 on every `return` and `fail` path (preventing accidental protocol omission).
   - **Abandonment** (realm OOM/fuel kill or cancelled suspended `machine` frame in Phase 3) invokes a compiler-generated **type-directed bulk cancellation** over the suspended frame's live `LinearProtocol` fields + `AffineRaii` drops — guaranteeing **zero leaked leases and zero C++/Rust stack unwinding**!
5. **`tailcall` cleanup rule:** A `tailcall` is rejected at Tier 0 if any unconsumed `LinearProtocol` OR live `AffineRaii` local requiring a drop remains in the caller frame (`3b699518` already enforces this).

### 1.2 Explicit Cross-Language FFI Ownership & `mem::forget`-Safety Contract (Astra #1, Grok Fork 3)
Every `@export_abi` function generated by `laser build --emit-abi` declares one of **two explicit FFI ownership classes**:
1. **Class 1 — Synchronous Non-Retaining Exports (A0, A2, A1 pure kernels):** Borrowed slices (`&[u8]`, `&mut [T]`) live strictly for the duration of the synchronous C call; Laser stores zero pointers past return, performs zero callbacks into Rust, and carries `no_gc`. Safe Rust wrappers (`pub fn ...(&[u8]) -> Result<T, LaserErr>`) are sound unconditionally — even if the caller later calls `core::mem::forget`.
2. **Class 2 — Retained / Protocol-Token Exports (`FrameBuffer`, `HostArenaLease` in A1/A3):** Because safe Rust permits `core::mem::forget(handle)` (bypassing `Drop`!), **memory safety MUST NEVER depend solely on a Rust destructor running on borrowed stack memory**:
   - Buffers crossing into `ibex3` via `FrameBuffer` or `HostArenaLease` MUST be **heap/owned allocations (`Arc<[u8]>` / `Box<[u8]>` / `ibex-heap` pinned slot)** whose memory remains valid (at worst leaked, **never UAF!**) if Rust `mem::forget`s the wrapper.
   - Generated Rust wrappers expose explicit **typestate structs** (`WritableFrame` → `.publish()` → `PublishedFrame`, `ActiveLease` → `.reclaim()` → `OwnBuf`) with a conservative `Drop` invoking the cancellation consumer as leak backstop only.
   - Any `@export_abi` function that cannot be enforced soundly in safe Rust emits an explicit `unsafe fn` wrapper (never a dishonest safe wrapper!).

---

## 2. Phase 2 — Execution Order: A0 → A2 → A1 → A3

[inferred] Per unanimous 3/3 panel recommendation (Astra Fork 4, Fable Fork 4, Grok Fork 4), Phase 2 executes in strict risk-first order:

### Milestone A0 — Thin First-Contact Live Link into `ibex3` (~1 day)
- **What:** Take one existing Phase-1 Class-1 kernel (`examples/slab_scan.lsr` or a minimal `IBSL v1` header check), build a static archive `liblaser_a0.a` + generated safe Rust wrapper via `laser build --static-lib --emit-abi`, and link it **live into `ibex3`** via a Cargo `build.rs` test crate (committed `.h`/`.rs` + prebuilt/rebuilt `.a` so `ibex3` checks ABI drift in CI without requiring `laserc` on ordinary paths).
- **Why first:** Proves the drop-in Rust-replacement ABI, status-code mapping, `ar rcsD` linking, and binding-freshness CI check at near-zero cost before building new language features.
- **Stop rule:** If Cargo `build.rs` + generated safe Rust bindings cannot compile and pass `ibex3` tests cleanly within 1 day, fix the FFI emitter before writing A2.

---

### Milestone A2 (FIRST Real Target!) — `ibex-bc` `.ibc` Bytecode Verifier (Tier-2 Prove-It)

**Compiler extensions needed strictly for A2 (zero SIMD on critical path!):**
1. First-class `Arena[T]` & `Pool[T]` Beam syntax + explicit `TypedIR` `DropLocal` insertion (§1.1) lowering onto `LASER_RT_H`'s already-tested `LaserArena` / `LaserPool`.
2. `SliceReadLe` (`read_u16_le`, `read_u32_le`, `read_u64_le`, `read_f64_le`) with Tier-1 Octagon/Farkas bounds deletion (`off + width <= slice.len`) and strict-aliasing-clean `memcpy` C11 lowering.
3. Static `comptime` / ROM lookup tables (`const OPCODE_LEN: FixedArray[u8, 256]`) for opcode widths and operand kinds.

**Exact Comparison Surface (Closing Fable #4 — Bounded & Auditable!):**
Instead of an unbounded comparison against all 10k LOC of `ibex-bc`, A2 implements and differential-tests an **explicitly enumerated surface** against `ibex-bc::verify` (filtered/flagged to the exact same surface):
- **Stage 1 (`ibc_header.lsr`):** Full `verify_module_header` (`IBC_MAGIC`, `IBC_VERSION`, header flags, all section table bounds, overflow-safe `count <= (len - pos) / elem_size`, exact consumption, trailing-byte rejection).
- **Stage 2a (`ibc_decode.lsr`):** Complete variable-width instruction stream decoding into an `Arena[InstrMeta]`, valid opcode boundary table, jump-target alignment & bounds (`check_jump_target_in_bounds`), register index bounds (`< num_regs`), constant/string/IC/function/shape table index bounds, call-window bounds (`check_call_window`), and exception-handler `(try_start, try_end, handler_pc)` valid-PC checks.
- **Stage 2b (`ibc_cfg.lsr`):** Core CFG reachability & register-type lattice joins (`RegType`: `Unknown | Number | Bool | Cell | Any`) using `Pool[BlockState]` + `Handle[BlockState]` + `Arena[u32]` worklist (explicitly enumerating the supported opcodes/join rules in `A2_SURFACE.md`).

**Dual Linking Harness (Fork 2 — 3/3 consensus):**
- **Inner loop (`< 200 ms`):** Standalone Laser/C harness reading `.ibc` fixtures directly + Sunfish multi-module early cutoff.
- **Acceptance gate:** Live Cargo integration test inside `ibex3` comparing Laser A2 (`liblaser_a2.a` + generated `.rs`) against `ibex-bc::verify` on `verify_tests.rs` + **10,000 fuzzed/mutated `.ibc` modules**.

**Target A2 Exit Gates (with Laser-unique value gates & stop rule!):**
1. **Oracle parity:** **0 accept/reject disagreements** against `ibex-bc::verify` over the enumerated surface (`verify_tests.rs` + 10,000 fuzzed `.ibc` inputs) + 0 ASan/UBSan findings.
2. **Laser-unique safety gates (Fable #4):**
   - **Zero reachable traps on ANY input:** every malformed, truncated, or integer-overflowing `.ibc` byte slice terminates cleanly in `fail VerifyErr.*` (never `LASER_TRAP_BOUNDS` / `LASER_TRAP_OVERFLOW`, proved by Tier-1 + fuzzed across 10,000 malformed inputs!).
   - **Published residual-check ledger:** `laser audit` reports exact Tier-1 deleted vs. residual dynamic bounds/handle checks per function, with every residual justified (e.g., data-dependent bytecode operands or `Pool` generation checks).
3. **Runtime:** `≤ 1.0×` Rust `ibex-bc::verify` latency on real compiled `.ibc` modules (measured on identical host CPU).
4. **Build & disk:** `< 300 ms` Laser-clean `-O3` build across all 3 modules, `< 100 ms` incremental edit to `ibc_cfg.lsr` with **100% Sunfish early cutoff** on `ibc_header.o` / `ibc_decode.o`, `< 10 MiB` Sunfish cache, `0` lines of `raw` in Beam and `0` handwritten Rust `unsafe`.
5. **Explicit Stop/Pivot Rule:** If A2 runtime remains **`> 1.3×` Rust** after 2 profiling passes OR if Tier-2 `Arena`/`Pool` ergonomics require `> 1.5×` the LOC of the replaced Rust slice, **pause Phase 2 and trigger a panel pivot review** on Tier-2 container lowering and RAII ergonomics before starting A1!

---

### Milestone A1 (SECOND) — Live `ibex-seam` Core (Trimmed to Real Seam Needs!)

[inferred] Per Grok #4 & Fable Fork 4, **cut full 3-table `validate_utf8_simd` (`simdutf`) off A1's critical path** (deferring the full 12+4 `v128` surface until a real `ibex3` UTF-8/JSON leaf demands it!). Focus A1 strictly on what `ibex-seam` actually executes on hot paths:
1. `ibsl_v1.lsr`: Complete `IBSL v1` 64-byte header + 24-byte row directory validator (`SLAB_MAGIC`, `SLAB_VERSION == 1`, `DEFAULT_DECODE_BUDGET_BYTES <= 16 MiB`, 8B alignment, overflow-safe strides) + `row_rev` identity-skip batch scanner.
2. `ascii_simd.lsr`: Minimal portable `v128` subset (`v128_load_u`, `or`, `all_ascii` via `pmovmskb`/`umaxv` + scalar fallback) implementing **`is_ascii_simd`** (64-byte unrolled loop) — small, crisp, 3-arm Pilot-tested!
3. `seam_tokens.lsr`: `LinearProtocol` `FrameBuffer` (with `cancel_frame`) and `HostArenaLease` (with `abort_lease`), backed by owned heap storage (`Class 2` FFI typestate wrappers safe under `mem::forget`, §1.2) + executable lockstep state machine tested against live `ibex-seam` under `IBEX_GC_STRESS=1`.

**Target A1 Exit Gates & Stop Rule:**
- **Parity:** 100% bit-exact parity against `crates/ibex-seam` on real `IBSL v1` slabs + 10,000 fuzzed slabs + `IBEX_GC_STRESS=1` + ASan/UBSan + 3-arm parity.
- **Runtime:** `is_ascii_simd` and `IBSL v1` + `row_rev` skip at **`≤ 1.0×` Rust `ibex-seam`** on identical pinned hardware.
- **Verification & Build:** `100%` of hot affine loop checks deleted at Tier 1 (`0` interior checks), `0` `raw` lines, `< 200 ms` Laser-clean `-O3` build, `< 5 MiB` cache.
- **Stop rule:** If `is_ascii_simd` or `IBSL v1` scan lags Rust `ibex-seam` by `> 1.15×` after inspecting emitted `-O3` assembly, audit `laser-emit-c`'s `restrict`/vectorization hints before moving to A3.

---

### Milestone A3 (LAST & Scoped Cleanly) — Header-Inlined `no_gc` Arithmetic Dispatch Slice for `ibex-vm`

[inferred] Per unanimous 3/3 panel resolution of Fork 1 & Issue 2 (Astra Fork 1/2, Fable #2/Fork 1, Grok #1/Fork 1):
- **One clean linking mechanism for live `ibex-vm` (`dispatch.c` computed-goto TU):**
  - Emit A3's `no_gc` arithmetic fast-path handlers (`OP_ADD`, `OP_SUB`, `OP_MUL`, `OP_DIV`, `OP_MOD`, bitwise, comparisons, `OP_INC_AND_JLESS_N`) as **`static inline` functions in one generated C11 header (`dispatch_arith_laser.h`)** taking an explicit context struct (`IbexDispatchCtx *ctx`, holding `regs`, `ip`, `cage_base`, `cage_limit`, `fuel_left`) and returning a compact status enum (`DISPATCH_NEXT(next_ip)` | `DISPATCH_SLOW_OP` | `DISPATCH_OUT_OF_FUEL`).
  - `dispatch.c`'s existing `OP_LABEL(...)` macros call the `static inline` Laser handler and execute `NEXT_AT(...)` — keeping zero function-call overhead inside the single computed-goto TU while keeping 100% of handler logic in standard, verifiable C11 (completely visible to Pilot, Tier-1 Octagons, ASan/UBSan, and future Alive2 / Core-C lift-back!).
- **Drop `musttail`/`preserve_none` from Phase 2 exit gates:** Keep `@must_tail @cc(preserve_none)` emission as an **opportunistic non-blocking CI check** (honestly reporting `skipped` on Clang 18; firing on Clang ≥ 19 / Apple Clang 16+), never blocking A3.
- **Target A3 Exit Gates & Stop Rule:**
  - **Codegen & runtime parity:** `≤ 1.0×` wall time vs. hand-written `dispatch_arith.inc.c` on `ibex3`'s `m-loop` / `j1` arithmetic benchmarks, plus **0 residual interior bounds/overflow checks** and **0 stale `Ptr32` across `may_gc`** (static Tier-0 Law 3 guarantee) + lockstep `IBEX_GC_STRESS=1` green.
  - **Both-side shim accounting:** Combined Laser `raw` + `dispatch.c` glue LOC strictly lower than the replaced `dispatch_arith.inc.c` lines.
  - **Stop rule:** If Clang fails to inline `static inline` `IbexDispatchCtx *` handlers cleanly (causing `> 1.10×` regression on `m-loop`), inspect register pressure on `IbexDispatchCtx` vs. explicit scalar params (`uint64_t *regs, uint8_t *cage_base, uint32_t cage_limit, ...`) and pivot the header signature immediately.

---

## 3. Non-Binding Sketches for Post-A2 Phases (Re-Reviewed by Panel After A2 Passes!)

[inferred] Per Fable #5 & Astra Fork 5, Phases 3 and 4 are **explicitly non-binding roadmap sketches** — each will spin out into its own focused RFC after A2 passes and after the prerequisites below are measured.

### 3.1 Phase 3 Sketch — Target B (`a2-edge-router` + Unified DST)
**Explicit prerequisites that MUST land before Phase 3 begins (all surfaced in Pass 1!):**
1. **`ibex3`-side C Embedding & Determinism Contract (Fable #1, Astra #2, Grok #2):**
   - `ibex3` must expose a narrow C ABI for: realm creation from `RealmTemplate`, **scheduled turn atoms** (`enter_turn`, `fuel_pause`, `park_on_host_io`, `resume_with_bytes`, `abandon_realm`), host promise settlement, and rooting Laser handles across GC.
   - `ibex3` must expose a **deterministic build/runtime mode** (seeded hashers replacing random Rust `HashMap` seeds, injected clock/RNG, deterministic GC trigger points driven from `SimRng` rather than uncontrolled `IBEX_GC_STRESS=1`, and unified memory accounting charging VM allocations to the same tenant budget!).
   - *Honest fallback if `ibex3`'s embedding ABI takes too long:* allow a thin Rust `main` driving Laser Target B and re-label the gate from *"zero Rust host code"* to *"zero handwritten `unsafe` and zero business/router logic in Rust."*
2. **Compiler-budgeted `machine`/`yield` stackless transform (Fable Fork 5):** Budget `machine`/`yield` explicitly as a **compiler lowering pass** (cross-yield liveness, Law-3 zero-views check, flat `Pool[Conn]` frame layout, explicit `AffineRaii` drops + `LinearProtocol` cancellation consumers on realm abandonment).
3. **Explicit Transport Scope & Architecture Gate (Astra #2, Fable Fork 5, Grok #2):**
   - **Plaintext HTTP/1.1 + HMAC-SHA256 only** (TLS stays explicitly in `NOT-DOING` for Target B so a Rust/C TLS stack never ambushes the pure-Laser claim).
   - **Mandatory Phase-3.0 Architecture Gate:** Build ONE live request that enters `ibex3`, parks on a simulated/real host I/O op, resumes with bytes, and survives cancellation + fuel exhaustion + OOM cleanly under *both* `std::platform::os` and `std::platform::sim` **before** building keep-alive, HMAC, or running the Go bakeoff (re-measuring Go & Rust-Ibex-Hybrid on the **same host** and requiring the measured hot path to enter `ibex3` on every request!).

### 3.2 Phase 4 Sketch — Honest TCB Reduction & Tier-2 SMT
**Corrected TCB Claims (Astra #3, Fable #5, Grok #3):**
- **Never overclaim "removing `laser-verify` and Z3 from the entire TCB":**
  1. **Tier-1 Witness Checker:** Ship a tiny, auditable C/Laser checker verifying **Farkas certificates + octagon edge preservation** over a frozen VC format bound to `TypedIR` + `--spec-lock` BLAKE3 hashes (with Lean 4 used *offline* to prove the tiny checker sound — avoiding shipping a huge Lean runtime in the release TCB!). Explicitly keep the **VC generator** in the TCB until a mechanized `TypedIR` semantics exists.
  2. **Tier-2 `SAT_A`/`SAT_M` SMT (`forall` contracts) & Alive2:** Label both honestly as **cached bug-finding / assurance checks** (Z3/Bitwuzla remain trusted for any `forall` contract they discharge; Alive2 remains bounded middle-end checking).
  3. **Edge 3 Lift-Back Pilot (bounded scope!):** Start with a **single real function pilot** alongside A2 (scalar Tier-1 kernel + one A3 context-struct handler) over an explicitly defined Core-C subset before committing to broad lift-back validation or LOC estimates.

---

## 4. Summary of Pass 1 Panel Review & Dispositions (2026-12-11)

[observed] Three blind seats (`Astra`, `Fable`, `Grok`; `muse` unavailable) reviewed Pass 1 and returned unanimous (`3/3`) convergence on every fork plus four critical architectural fixes, all applied above:

| # | Pass 1 Finding / Fork | Seats | Resolution Applied in Pass 2 Draft |
|---|---|---|---|
| **1** | **Fork 4 (Ordering):** Invert to **A0 (thin first-contact Cargo link) → A2 (`.ibc` verifier) → A1 (`ibex-seam`, dropping `simdutf` off critical path) → A3 (dispatch)**. | **3/3 unanimous** | **Adopted (§2):** Added Milestone A0, moved A2 first, cut `validate_utf8_simd` from A1, moved A3 last. |
| **2** | **Fork 1 & A3 ABI:** Computed-goto single TU (`dispatch.c`) has no `.a` linking boundary; `musttail`/`preserve_none` doesn't exist on Clang 18. | **3/3 unanimous** | **Adopted (§2.4):** Standardized A3 on **`static inline` context-struct handlers in generated `dispatch_arith_laser.h`** called by `dispatch.c`'s labels; dropped `musttail`/`preserve_none` from Phase 2 exit gates. |
| **3** | **Fork 2 & Cross-Language FFI Safety:** Use both standalone harness (fast loop) + Cargo `build.rs` integration gate; specify cross-language retention & `mem::forget`-safe ownership! | **3/3 unanimous** | **Adopted (§1.2, §2):** Split exports into Class 1 (sync non-retaining) vs. Class 2 (owned storage + Rust typestate, safe under `mem::forget`); paired standalone harness with live Cargo gate. |
| **4** | **Fork 3 & Abandonment vs. Linearity:** Explicit `TypedIR` `DropLocal`, zero drop flags, compositional ownership, and **cancellation consumers** reconciling abandonment with `LinearProtocol`. | **3/3 unanimous** | **Adopted (§1.1):** Locked explicit `IrStmt::DropLocal`, uniform-move rule, compositional drop, and declared `cancel_frame`/`abort_lease` cancellation consumers. |
| **5** | **A2 Oracle Scope & Value Gates:** Enumerate the exact A2 comparison surface and add Laser-unique zero-trap + residual-check gates + explicit stop/pivot rules. | **Fable #4/#5, Astra** | **Adopted (§2.3):** Enumerated Stage 1 + 2a + 2b surface, added zero-reachable-trap gate, residual-check ledger, and explicit `> 1.3×` / `> 1.5× LOC` stop rules. |
| **6** | **Phase 3 `ibex3` Embedding/Determinism Contract & Phase 4 Honest TCB:** Split Phase 2 binding plan from Phase 3–4 sketches; specify `ibex3` turn-atom C ABI + deterministic VM mode + TLS non-goal + honest VCGen/SMT TCB accounting. | **3/3 unanimous** | **Adopted (§3):** Narrowed binding plan strictly to Phase 2; documented exact `ibex3` embedding/determinism prerequisites + Phase 3.0 1-request gate + honest tiny Farkas checker + VCGen-in-TCB Phase 4 sketch. |

---

Report only remaining fundamental issues (a load-bearing assumption that still does not hold,
a new contradiction introduced by the Pass 1 revision, or a constraint that breaks Phase 2).
At most five, most serious first. For each: the issue, why it is fundamental, and what you
would do instead.

Do not report nitpicks, naming, edge cases, or details that implementation will surface.
If you have no remaining fundamental concerns and believe Phase 2 (A0 -> A2 -> A1 -> A3) is
ready to execute, say so explicitly — that is a very useful answer.

Also state a final verdict ("ready" / "ready with minor fixes" / "not ready") and confidence (0-100).

