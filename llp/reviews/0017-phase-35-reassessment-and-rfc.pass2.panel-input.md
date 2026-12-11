You are one reviewer on a 5-seat Pass 2 panel reviewing the revised post-Phase-3 research LLP (LLP 0017) and Phase 3.5 RFC (LLP 0017.000). Do not spawn agents, clone anything, run remote commands, or edit files. Read only.

IMPORTANT: you have no tools in this session (or must not invoke tools/emit XML tool tags). Review strictly from the frozen revised documents below.

---
<a id="llp-0017-post-phase-3-empirical-findings-and-plan-reassessment"></a>

# LLP 0017: Post-Phase-3 Empirical Findings, Compiler Cracks, & Roadmap Reassessment

**Type:** Research
**Status:** Draft
**Systems:** Language, Compiler, Sunfish, Pilot, Interop, Verification, Runtime
**Author:** Antigravity, requested by ccheever
**Date:** 2026-12-11
**Revision:** 2026-12-11, revised after 5-seat blind panel Pass 1 (`Astra`, `Fable`, `Opus`, `Grok`, `Neon`): corrected Crack 5's detector-bias interpretation (Edge 3's `n=2` bugs were caught cheaply by 3-arm parity while Edge 2's unsound deletions hide by construction), corrected Crack 2's LOC framing (Hybrid relies on Rust crates while Laser authored SHA-256/HTTP/JSON inline), noted that a parity divergence must always be fixed in the compiler rather than routed around in user code, and explicitly noted that Goal #1 stays unmeasured until a symmetric multi-trial benchmark runs.
**Related:** LLP 0000, LLP 0000.000, LLP 0011, LLP 0011.000, LLP 0014, LLP 0015, LLP 0016, LLP 0017.000, [NOT-DOING](../rules/NOT-DOING.md). Reviews: Pass 1 ([input](reviews/0017-phase-35-reassessment-and-rfc.pass1.panel-input.md), [Astra](reviews/0017-phase-35-reassessment-and-rfc.pass1.astra.md), [Fable](reviews/0017-phase-35-reassessment-and-rfc.pass1.fable.md), [Opus](reviews/0017-phase-35-reassessment-and-rfc.pass1.opus.md), [Grok](reviews/0017-phase-35-reassessment-and-rfc.pass1.grok.md), [Neon](reviews/0017-phase-35-reassessment-and-rfc.pass1.neon.md)).

## Summary

[observed] Phases 0–3 delivered a working zero-external-crate `laserc` compiler (`crates/laser-*`), all four Phase 2 Target A subsystems against live `ibex3` (`A0`, `A1`, `A2`, `A3`, plus opt-in `ibex3` branch `feat/laser-phase2-optin` passing `108/108` tests), and all five Phase 3 Target B (`a2-edge-router`) gates (`3.0a`–`3.3`, commit `74977313`).

[observed] Building and benchmarking a complete multi-worker networked application (`a2-edge-router`) on top of `laserc` + `ibex-embed-c` exposed **two sharp classes of empirical evidence**:
1. **Assumptions that held up better than expected** — justifying keeping `Copy-and-Patch` dev JIT, compiler `machine`/`yield` lowering, `Own[ByteBuf]`, and `ibex3` internal determinism patches off the roadmap.
2. **Five concrete cracks in the current compiler, view ergonomics, multi-module tooling, file budgets, and verification coverage** that govern our immediate hotfix + Phase 3.5 + Phase 4 plan ([LLP 0017.000](0017.000-phase-35-soundness-extern-std-and-bakeoff.rfc.md)).

---

## 1. Hypotheses Confirmed — What to Keep Deferred

| Hypothesis / Deferred Item | Empirical Evidence Observed Across Phases 2–3 | Roadmap Consequence |
|---|---|---|
| **Cached Clang + `lld` + Sunfish vs. Custom Dev JIT** | Target B clean `-O3` release build+link = **`910.1 ms`** (`52.8×` faster than Cargo's `48.1 s`); 1-module incremental dev rebuild (Sunfish `3/4` CAS hit + `clang -O0` + `lld` `cdylib`) = **`90.8–110.9 ms`** (`< 200 ms` bar); Sunfish cache = **`662 KiB`**; stripped binary = **`3,364 KiB`** (`<` Hybrid's `3,565 KiB`). | **Keep Copy-and-Patch and custom CPU backends off the roadmap** until a much larger program actually misses `< 200 ms` incremental. |
| **Explicit Typed State Machines vs. Compiler `machine`/`yield`** | Target B's uniform-ownership `ConnState` record (`PHASE_READ_HEAD`, `PHASE_READ_BODY`, `PHASE_WRITE_RESP`, `PHASE_CLOSING`) gave static Law 3, zero-alloc cancellation, and `11/11` `assert_sometimes!` DST coverage with zero new CFG lowering code. | **Keep `machine`/`yield` deferred** until ≥ 3 independent real apps show clear pain from explicit state enums. |
| **Roc-Style Platform Driver + Zero-Compiler Embed Spikes (`Gate 3.0a`)** | Running a pure C `main` spike before touching `laserc` caught a real GC relocation bug (`collect_major()` moved an unpinned closure `Value` → fixed via `Vm::pin_host_root`), proved `50/50` ASLR determinism and `8`-VM-per-thread isolation with **zero `ibex3` patches**, proved `evalPolicy` takes **`175.2 ns`** (`0.5%` of request time), and kept 100% of Beam code pure and 3-arm Pilot-tested. | **Keep the Roc-style platform driver pattern** (platform drives OS/sim I/O and calls pure Pilot-tested Beam) and adopt "C-driver spike first" as a standing pattern. |
| **Inline `FixedArray[T, N]` vs. Growable `Own[ByteBuf]`** | `FixedArray[T, N]` with exact compile-time Octagon length seeding handled SHA-256 (`[u32, 64]`, `[u8, 64]`, `[u8, 32]`), JSON decimal/response scratch (`[u8, 256]`, `[u8, 12]`), and all `smoke.mjs` / `run-track2.mjs` payloads (`<= 64 B`) with `0 LASER_TRAP_*` sites and zero heap allocation. | **Keep `Own[ByteBuf]` deferred** until a real workload genuinely needs unbounded growable buffers in Beam. |

---

## 2. Five Concrete Cracks Uncovered by Phase 3

### Crack 1 (P0 Live Miscompilation) — Silent `inout` / `out` Pass-by-Value Miscompilation in `laser-emit-c`
- **Observed:** While implementing `sha256_compress(inout h: FixedArray[u32, 8], ...)` in [hmac_sha256.lsr](../targets/target_b_edge_router/laser/hmac_sha256.lsr), `laser test`'s 3-arm parity runner caught a real miscompilation: **Pilot** (`crates/laser-pilot/src/lib.rs:451–456`) propagates mutations to `inout`/`out` arguments back into caller locals, whereas **C11 codegen** (`crates/laser-emit-c/src/ffi.rs:89–108`, `crates/laser-emit-c/src/emit.rs:365,969,1080`) only checks `is_large_in_record(ty, ParamMode::In, module)` and passes non-slice `inout`/`out` parameters (`Scalar`, `Record`, `Sum`, `FixedArray`, `Arena`, `Pool`) **by value (`T l_0`)**, silently discarding every mutation!
- **Process lesson caught by panel (Opus #1, Fable #1):** Working around `sha256_compress` in user Beam code routed around the very 3-arm guardrail that caught the bug. A Pilot-vs-C parity divergence is **always** a P0 compiler defect — fix immediately as a standalone hotfix before any feature work!

### Crack 2 (View Ergonomics & Hot-Path Round-Trip) — Missing `Slice.sub` and `FixedArray.as_slice` / `.as_mut_slice`
- **Observed:** Because Beam lacks `slice.sub(off, len)` and `fixed_arr.as_slice()`/`.as_mut_slice()`:
  1. [conn_machine.lsr](../targets/target_b_edge_router/laser/conn_machine.lsr#L316-L331) had to bounce out to C ([platform.h](../targets/target_b_edge_router/platform/platform.h#L139-L152)) solely so C could slice `body` and `sig_hex` out of `rx_buf` and call back into Beam's `step_webhook_auth_and_json`.
  2. [webhook_json.lsr](../targets/target_b_edge_router/laser/webhook_json.lsr#L371-L468) duplicated `append_bytes` and `append_i32_dec` inline over `jbuf: FixedArray[u8, 256]` because `jbuf` could not project a lexical `MutSlice[u8]` view.
- **Honest LOC framing (Fable Pass 1):** Target B's `2,021` Beam LOC vs. Hybrid's `1,117` LOC (`360` `.ibx.ts` + `757` Rust) is largely because Hybrid pulls SHA-256, JSON, and formatting from `.ibx.ts` stdlib/crates while Laser had zero `std/` modules yet. The real Crack 2 metrics are **zero C bounce-back round-trips** and **zero duplicated formatting loops**.

### Crack 3 (CLI & Shared Library Ergonomics) — Single-File `laser check`/`test` and Zero `std/` Modules
- **Observed:** `laser check <file.lsr>` and `laser test <file.lsr>` currently only inspect single standalone files (failing on multi-module `use` imports like `conn_machine.lsr`), and no `std/` search path exists for universal verified primitives like SHA-256/HMAC and byte formatting.
- **Note on `extern fn` / `main()` (5/5 panel convergence):** Pulling `router_worker_drive_rx` into Beam behind Pilot-unsupported `extern fn`s would *remove* Target B's orchestration from 3-arm Pilot parity and violate the Roc-style platform driver pattern validated in Phase 3. Fixing Crack 2 (`Slice.sub`) eliminates the C bounce-back *without* breaking 3-arm parity; `extern fn` should wait until it has a transitive `ffi` facet and Pilot-bindable Beam stubs!

### Crack 4 (Maintainability & Cap Pressure) — Three Core Compiler Files Within ~90 Lines of the 1,500-Line Hard Cap
- **Observed (`wc -l` as of `74977313`):**
  - `crates/laser-ir/src/laws.rs`: **`1,411 / 1,500` LOC** (`89` lines left)
  - `crates/laser-emit-c/src/emit.rs`: **`1,410 / 1,500` LOC** (`90` lines left)
  - `crates/laser-ir/src/elaborate.rs`: **`1,382 / 1,500` LOC** (`118` lines left)
- **Impact:** Splitting these cleanly below `1,000` LOC each is the true mechanical prerequisite for Phase 4.

### Crack 5 (Detector-Honest TCB Coverage & Unmeasured Goal #1)
- **Observed bug distribution (corrected for detector bias per 5/5 panel):**
  - Both real miscompilations in Phases 1–3 (`u64` wrap truncation in A1, `inout` pass-by-value in Phase 3) were **missing rows in type-directed lowering tables** in `laser-emit-c`, and both were caught **immediately** by differential execution against Pilot once a real workload exercised them.
  - Meanwhile, "0 observed unsound check deletions in `laser-verify`" is **weak evidence** because an unsound Edge-2 check deletion hides by construction on inputs tests rarely reach (and LLP 0015 already caught a verification-pipeline soundness hole on warm cache hits!).
  - **Therefore:** Edge 3's right immediate response is a **systematic `TypedIR` op × type-width × `ParamMode` 3-arm conformance matrix + structured random well-typed program differential generator + header/ABI checker** (cheap, covers 100% of the compiler, catches the exact observed bug class!), while **Edge 2's independent Lean-checked Farkas/Octagon witness checker remains Priority 1 for formal Phase 4 TCB closure**!
- **Observed gap against [LLP 0000.000](0000.000-fire-goals.principles.md) Goal #1:** We still have zero blind agent-authoring data. A small exploratory multi-run **Laser friction study** is the right Phase 3.5 instrument to find recurring diagnostic/ergonomic rough edges; formal Laser-vs-Rust Goal #1 claims remain **explicitly unmeasured** until a symmetric, multi-family, multi-trial benchmark runs with frozen toolchains.

---

## 3. Confidence Assessment

- **[observed]** All measurements, LOC counts, and bug root causes above are verified directly from the repository at commit `74977313`.
- **[inferred]** Following 5/5 panel convergence, our immediate execution sequence is tightened and unbundled in [LLP 0017.000](0017.000-phase-35-soundness-extern-std-and-bakeoff.rfc.md): **(1) standalone P0 `inout`/`out` hotfix + lowering-matrix tests** → **(2) compiler file splits** (unblocking Phase 4 immediately!) → **(3) `Slice.sub`/`FixedArray.as_slice` + multi-module `check`/`test` + tiny `std/{sha256,fmt_bytes}` + Target B C-bounce removal** → **(4) multi-trial blind Laser friction pilot**, with **Phase 4 Edge 2 witness checker** unblocked right after step (2).


---

<a id="llp-0017000-phase-35-soundness-extern-std-and-bakeoff"></a>

# LLP 0017.000: Phase 3.5 Plan — P0 `inout` Hotfix, Exhaustive Edge-3 Lowering Matrix, Sound Lexical Views, Multi-Module Tooling, Compiler Splits, & Blind Laser Friction Study

**Type:** RFC
**Status:** Draft
**Systems:** Language, Compiler, Sunfish, Pilot, Interop, Verification, Runtime
**Author:** Antigravity, requested by ccheever
**Date:** 2026-12-11
**Revision:** 2026-12-11, revised after 5-seat blind panel Pass 1 (`Astra`, `Fable`, `Opus`, `Grok`, `Neon`; §3): promoted P0 `inout`/`out` lowering fix to an immediate standalone first commit (before splits/features) with NO C11 `restrict`, explicit `out` vs. `inout` separation (forbidding `out` on `AffineRaii`, caller-owned `DropLocal`, no `MutSlice` descriptor rebinding, `@export_abi` disjointness/copy-in guard); tightened `Slice.sub` and `FixedArray.as_slice`/`.as_mut_slice` with whole-root Law-1 locking, non-rebindable `let`-only scope safety (closing stack-escape UB), and honest Octagon deletion expectations; dropped `extern fn` + host-loop migration from Phase 3.5 (keeping Target B's Roc-style platform driver + 100% 3-arm Pilot parity while shipping multi-module `laser check`/`test` + `--std-dir`); narrowed committed `std/` to `std/sha256.lsr` and `std/fmt_bytes.lsr`; reframed Gate 3.5d from a confounded 1-run Laser-vs-Rust bakeoff to a multi-trial blind Laser friction study with bounded triage; and replaced the bespoke Core-C symbolic lift-back validator in Phase 4 with an exhaustive 3-arm lowering-matrix + structured differential generator + ABI checker alongside Priority-1 Edge-2 Lean witness checking (unblocked immediately after splits, without a `TypedIR` freeze).
**Parent:** LLP 0017
**Related:** LLP 0000, LLP 0000.000, LLP 0011, LLP 0011.000, LLP 0014, LLP 0016, LLP 0017, [NOT-DOING](../rules/NOT-DOING.md). Reviews: Pass 1 ([input](reviews/0017-phase-35-reassessment-and-rfc.pass1.panel-input.md), [Astra](reviews/0017-phase-35-reassessment-and-rfc.pass1.astra.md), [Fable](reviews/0017-phase-35-reassessment-and-rfc.pass1.fable.md), [Opus](reviews/0017-phase-35-reassessment-and-rfc.pass1.opus.md), [Grok](reviews/0017-phase-35-reassessment-and-rfc.pass1.grok.md), [Neon](reviews/0017-phase-35-reassessment-and-rfc.pass1.neon.md)).

## Summary

[inferred] Following unanimous 5-seat panel convergence on [LLP 0017](0017-post-phase-3-empirical-findings-and-plan-reassessment.research.md), Phase 3.5 is **unbundled and sharply narrowed** so the live P0 `inout` miscompilation lands immediately as its own commit, compiler splits immediately unblock Phase 4 (Edge 2 Lean witness checker against a versioned VC format — **no `TypedIR` freeze required**), and the remaining Phase 3.5 gates close real ergonomic/testing gaps (`Slice.sub`, `FixedArray.as_slice`, multi-module `check`/`test`, `std/{sha256,fmt_bytes}`, exhaustive Edge-3 lowering matrix, and a blind multi-trial Laser friction pilot) without weakening 3-arm Pilot parity or introducing premature FFI/UB hazards.

---

## 1. Revised Architectural Contracts (Post-5-Seat Panel Convergence)

### 1.1 Decision 1 — Standalone P0 `inout`/`out` Fix, Ownership Separation, & Zero `restrict` (5/5 Convergence)

[inferred]
1. **Single authoritative `c_param_passing(ty, mode, module) -> ParamPassing { ByVal, ConstPtr, MutPtr }`** shared across `emit.rs`, `ffi.rs`, and `sunfish` `.lsri` hashing:
   - `MutPtr` (`T *`): `ParamMode::InOut` or `ParamMode::Out` on `Scalar`, `Record`, `Sum`, `FixedArray`, `Arena*`, or `Pool`.
   - `ConstPtr` (`const T *`): `ParamMode::In` on `Record` (`size > 16`), `FixedArray` (`size > 16`), `Arena*`, or `Pool`.
   - `ByVal` (`T`): all other `in`/`move` parameters and 2-word `Slice`/`MutSlice`/`SlabView` descriptors (`MutSlice` interior mutation goes through `.ptr`; **rebinding a `MutSlice` parameter descriptor itself (`s = other`) is a hard Tier-0 compile error**!).
2. **Strict `inout` vs. `out` ownership rules (Neon #1, Opus #1, Grok #1):**
   - **Caller owns `inout`:** Callees MUST NEVER emit `DropLocal` on, or `move`-consume, any `inout` parameter (`Arena`/`Pool`/`LinearProtocol`).
   - **`out` forbidden on `AffineRaii`/`LinearProtocol`:** Return owned containers (`Arena`/`Pool`) by value/`move`; `out` is permitted only on `Copy` types (`Scalar`, POD `Record`, `Sum`, `FixedArray`), zero-initialized on entry so trap-unwinding never observes uninitialized storage or invalid discriminants.
3. **No C11 `restrict` in Phase 3.5 (4/5: Astra 97, Opus 80, Grok 84, Neon 88):** Do not emit `restrict` on `MutPtr` or `ConstPtr` — avoids silent Clang `-O3` UB on any aliasing edge case while Target B already exceeds `200k req/s`.
4. **`@export_abi` C-boundary aliasing guard (Opus #1):** On `@export_abi` functions that take both a `MutPtr` and any other pointer parameter (`ConstPtr`/`MutPtr`) of compatible type, either emit an entry pointer-disjointness check returning `LASER_TRAP_CONTRACT` on overlap OR copy-in `ConstPtr` POD values at the exported wrapper so external C callers can never break Tier-1/Law-1 invariants.
5. **Engineering norm:** Any Pilot-vs-C 3-arm parity divergence is always treated as a P0 compiler defect and fixed in `laserc`, never worked around in user Beam source.

### 1.2 Decision 2 — Sound Lexical Views: `Slice.sub` & `FixedArray.as_slice` / `.as_mut_slice` (5/5 Convergence)

[inferred]
1. **Stack-lifetime & aliasing soundness (closing Neon #1, Opus #4, Grok #2, Astra #2):**
   - Derived views (`slice.sub(off, len)`, `slice.sub_mut(off, len)`, `arr.as_slice()`, `arr.as_mut_slice()`) MUST bind to **immutable (`let`-only, non-rebindable)** lexical locals (never assigned to an outer `var` binding and never rebound across `if`/`else` branches!), guaranteeing by construction that a view can **never** outlive an inner-block stack `FixedArray`!
   - **Whole-root-local Law-1 locking:** Deriving a view from `root` or `root.field` acquires a shared (`as_slice`/`sub`) or exclusive (`as_mut_slice`/`sub_mut`) lock on the **entire root local** for the view's lexical scope, rejecting any `Assign`, `move`, or conflicting `inout` call on `root` while the view is live.
   - `SecondClass*` privilege rules continue to forbid returning views or storing them inside any `Record`, `Sum`, `Arena`, or `Pool`.
2. **Honest Octagon proof scope (closing Astra #2, 95/100):**
   - `FixedArray.as_slice()` / `.as_mut_slice()` requires zero runtime bounds checks and seeds `dst.len == N` exactly into Octagons.
   - `Slice.sub(off, len)` / `MutSlice.sub_mut(off, len)` emits an overflow-safe `u64` bounds check `(uint64_t)off + (uint64_t)len > (uint64_t)slice.len` when unproved, and deletes that check whenever the existing 2-variable Octagon domain proves it (e.g., `off == 0 && len <= slice.len`, constant `off`/`len`, or explicit user guard `(off <= slice.len) && (len <= (slice.len -% off))` where `slice.len -% off` is bound to a local). Do **not** expand the verifier beyond Octagons to chase arbitrary 3-variable `off + len <= slice.len` formulas; provide fallible/user-guarded patterns for zero-trap kernels and prove check deletion per kernel!

### 1.3 Decision 3 — Multi-Module `laser check`/`test` + `--std-dir`, Keeping Target B's Roc-Style Platform Driver (5/5 Convergence)

[inferred]
- **Ship in Phase 3.5:**
  1. **Multi-module `laser check <entry.lsr>` and `laser test <entry.lsr>`:** Automatically load transitive `use` imports (resolving sibling `.lsr` files first, then `<repo>/std/*.lsr` or `--std-dir <path>`), running full verification and 3-arm parity (`-O3 == ASan/UBSan == Pilot`) across multi-module programs!
- **Explicitly Deferred out of Phase 3.5 (5/5 panel consensus):**
  - **Defer `extern fn`, Beam-owned `pub fn main()`, and moving `router_worker_drive_rx` out of `platform.h`!** Keeping `platform_os.c` / `platform_sim.c` as Roc-style host drivers calling into pure Beam preserves **100% 3-arm Pilot parity** across all Target B Beam code, while `Slice.sub` + `FixedArray.as_mut_slice` eliminate the artificial `step_conn_rx` ↔ `step_webhook_auth_and_json` C bounce-back cleanly!
  - When `extern fn` is added in a future RFC, it will carry a **transitive `ffi` facet** (never silently erased into `certify: no_trap`/`no_alloc`), explicit retention/mutation/callback contracts, and **Pilot-bindable Beam test stubs**.

### 1.4 Decision 4 — Pre-Phase-4 Compiler Splits & Narrow `std/` Cut (5/5 Convergence)

1. **Compiler file splits (every `.rs` file `< 1,000` LOC — the real prerequisite for Phase 4):**
   - `crates/laser-ir/src/laws.rs` (`1,411` LOC) → `laws.rs` + `laws_audit.rs`
   - `crates/laser-emit-c/src/emit.rs` (`1,410` LOC) → `emit.rs` + `emit_expr.rs`
   - `crates/laser-ir/src/elaborate.rs` (`1,382` LOC) → `elaborate.rs` + `elaborate_stmt.rs`
2. **Narrow, spec-complete committed `std/` (4/5: Opus, Fable, Grok, Neon):**
   - Extract strictly the two universal, spec-complete primitives into `std/`:
     - **`std/sha256.lsr`** (FIPS-180-4 SHA-256 using real `inout h: FixedArray[u32, 8]`, RFC 4231 HMAC-SHA256, `ct_eq_hex`)
     - **`std/fmt_bytes.lsr`** (`append_bytes`, `append_i32_dec`, `append_u32_dec`, `eq_slice_exact`, `eq_slice_ci`)
   - Keep `http1_parse.lsr` and `webhook_json.lsr` inside `targets/target_b_edge_router/laser/` until a 2nd–3rd real app validates general `std/` protocol interfaces.

### 1.5 Decision 5 — Multi-Trial Blind Laser Friction Study (Not a Confounded 1-Run Goal #1 Verdict — 5/5 Convergence)

[inferred]
- **Scope:** Run a **non-blocking multi-trial Laser-only blind friction-discovery study** (`3` fresh independent blind runs per task across `>= 2` model families where available) over two self-contained tasks (`Task 1`: binary TLV + CRC-32 packet validator/encoder; `Task 2`: bounded `Pool[Session]` token-bucket rate limiter), using a **frozen, task-agnostic Beam quickstart card** written *before* drafting the tasks.
- **Reporting & bounded triage:** Record verbatim metrics (`turns`, `compile_ms`, `wall_ms`, `residual_checks`, categorized friction log) in `llp/0017.001-blind-laser-friction-study.research.md`. Fix **diagnostic messages** freely; any IR/language change requires **reproduction across `>= 2` independent runs/models** (never changing `TypedIR` on single-run noise!). Explicitly state that comparative Laser-vs-Rust Goal #1 validation remains open for a symmetric, pre-registered multi-trial benchmark later.

### 1.6 Decision 6 — Phase 4 Re-Sequencing: Exhaustive Edge-3 Lowering Matrix Now + Priority-1 Edge-2 Lean Witness Checker (5/5 Convergence)

[inferred]
- **Edge 3 (shipped immediately in Phase 3.5 — Gate 3.5a/b):** Build a **systematic `TypedIR` lowering conformance matrix** covering every `(op × scalar width × ParamMode × type class × single/multi-module call)` checked under 3-arm parity (`Native -O3 == Native ASan/UBSan == Pilot`), plus a **structured random well-typed Beam program generator** diffed against Pilot and an automated **`.lsri` / C header ABI consistency check**. Directly prevents regressions of both observed Edge-3 bug classes (`u64` wrap truncation & `inout` pass-by-value) across 100% of the compiler!
- **Edge 2 (Phase 4 Priority 1 — unblocked immediately after Gate 3.5a splits!):** Start the **independent Tier-1 Farkas + Octagon witness checker** over a **versioned VC format** (+ offline Lean 4 soundness proof) without waiting for a `TypedIR` freeze or Target B/friction-study completion!
- **Core-C translation validation deferred to feasibility gate:** Do not build a bespoke per-block Core-C symbolic lift-back validator as Priority 1; revisit via established formal tools (CBMC / LLVM-IR + Alive2) or a bounded pilot (that must catch both historical bugs including cross-module `inout`) only after Edge 2 + the Edge 3 matrix are green.

---

## 2. Unbundled Staged Execution Plan (`Hotfix → 3.5a → 3.5b → 3.5c → 3.5d`)

### Step 0 (Immediate Standalone Hotfix) — P0 `inout`/`out` Lowering + Edge-3 Matrix Foundation
- Implement unified `ParamPassing` (`ByVal` / `ConstPtr` / `MutPtr`) with **zero `restrict`**, separate `out` vs. `inout` ownership checks (`DropLocal` forbidden on `inout`, `out` forbidden on `AffineRaii`, `MutSlice` descriptor rebinding rejected, `@export_abi` pointer-disjointness/copy-in guard).
- Restore `sha256_compress(inout h: FixedArray[u32, 8], ...)` in Target B!
- Add the **systematic Edge-3 3-arm conformance matrix** (`op × width × ParamMode × type × multi-module`, covering `u8`/`i32`/`u32`/`i64`/`u64`/`f64`, `Record`, `Sum`, `FixedArray`, `Arena`, `Pool`, `Slice`/`MutSlice`) + structured differential generator (`200+` generated well-typed Beam programs).
- **Exit gate:** `cargo test --workspace`, all A0–A3 live Cargo suites, and Target B 3-arm parity + DST 100% green.

### Gate 3.5a — Compiler Splits (Unblocks Phase 4 Immediately!)
- Split `laws.rs` (`laws.rs` + `laws_audit.rs`), `emit.rs` (`emit.rs` + `emit_expr.rs`), and `elaborate.rs` (`elaborate.rs` + `elaborate_stmt.rs`) so **every** hand-written Rust file is `< 1,000` LOC.
- **Exit gate:** `cargo test --workspace` + `npm run check` green; **Phase 4 Edge 2 witness checker is now unblocked**.

### Gate 3.5b — `Slice.sub`, `FixedArray.as_slice`/`.as_mut_slice`, Multi-Module `check`/`test`, & `std/{sha256,fmt_bytes}`
- Implement `Slice.sub`/`sub_mut` and `FixedArray.as_slice`/`.as_mut_slice` with whole-root Law-1 locking, `let`-only non-rebindable lifetime safety (plus negative compile-error tests rejecting outer-scope escape, root mutation while view is live, and `MutSlice` rebinding), and honest Octagon proof deletion.
- Add multi-module `laser check` / `laser test` + `--std-dir` resolution.
- Extract `std/sha256.lsr` (using real `inout h`) and `std/fmt_bytes.lsr` (`0` `raw`, `0 LASER_TRAP_*`, 3-arm tested via `laser test`).
- **Exit gate:** `laser test std/sha256.lsr std/fmt_bytes.lsr`, multi-module `laser check`/`test`, and negative Law-1/escape tests 100% green.

### Gate 3.5c — Target B Refactor (Eliminating Crack 2 Symptoms Without Losing 3-Arm Parity)
- Refactor `targets/target_b_edge_router/laser/` to import `std/sha256` & `std/fmt_bytes`, collapse `step_conn_rx` + `step_webhook_auth_and_json` into **one pure Beam step** via `rx_buf.sub(off, len)` (eliminating the C bounce-back round-trip completely!), and eliminate duplicated `jbuf` formatting loops via `jbuf.as_mut_slice()`, keeping `platform_os.c` / `platform_sim.c` as the thin Roc-style host driver.
- **Exit gate:** **0 C round-trips on the webhook hot path**, **0 duplicated byte formatters**, **0 `LASER_TRAP_*` sites**, verbatim `smoke.mjs` + 1,000-seed 8-worker DST + TSan + ASan/UBSan/LSan + same-host bakeoff **`>= 200k req/s`** (`0` regression!).

### Gate 3.5d — Multi-Trial Blind Laser Friction Study (Non-Blocking Research)
- Write a frozen, task-agnostic 2-page Beam quickstart card (`docs/beam-quickstart.md`), then run `3` independent blind runs × `2` tasks across `>= 2` model families where available (recording all metrics & friction points in `llp/0017.001-blind-laser-friction-study.research.md`), fixing recurring (`>= 2` runs) diagnostic/ergonomic gaps.

---

## 3. Panel Review History & Dispositions — Pass 1 (5 Blind Seats: Astra, Fable, Opus, Grok, Neon)

| # | Pass 1 Finding | Seats | Resolution Applied |
|---|---|---|---|
| **1** | **Fix P0 `inout` miscompilation immediately as a standalone hotfix** (not buried in a phase gate), separate `out` vs. `inout` ownership, forbid `MutSlice` descriptor rebinding, guard `@export_abi` aliasing, and **omit C11 `restrict`**. | **5 / 5** (Astra 97, Opus 85/80, Fable 90, Grok 81/84, Neon 88) | **Adopted (§1.1, Step 0):** Standalone hotfix first, zero `restrict`, explicit `out` vs. `inout` rules, `@export_abi` guard, parity-divergence norm. |
| **2** | **Tighten `Slice.sub` / `FixedArray.as_slice` soundness & Octagon honesty:** prevent inner-block stack escape (`let`-only/scope-checked), enforce whole-root Law-1 locking, and don't overclaim 3-variable Octagon `off + len <= len`. | **5 / 5** (Astra 95, Neon 92, Fable 85, Opus 80, Grok 73) | **Adopted (§1.2, Gate 3.5b):** Non-rebindable `let` views + whole-root Law-1 locks + honest 2-var Octagon proof deletion + checked fallback. |
| **3** | **Keep Target B's Roc-style platform driver & 3-arm Pilot parity (defer `extern fn` / host-loop migration):** moving `router_worker_drive_rx` behind Pilot-unsupported `extern fn` removes the hot path from 3-arm parity; `Slice.sub` fixes Crack 2 directly; ship multi-module `check`/`test` now. | **5 / 5** (Astra 88, Neon 84, Grok 78, Opus 75, Fable 60 cond.) | **Adopted (§1.3, Gate 3.5b–c):** Multi-module `check`/`test` + `--std-dir` ship now; `extern fn` + `main()` deferred cleanly until transitive `ffi` facet + Pilot stubs exist. |
| **4** | **Replace bespoke Core-C symbolic lift-back validator with exhaustive Edge-3 lowering matrix + differential generator + ABI checker; keep Edge 2 Lean witness checker Priority 1 (and don't block Phase 4 on a `TypedIR` freeze!).** | **5 / 5** (Neon 86, Astra 84, Grok 77, Fable 75, Opus 70) | **Adopted (§1.6, Step 0, Gate 3.5a):** Exhaustive 3-arm conformance matrix + differential generator in Step 0; Edge 2 Lean witness checker unblocked right after Gate 3.5a splits against a versioned VC format. |
| **5** | **Narrow committed `std/` to `sha256` + `fmt_bytes`** (keep `http1`/`json` in Target B until a 2nd consumer exists) and replace the LOC-relocation metric with zero C round-trips + zero duplicated formatters. | **4 / 5** (Neon 85, Fable 70, Grok 70, Opus 65) | **Adopted (§1.4, Gate 3.5b–c).** |
| **6** | **Reframe bakeoff as a multi-trial blind Laser friction study** (don't claim Goal #1 validation from confounded `N=1` Laser-vs-Rust runs; bound triage to recurring friction, never changing `TypedIR` on single-run noise). | **5 / 5** (Astra 96, Neon 87, Fable 85, Grok 82, Opus 70) | **Adopted (§1.5, Gate 3.5d).** |

---

This is Pass 2 after unanimous Pass 1 directional revisions. Report ONLY remaining fundamental issues: wrong problem, wrong approach, a load-bearing assumption that still does not hold, a contradiction introduced by the revisions, or a constraint that breaks it. At most five, most serious first. For each: the issue, why it is fundamental, and what you would do instead.

Do not report nitpicks, naming, edge cases, or details that implementation will surface. If you have no remaining fundamental concerns, say so directly — that is a useful answer.
End with your overall verdict (Ready / Ready with minor fixes / Needs revision) and confidence (0-100).
