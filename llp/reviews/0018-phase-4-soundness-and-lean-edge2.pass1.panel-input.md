You are one reviewer on a 5-seat blind panel reviewing Laser v2's post-Phase-3.5 reassessment (LLP 0018) and Phase 4 RFC (LLP 0018.000). Do not spawn agents, clone anything, run remote commands, or edit files. Read only.

---
# Document 1: LLP 0018 (Post-Phase-3.5 Empirical Findings & Phase 4 Reassessment)
<a id="llp-0018-post-phase-35-soundness-and-phase-4-reassessment"></a>

# LLP 0018: Post-Phase-3.5 Empirical Findings — Verifier Soundness Audit, Host Toolchain Reality, and Phase 4 Reassessment

**Type:** Research
**Status:** Draft
**Systems:** Verification, Compiler, Runtime, Sunfish, Interop, Language
**Author:** Antigravity, requested by ccheever
**Date:** 2026-12-11
**Related:** LLP 0000, LLP 0000.000, LLP 0011, LLP 0011.000, LLP 0014, LLP 0016, LLP 0017, LLP 0017.000, LLP 0017.001, [NOT-DOING](../rules/NOT-DOING.md)

## Summary

[observed] Phase 3.5 ([LLP 0017.000](0017.000-phase-35-soundness-extern-std-and-bakeoff.rfc.md), commits `3ee07d22`..`96284867`) completed every gate:

- **Step 0a (`3ee07d22`):** Split `laws.rs`, `elaborate.rs`, and `emit.rs` (plus `laser-pilot/src/eval_pure.rs` in 3.5a); every hand-written source file is cleanly under the 1,500-LOC cap (largest: `verify_t1.rs` at 1,281 LOC; total compiler workspace: 22,614 LOC across 34 Rust files).
- **Step 0b (`21a7e16f`):** Fixed the P0 `inout`/`out` lowering bug via `param_passing.rs` (`ByVal`/`ConstPtr`/`MutPtr`, zero `restrict`), enforced `LSR1010`/`LSR1011`/`LSR1012`, bumped Sunfish ABI (`v2`/`v4`), added byte-range `@export_abi` overlap guards under `force_all_checks`, and restored `sha256_compress(inout h)` with `0 LASER_TRAP_*`.
- **Gate 3.5a (`fa4a7b08`):** Shipped 2-variable Octagon-provable lexical views (`tail`/`take`/`tail_mut`/`take_mut`/`as_slice`/`as_mut_slice`), multi-module `laser check`/`verify`/`test`/`build` + `--std-dir`, and committed `std/sha256.lsr` (`95/95` checks deleted) + `std/fmt_bytes.lsr` (`14/14` deleted).
- **Gate 3.5b (`46855472`):** Refactored Target B (`targets/target_b_edge_router`) onto `std/{sha256,fmt_bytes}` + lexical views, eliminating **100% of C bounce-back round-trips** and duplicated formatters while keeping **`158/158` checks deleted (`0 LASER_TRAP_*`)**, 1,000-seed 8-worker DST + 10k leak sweep (`11/11` coverage), verbatim `smoke.mjs` (`-O3` + TSan), and **`209,881 req/s`** 5-trial median throughput.
- **Gate 3.5c (`f4251f00`):** Added the multi-module Edge-3 lowering matrix, 200-fn (800-exec) structured generator, and `.lsri`/`.h`/`.c` ABI checker — **catching and fixing 3 real compiler bugs on its first run** (non-movable SBO self-pointers in `LaserArena`/`LaserPool`, missing checked/wrapping C11 helpers for `u8`/`i64`/`u64` where `i64 /` and `%` silently fell through to `+`, and silent `RecordId(0)` mis-elaboration of `Pool[u32]`).
- **Gate 3.5d (`96284867`, [LLP 0017.001](0017.001-blind-laser-friction-study.research.md)):** Ran 3 blind trials × 2 tasks across Neon, Claude Opus 5.5, and Codex (`gpt-6.2-sol`) — **`6/6` `PROVED` (`0` residuals, `0.42–8.39 ms`) and `6/6` 3-arm parity** — catching and fixing imported-function call validation (`LSR0106`–`LSR0109`), call-scoped temporary `.as_slice()` lock release, `line:col` spans, and `docs/beam-quickstart.md`.

Before launching **Phase 4** (sketched in [LLP 0014 §3.2](0014-laser-v2-phase-2-and-beyond.rfc.md#32-phase-4-sketch--honest-tcb-reduction--tier-2-smt-updated-per-llp-0017000) as "Edge-2 Lean-verified Tier-1 witness checking + optional Tier-2 SMT"), we audited `crates/laser-verify`, `crates/laser-emit-c`, `crates/laser-ir`, the live host environment, and `ibex3`. The audit uncovered **six concrete soundness/completeness holes inside `verify_t1.rs` and `emit.rs`** plus **critical toolchain facts** that must directly reshape Phase 4.

---

## 1. Six Concrete Soundness & Completeness Findings in `laser-verify` and `laser-emit-c` (`[observed]`)

Putting a Lean witness checker on top of `laser-verify` **before** auditing `verify_t1.rs`'s existing proof obligations would certify an incomplete/unsound contract model. Direct line-by-line inspection of `crates/laser-verify/src/verify_t1.rs`, `crates/laser-verify/src/farkas.rs`, and `crates/laser-emit-c/src/emit.rs` reveals six concrete holes:

### Finding 1 (P0 Soundness Bug): `IrStmt::While` Assumes `invariants` Without Checking Preservation!
- **Source:** [crates/laser-verify/src/verify_t1.rs:860–948](file:///home/ccheever/projects/laser/crates/laser-verify/src/verify_t1.rs#L860-L948).
- **What happens:** `ForCounted` (lines 788–825) correctly checks loop-invariant preservation on a dry clone before assuming `invariants` during the final body pass. **`While` does NOT!** At lines 886–890, `While` checks `entry_invs_ok`, then **blindly assumes every `invariant` inside the fixpoint loop** (`assume_cond(&mut body_state, inv, true, ...)`), **never checks preservation at the back-edge**, and exits the fixpoint with `loop_head` polluted by unproved invariants!
- **Impact:** A false `invariant` that holds on entry (e.g., `var i = 0; while ... { invariant i < s.len; i += 100; s.at(i) }`) can trick `verify_t1` into **unsoundly deleting bounds checks** inside a `while` loop and still returning `PROVED`!

### Finding 2 (P0 Contract-Soundness Hole): `ensures:` Postconditions, Callee `requires:`, and `decreases:` Measures Are Completely Unverified by `verify_t1`!
- **Source:** [crates/laser-verify/src/verify_t1.rs:286–289](file:///home/ccheever/projects/laser/crates/laser-verify/src/verify_t1.rs#L286-L289), [verify_t1.rs:628–656](file:///home/ccheever/projects/laser/crates/laser-verify/src/verify_t1.rs#L628-L656), [verify_t1.rs:996–1002](file:///home/ccheever/projects/laser/crates/laser-verify/src/verify_t1.rs#L996-L1002), [crates/laser-emit-c/src/emit.rs:470–477](file:///home/ccheever/projects/laser/crates/laser-emit-c/src/emit.rs#L470-L477).
- **What happens:**
  1. **`ensures:` is NEVER checked at `IrStmt::Return` in `verify_t1.rs`!** Searching `crates/laser-verify/src/` shows `f.ensures` is only read in `spec_audit.rs:33` (`f.ensures.len()` for hashing) — `verify_function` never verifies any `ensures:` clause, yet `laser verify` prints `PROVED (score=1.000)` on functions with arbitrary (even false!) `ensures:` clauses like `examples/slab_scan.lsr` (`ensures: result <= slab.len`) and `examples/http_head.lsr`! Only Pilot checks `ensures:` at runtime.
  2. **Internal callee `requires:` are NEVER checked at call sites AND never emitted on non-`export_abi` callees in `-O3`!** `emit.rs:471` emits runtime `requires:` guards ONLY if `f.export_abi || self.opts.force_all_checks`. Meanwhile, `verify_t1.rs:287` **unconditionally assumes `f.requires`** inside private functions, and `verify_t1.rs:628` (`IrStmt::Call`) **never checks the callee's `requires:`**! Result: a public function can call a private helper with `requires: idx < buf.len` passing an arbitrary `idx = 999999`, `verify_t1` deletes the bounds check inside the helper, `emit.rs` omits the `requires:` guard on the private helper at `-O3`, and `-O3` performs an **unchecked out-of-bounds memory read**!
  3. **`decreases:` is parsed and required by `laws.rs:910` (to satisfy `no_trap` without `facets: fuel`), but `verify_t1.rs` never checks non-negativity or strict decrease!**
- **Impact:** Right now `requires:` on a private function is an **unsoundness trapdoor** in `-O3`, and `ensures:` / `decreases:` are **unchecked prose** outside Pilot. Any Phase 4 proof-witness checker MUST close these three contract holes first — otherwise Lean would formally certify proofs built on unverified assumptions!

### Finding 3 (P0 Soundness Bug): Trapping `UnaryOp::Neg` on `i32`/`i64` (`INT_MIN`) and Sub-Expression Checks Inside `PureExpr::Cast` Are Skipped by `verify_t1`!
- **Source:** [crates/laser-verify/src/verify_t1.rs:1027–1088](file:///home/ccheever/projects/laser/crates/laser-verify/src/verify_t1.rs#L1027-L1088), [crates/laser-emit-c/src/emit_expr.rs:227–240](file:///home/ccheever/projects/laser/crates/laser-emit-c/src/emit_expr.rs#L227-L240).
- **What happens:**
  1. `check_pure_expr` has NO arm for `PureExpr::Cast { expr, .. }` — it falls into `_ => {}`! Any checked arithmetic inside `as_u32(a + b)` or `as_i32(x / y)` is **never visited by `verify_t1`** (so `certify: no_trap` falsely succeeds even when `emit_expr.rs` emits `LASER_TRAP_OVERFLOW`/`LASER_TRAP_DIVZERO` inside the cast!).
  2. `PureExpr::Unary { op: UnaryOp::Neg, .. }` on `i32`/`i64` emits `laser_i32_neg_checked` / `laser_i64_neg_checked` in C11 (trapping on `INT_MIN`), yet `check_pure_expr` neither checks `expr > INT_MIN` nor emits a residual — so `fn neg(in x: i32) -> i32 certify: no_trap { return -x }` reports `PROVED` while trapping on `i32::MIN`!

### Finding 4 (P1 Soundness Bug): `LaserArena` / `LaserPool` Memory Leak on Trap Exit Paths!
- **Source:** [crates/laser-emit-c/src/emit.rs:523–961](file:///home/ccheever/projects/laser/crates/laser-emit-c/src/emit.rs#L523-L961), [crates/laser-ir/src/drops.rs](file:///home/ccheever/projects/laser/crates/laser-ir/src/drops.rs).
- **What happens:** `drops.rs` computes `on_err_drops` for `Call` / `BuiltinCall`, and inserts `DropLocal` before `Return`/`Fail` — **but local trap returns (`if (...) return LASER_TRAP_BOUNDS;`, checked arith `_cks_N != LASER_OK`, `pool_get_mut == NULL`) execute raw `return LASER_TRAP_*` WITHOUT dropping live heap-spilled `Arena`/`Pool` locals in the current frame!**
- **Impact:** In any non-`no_trap` function (such as a `Pool`-using function that hits a stale handle after an `Arena` or `Pool` spilled past SBO onto the heap), trapping leaks heap memory (which ASan/LSan will flag in real workloads). Note that `emit.rs:447` also initializes `LaserArena` header fields without zeroing `desc.drop_fn` (which stays uninitialized until `arena_new`, though `len == 0` currently masks it).

### Finding 5 (P1 Soundness Subtlety): `verify_t1` `prove_arith_no_trap` & `farkas.rs` Overflows / Unrecorded Direct Octagon Proofs
- **Source:** [crates/laser-verify/src/farkas.rs:46–71](file:///home/ccheever/projects/laser/crates/laser-verify/src/farkas.rs#L46-L71), [crates/laser-verify/src/verify_t1.rs:1133–1223](file:///home/ccheever/projects/laser/crates/laser-verify/src/verify_t1.rs#L1133-L1223).
- **What happens:**
  1. In `farkas.rs`, `m.saturating_mul(c)` can saturate silently on pathological `i128` coefficients before `checked_add` (should use `checked_mul`, never `saturating_mul`, in a certificate checker!).
  2. More fundamentally for Phase 4: right now **only step 3 of `prove_in_bounds`** (the rare fallback) emits a `FarkasCert` (`self.farkas_certs.push(cert)` — **`0` Farkas certs were emitted across ALL of Target B and `std/`!**). Steps 1, 1b, 2 of `prove_in_bounds` AND all of `prove_arith_no_trap` read the `ClosedOctagon` directly and **emit ZERO proof certificates at all**!
  3. Furthermore, `prove_in_bounds` checks `oct` directly, which relies on the entire abstract interpreter (`domain_ops.rs` + `octagon.rs` + `verify_t1.rs` = ~2,464 LOC) being bug-free! Simply replaying `FarkasCert` on `hyps` extracted from `ClosedOctagon` **still trusts the entire Octagon abstract interpreter, transfer functions, loop widening, and `assume_cond`!**

### Finding 6 (Strategic / Architecture Reality Check): Host Toolchain & Goal #4 / Goal #5 Tradeoff
- **Host toolchain (`[observed]`):**
  - **Lean 4 IS installed locally** at `$HOME/.elan/toolchains/leanprover--lean4---v4.36.0/bin/lean` (`Lean v4.36.0`, plus `v4.34.1`, `lake`, `leanchecker`, `leanc` — just not on default `PATH` yet because `elan default` isn't set).
  - **`z3`, `cvc5`, `cbmc`, and `alive-tv` are ALL MISSING** on this host.
  - Therefore, **Lean 4 proof-witness checking is immediately executable locally today with zero external network installs**, whereas Z3/cvc5/Alive2 are not installed.
- **Sibling product reality (`[observed]`):**
  - `/home/ccheever/projects/ibex3-laser-optin` (`feat/laser-phase2-optin`, commit `12efda5`) is still sitting on pre-Phase-3.5 generated artifacts (before movable SBO `LaserArena`/`LaserPool` and `param_passing.rs` fixes) and has not yet been re-synced or evaluated for merging/expanding to real `ibex3` modules.
  - Meanwhile, **Goal #5 ("as cheap as possible to verify")** in [LLP 0000.000](0000.000-fire-goals.principles.md#5-as-cheap-as-possible-to-verify) is the **only one of the five goals that has NOT yet had its core formal-verification milestone built** (we have Tier-1 Octagons + 3-arm differential parity, which is strong testing/analysis, NOT a machine-checked formal proof of check deletion!).

---

## 2. What Phase 4 Should — and Should NOT — Be

Two candidate architectural approaches exist for Phase 4's Edge-2 Lean witness checker:

### Option A (Naive — Rejected): Replay Only `FarkasCert` Leaf Steps Against `ClosedOctagon` Hypotheses
- **Why it is weak:** As Finding 5 shows, `0` of Target B's `158` deleted checks even use `FarkasCert`, and checking `hyps => goal` still trusts the entire `2,464`-LOC Rust Octagon abstract interpreter (`assume_cond`, `widen`, `ForCounted`/`While` fixpoints, `SliceTail`/`SliceTake` transfer functions, `inout` havoc). It would be formal-verification theater.

### Option B (Principled — Proposed in [LLP 0018.000](0018.000-phase-4-sound-contracts-and-lean-edge2-witness-checker.rfc.md)): Close the Verifier Soundness Holes First, Then Build an **Independent Lean 4 Certificate Checker for Whole-Function Inductive Invariants + Proof Certificates on `TypedIR`**
- **Core idea (Necula Proof-Carrying Code / CompCert-style translation-validated abstract interpretation):**
  1. **Step 4.0 (Pre-Lean Soundness Closure — Mandatory First!):** Fix Findings 1–4 inside `laser-verify`, `laser-ir`, and `laser-emit-c` **before** writing a single line of Lean:
     - Fix `While` invariant preservation (Finding 1).
     - Enforce `ensures:` at `Return`, enforce callee `requires:` at `Call`/`BuiltinCall` (or emit runtime guards unconditionally on non-verified internal calls), and verify `decreases:` (non-negative + strictly decreasing) when a `while` loop lacks `facets: fuel` (Finding 2).
     - Visit `PureExpr::Cast` and check `UnaryOp::Neg` (`i32`/`i64` `> INT_MIN`) in `verify_t1.rs` (Finding 3).
     - Route frame-local `LASER_TRAP_*` exits through a single `goto _laser_trap;` cleanup epilogue (or drop live `Arena`/`Pool` locals) so no trapping function can leak heap-spilled containers (Finding 4).
     - Replace `saturating_mul` with `checked_mul` in `farkas.rs` (Finding 5).
  2. **Step 4.1 (Whole-Function Inductive Octagon/Linear Invariant Witness Format — `.lsrw`):**
     - Instead of trusting Rust's Octagon fixpoint iterator, `laser-verify` exports a compact, canonical, **self-contained proof witness (`.lsrw`)** per function containing:
       - The exact canonical `TypedIR` digest (`ir_hash`) and `--spec-lock` digest (`spec_hash`),
       - The **inductive loop invariants** (linear/octagonal inequalities at each `ForCounted`/`While` loop head — extracted straight from the converged `loop_head` `ClosedOctagon`!),
       - Explicit **Farkas certificates** justifying EVERY safety VC (loop entry, loop preservation, every deleted bounds check `SliceLoad`/`SliceStore`/`SliceTail`/`SliceTake`/`SliceEqAt`/`SliceReadLe`/`V128LoadU`/`ArenaGet`/`ArenaSet`, every deleted checked arithmetic op, every callee `requires:`, and every `ensures:` at `Return`)!
  3. **Step 4.2 (Mechanized Lean 4 Proof-Witness Checker — `lean/LaserCheck/`):**
     - Using the locally installed **Lean 4.36.0** (`lean`/`lake`, zero external mathlib dependency — pure Lean 4 core!), formalize:
       1. A compact, exact **abstract semantics / weakest-precondition VC generator (`VCGen`)** over the certified Tier-1 `TypedIR` fragment (`Scalar`, `Slice`, `FixedArray`, `Arena`, `Let`, `Assign`, `SliceLoad/Store/Tail/Take/EqAt/ReadLe`, `If`, `ForCounted`, `While`, `Call`, `Return`, `requires`, `ensures`),
       2. A **proven-sound Farkas + integer-linear implication checker** (`Theorem farkas_sound`: if `checkFarkas hyps goal mults = true`, then for every integer valuation `ρ`, `(∀ h ∈ hyps, evalIneq ρ h) → evalIneq ρ goal`),
       3. A **proven-sound whole-function witness verifier** (`Theorem checkFn_sound`: if `checkFn ir witness = true`, then every `unchecked = true` site in `ir` is semantically guaranteed non-trapping under the modeled `TypedIR` semantics and every `ensures:` holds on `Return`!).
     - Compile the Lean 4 checker to a standalone native binary (`laser-lean-check` via `lake build`) so checking a whole module witness takes **`< 20 ms`** (NOT invoking Lean's elaborator per build!).
  4. **Step 4.3 (Sunfish Integration + Zero-Trust Replay on Cold AND Warm Cache Hits):**
     - Wire `laser verify --lean` / `laser audit --lean` and Sunfish artifact-bound `.lsrw` witness verification across **100% of `std/sha256.lsr`, `std/fmt_bytes.lsr`, `examples/{slab_scan,http_head}.lsr`, and Target B (`158/158` deleted checks!)**, verifying fresh VCs on BOTH cold and warm cache hits (`LLP 0017.000 §1.6`), plus **adversarial mutation negative tests** (corrupting a witness multiplier, weakening a guard, flipping `unchecked = true` on an unproved site, or tampering with `ir_hash` MUST be rejected by `laser-lean-check`!).
  5. **Step 4.4 (Optional / Parallel Track — Re-Sync `ibex3-laser-optin` & Assess Next Product Slice):**
     - Re-sync `/home/ccheever/projects/ibex3-laser-optin` onto the Phase 3.5 hardened `laser` generated artifacts (movable SBO `LaserArena`/`LaserPool` + `param_passing.rs` + `std/`), verify `108/108` `ibex3` tests stay green, and decide whether the next real product slice after Phase 4 is more of `ibex3` or a first slice in `exact` / `snapback4`.

### Open Directional Forks for the 5-Seat Blind Panel
1. **Fork 1 — Scope of the Lean 4 Checker (Whole-Function Inductive Checker vs. VC-Only Checker):**
   - Should the Lean 4 binary (`laser-lean-check`) include **both** the `TypedIR → VC` semantics/invariant checker AND the Farkas checker (eliminating `laser-verify` completely from Edge 2's TCB — leaving only the `TypedIR` serializer + Lean kernel + Lean compiler), OR should `VCGen` stay in Rust and Lean check only leaf Farkas VCs?
2. **Fork 2 — Execution Model of `laser-lean-check` (Compiled Native Lean 4 Binary vs. Kernel-Checked Lean Proof Terms):**
   - Compiling a proven-sound Lean 4 checker via `lake build` (`< 20 ms` per module, trusts Lean's compiler `leanc` + Lean's kernel, zero per-build elaboration latency) vs. generating `.lean` proof files checked by `lean` kernel on every CI build (slower, trusts only Lean's kernel). Can we get **both**: fast compiled `laser-lean-check` in dev/Sunfish + optional kernel `lean` replay (`decide` / `rfl` on exported theorems) in release/CI?
3. **Fork 3 — Phase 4 Sequencing (Verifier Soundness + Lean Edge-2 First vs. Tier-2 `forall`/SMT vs. Deeper `ibex3` / `exact` Product Replacement):**
   - Given `z3`/`cvc5` are not installed on this host while `lean 4.36.0` IS installed, should Phase 4 focus cleanly on **Soundness Closure (4.0) + Lean 4 Edge-2 Whole-Function Checker (4.1–4.3) + `ibex3-laser-optin` Artifact Sync (4.4)** and keep Tier-2 SMT (`forall`) deferred to Phase 4.5/5, OR does a real product workload already need `forall` / more `std/` / `extern fn` first?
4. **Fork 4 — Soundness of `While` Loops Using Wrapping Arithmetic (`+%`/`-%`) Inside Certified Functions:**
   - Target B and `std/sha256.lsr` rely heavily on `while i < n { ... i = i +% 1 }` and `pos = pos +% 1`. How should the Lean `TypedIR` semantics and inductive witness handle bitvector/modular `+%`/`-%` without either unsoundly pretending `+%` is mathematical `+` or blowing up proof complexity?

---
# Document 2: LLP 0018.000 (Phase 4 Plan RFC)
<a id="llp-0018000-phase-4-sound-contracts-and-lean-edge2-witness-checker"></a>

# LLP 0018.000: Phase 4 Plan — Verifier Soundness Closure, Whole-Function Lean 4 Edge-2 Witness Checker, and `ibex3` Opt-In Sync

**Type:** RFC
**Status:** Draft
**Systems:** Verification, Compiler, Sunfish, Runtime, Interop
**Author:** Antigravity, requested by ccheever
**Date:** 2026-12-11
**Parent:** LLP 0018
**Related:** LLP 0000, LLP 0000.000, LLP 0011, LLP 0011.000, LLP 0013.003, LLP 0014, LLP 0016, LLP 0017, LLP 0017.000, LLP 0017.001, LLP 0018, [NOT-DOING](../rules/NOT-DOING.md)

## Summary

[observed] Following Phase 3.5's completion (`3ee07d22`..`96284867`) and the empirical audit in [LLP 0018](0018-post-phase-35-soundness-and-phase-4-reassessment.research.md), Laser v2 has a fast, tested Tier-1 compiler (`209.9k req/s` Target B, `6/6` blind authoring trials `PROVED` in `< 9 ms`), **Lean 4.36.0** is installed locally on this host (`~/.elan`), and `z3`/`cvc5`/`alive-tv` are not installed. However, direct code audit found **five real soundness bugs inside `laser-verify` and `laser-emit-c`** (`While` unverified invariants, unchecked `ensures:`/`decreases:`/callee `requires:`, skipped `PureExpr::Cast` & `UnaryOp::Neg`, trap-exit heap leaks, and `saturating_mul` in `farkas.rs`), AND `0/158` of Target B's deleted checks currently emit any replayable proof certificate.

This RFC proposes a tight, risk-ordered **Phase 4** that delivers **Goal #5 ("as cheap as possible to verify")** honestly without formal-verification theater:

1. **Step 4.0 — Verifier & Trap-Drop Soundness Closure (Pre-Lean Mandatory Hotfix):** Fix all 5 empirical soundness bugs in `laser-verify` and `laser-emit-c` first, with adversarial regression tests.
2. **Step 4.1 — Whole-Function Inductive Proof Witness (`.lsrw`) Export in `laser-verify`:** Emit complete, self-contained, canonical proof witnesses (loop-head inductive linear invariants + per-obligation Farkas certificates covering **100% of deleted checks, callee `requires:`, and `ensures:`** — not just step-3 fallbacks!).
3. **Step 4.2 — Pure Lean 4.36.0 Mechanized Edge-2 Checker (`lean/LaserCheck/`):** Formalize `TypedIR`'s certified integer/slice/array operational semantics (with **exact modular `u32`/`u64` wrapping** vs. mathematical integer bounds!), prove **`Theorem farkas_sound`** and **`Theorem checkFn_sound`** with **zero `sorry` / zero `axiom`** (pure Lean 4 core, no mathlib), and compile `laser-lean-check` via `lake build` (`< 20 ms` per module) PLUS a `--kernel-replay` path emitting a `.lean` proof file checked directly by the Lean kernel (`lean` / `leanchecker`) for CI/release!
4. **Step 4.3 — Sunfish & CLI Zero-Trust Integration + Adversarial Negative Suite:** Bind `.lsrw` witnesses to canonical `TypedIR` + `--spec-lock` BLAKE3 hashes; verify **100% of `std/sha256.lsr`, `std/fmt_bytes.lsr`, `examples/{slab_scan,http_head}.lsr`, and Target B (`158/158` checks)** through `laser-lean-check` on BOTH cold and warm Sunfish cache hits; prove adversarial mutations (corrupted multiplier, forged `unchecked = true`, broken loop invariant, tampered `ir_hash`) are rejected `100%` of the time.
5. **Step 4.4 — `ibex3-laser-optin` Artifact Sync & Post-Phase-4 Product Reassessment:** Refresh `/home/ccheever/projects/ibex3-laser-optin` (`feat/laser-phase2-optin`) with Phase 3.5 + Step 4.0 hardened generated artifacts (movable SBO `LaserArena`/`LaserPool`, `param_passing.rs`, trap-safe cleanup), confirm `108/108` `ibex3` tests stay green, and defer Tier-2 `forall`/SMT cleanly to Phase 4.5/5.

---

## 1. Architectural Decisions & Contracts

### 1.1 Step 4.0 — Closing the Five Verifier & Codegen Soundness Holes

Every bug below MUST be fixed and regression-tested BEFORE writing Lean witnesses:

1. **Sound `IrStmt::While` invariant preservation (`verify_t1.rs`):**
   - Mirror `ForCounted`'s dry-clone preservation check on `While`: NEVER assume `invariants` inside the widening fixpoint before proving preservation at the back-edge!
   - If any `invariant` fails entry (`LoopEntry`) OR back-edge preservation (`LoopPreservation`), emit a residual obligation and **do NOT assume that invariant** during the final body check pass.
   - Add an adversarial negative regression (`while` with true-on-entry, false-on-back-edge invariant followed by OOB `s.at(i)`) asserting `verify_module` rejects check deletion and emits `LoopPreservation`.

2. **Sound Contract Checking (`ensures:`, callee `requires:`, and `decreases:`):**
   - **`ensures:` at every `IrStmt::Return`:** In `verify_t1.rs`, bind a dedicated `result` variable in `VarMap` (for scalar return values) and verify every linear/octagonal `ensures:` clause at every `IrStmt::Return`; emit `FailurePriority::Postcondition` (`kind = "postcondition"`) residuals for any unproved `ensures:` (including unsupported non-octagonal `when is` / record-field `ensures:` unless explicitly proved — never silently mark unverified `ensures:` as `PROVED`!).
   - **Internal callee `requires:` soundness (closing the `-O3` trapdoor):**
     - At every `IrStmt::Call` / cross-module `__modcall_*`, `verify_t1` substitutes actual arguments into the callee's `requires:` and attempts to prove each precondition (exposing `requires` in `ModuleInterface` / `.lsri` so cross-module calls work too!).
     - **Fail-closed codegen invariant:** In `emit.rs`, emit runtime `if (!(req)) return LASER_TRAP_CONTRACT;` on EVERY function with non-empty `requires:` unless **every** caller statically proved them (and ALWAYS emit on `@export_abi` / `pub` entry points!). Never omit runtime `requires:` on a private function unless `verify_t1` proved all call sites!
   - **`decreases:` measure verification:** When a `while` loop carries an explicit `decreases: m` clause, `verify_t1` verifies `m >= 0` on loop entry and `m_after <= m_before - 1` across the loop body (otherwise emits a `LoopPreservation` residual).

3. **Visit `PureExpr::Cast` and Check Trapping `UnaryOp::Neg` (`verify_t1.rs`):**
   - Recurse into `PureExpr::Cast { expr, .. }` inside `check_pure_expr` so checked arithmetic inside `as_u32(a + b)` is verified and counted properly.
   - For `PureExpr::Unary { op: UnaryOp::Neg, expr, ty, .. }` on signed `i32`/`i64`, check `eval_interval(expr) > tlo` (`> i32::MIN` / `> i64::MIN`), add an `unchecked: bool` flag to `PureExpr::Unary`, and emit a residual (`arith_overflow`) if `INT_MIN` negation is not ruled out!

4. **Trap-Safe `LaserArena` / `LaserPool` Cleanup (`emit.rs` + `drops.rs`):**
   - In functions containing live `AffineRaii` locals (`Arena`/`Pool`), emit a function-local cleanup label `_laser_trap:` (holding `uint32_t _trap_code = LASER_OK;`) that runs `laser_arena_drop` / `laser_pool_drop` on all initialized `AffineRaii` locals in reverse order before `return _trap_code;` (and zero-initialize `desc.drop_fn = NULL` on `LaserArena` and `heap_block = NULL; bump_next = 0u; desc.drop_fn = NULL;` on `LaserPool` at function entry so dropping an uninitialized container before `arena_new`/`pool_new` is a guaranteed O(1) no-op!).
   - For `no_trap` functions with zero emitted checks (`0` traps), zero cleanup label is emitted (`0` codegen overhead on hot paths like Target B!).
   - Add an ASan/LSan regression: spill an `Arena` past its 1 KiB SBO onto the heap, then intentionally trigger `LASER_TRAP_BOUNDS` and `LASER_TRAP_OVERFLOW` — assert **0 bytes leaked** under LSan!

5. **Checked-Only Farkas Checker (`farkas.rs`):**
   - Replace `saturating_mul` with `checked_mul` inside `verify_farkas_cert` so overflowing coefficients fail closed (`false`) instead of saturating.

---

### 1.2 Step 4.1 — Whole-Function Canonical Proof Witness Format (`.lsrw`)

To remove the entire `laser-verify` abstract interpreter (`~2,464` LOC of Rust Octagon/widening/fixpoint code) from Edge 2's TCB, `verify_t1` will emit a deterministic, canonical binary/s-expr proof witness (`.lsrw`, versioned `v1`) per verified function:

- **Header binding:** `(ir_hash, spec_hash, fn_name, var_table, param_bounds)`
- **Certified IR Mirror (`CheckIr`):** Exact deterministic serialization of the function's Tier-1 `TypedIR` body (statements, expressions, `unchecked` flags, `requires`, `ensures`, loop IDs), hashed with BLAKE3 to match Sunfish's canonical IR hash!
- **Inductive Loop Invariants:** For every `ForCounted` and `While` loop `L`, the list of linear inequalities (`sum c_i * x_i <= rhs`) holding at the loop header (exported directly from the converged `ClosedOctagon` at `loop_head` — compact, typically 5–25 two-variable inequalities per loop!).
- **Farkas Proof Table:** An explicit positive-integer Farkas certificate `[(hyp_idx, mult)]` for **every** proof obligation in the function:
  1. Every loop-entry obligation (`pre_state => loop_inv[L]`),
  2. Every loop-preservation obligation (`loop_inv[L] ∧ guard ∧ body_transfer => loop_inv[L]'`),
  3. Every `unchecked = true` safety check (`SliceLoad`, `SliceStore`, `SliceTail`, `SliceTake`, `SliceEqAt`, `SliceReadLe`, `V128LoadU`, `ArenaGet`, `ArenaSet`, checked `Add`/`Sub`/`Mul`/`Div`/`Rem`, signed `Neg`),
  4. Every proved callee `requires:` and `ensures:` at `Return`.
- **Handling `+%` / `-%` modular arithmetic soundly (Addressing Fork 4):**
  - The witness checker does **NOT** pretend `a +% b == a + b` unconditionally!
  - Instead, `TypedIR` operational semantics in Lean models `WrapAdd`/`WrapSub`/`WrapMul` modulo `2^w` (exact bit-width semantics: `u8`, `u32`, `u64`, `i32`, `i64`), and provides **one proved-sound conditional promotion lemma**:
    - If `0 <= a` and `0 <= b` and `a + b <= MAX_T` (proved by a Farkas cert from the current linear context!), then `wrap_add_T(a, b) = a + b`!
    - Similarly for `WrapSub`: if `b <= a` (for unsigned `T`, proved by Farkas!), then `wrap_sub_T(a, b) = a - b`!
    - Otherwise (e.g., CRC/SHA-256 bit-mixing `h +% a`, `i *% 4` when unguarded), the result is soundly abstracted ONLY to its type range `[MIN_T, MAX_T]`!
  - Check on Target B & `std/`: in `while i < n { ... i = i +% 1 }`, inside the loop body `0 <= i <= n - 1` and `n <= i32::MAX`, so `i + 1 <= i32::MAX <= u32::MAX` IS trivially provable by 1 Farkas step — giving exact `i' = i + 1` in Lean with **100% bit-exact modular soundness**!

---

### 1.3 Step 4.2 — Pure Lean 4.36.0 Mechanized Edge-2 Checker (`lean/LaserCheck/`)

- **Zero external Lean dependencies (pure Lean 4.36.0 core only — zero `mathlib` download, `< 5 s` `lake build`!).**
- **Directory layout:** `lean/LaserCheck/` (excluded from JS/Rust 1,500-LOC cap or kept cleanly `< 500` LOC per `.lean` file so it passes `caps` too!).
- **Core Lean modules:**
  1. `Syntax.lean`: Exact `CheckIr` AST (`ScalarTy`, `BinOp`, `PureExpr`, `Stmt`, `FnIr`) + `LinIneq` + `FarkasCert` + `FnWitness`.
  2. `Semantics.lean`: Big-step / fuel-indexed operational semantics `evalStmt` with explicit trap states (`Trap.Bounds`, `Trap.Overflow`, `Trap.DivZero`, `Trap.Contract`) and **exact modular wrap arithmetic** (`Int.emod` for `WrapAdd`/`WrapSub`/`WrapMul`, exact bounds for checked ops and slice ops).
  3. `Farkas.lean`: Executable `checkFarkas (hyps : Array LinIneq) (goal : LinIneq) (mults : Array (Nat × Nat)) : Bool` + machine-checked **`Theorem farkas_sound`** (`checkFarkas = true → ∀ ρ, (∀ h ∈ hyps, h.holds ρ) → goal.holds ρ`).
  4. `Checker.lean`: Executable whole-function symbolic/invariant checker `checkFn (fn : FnIr) (w : FnWitness) : Bool` + machine-checked **`Theorem checkFn_sound`**:
     > If `checkFn fn w = true`, then for every initial valuation satisfying parameter type bounds, slice length caps (`0 <= len <= INT32_MAX`), and `fn.requires`, executing `fn.body` **NEVER enters a trap at any `unchecked = true` site** and every normal `Return` satisfies `fn.ensures`!
  5. `Main.lean`: CLI entrypoint (`laser-lean-check <witness.lsrw>`) compiled natively via `lake build`, PLUS a `--emit-kernel-proof <out.lean>` mode that generates a tiny Lean theorem file (`theorem mod_ok : checkModule mod witness = true := by native_decide` / `by decide` — note: using `by decide` or explicit kernel reduction in CI avoids trusting the Lean code generator completely!).
- **Honest Edge-2 TCB statement (zero overclaiming!):**
  - **Removed from TCB:** All `2,464` LOC of `laser-verify` (`octagon.rs`, `domain_ops.rs`, `verify_t1.rs`, widening, closure, fixpoint search, Farkas search).
  - **Remaining Edge-2 TCB:**
    1. Rust `TypedIR` → `.lsrw` `CheckIr` serializer (`~200` LOC, audited & tested against `ir_hash` and Pilot),
    2. Lean 4.36.0 kernel (and `leanc` compiler on the fast native `laser-lean-check` path; bypassed by `lean` kernel check in `--kernel-replay` CI mode),
    3. Semantics fidelity between `Semantics.lean`, Pilot, and `laser-emit-c` (continuously guarded by Edge 3's 3-arm matrix + 1,000-fn fuzzer + 200-fn generator).

---

### 1.4 Step 4.3 — Sunfish & CLI Integration + Adversarial Negative Suite

- **CLI:**
  - `laser verify --lean <file.lsr>` — generates `.lsrw`, runs `laser-lean-check`, prints `LEAN VERIFIED (<ms>, <N>/<N> obligations checked)`.
  - `laser audit --lean <file.lsr>` — updates Edge 2 in the 5-Edge TCB Ledger from `Tier1-Octagon+Farkas` to `Lean4-Verified-Inductive-Checker (0 sorry, 0 axiom)`.
- **Sunfish warm-cache soundness (`LLP 0017.000 §1.6`):**
  - Store `.lsrw` witness blobs in Sunfish CAS keyed by `(ir_hash, spec_hash)`.
  - When `--lean` is enabled, **even on a warm `.o` cache hit**, re-serialize `CheckIr` freshly from the current elaborated `TypedIR` and run `laser-lean-check` against the cached `.lsrw` witness — never trusting a cached `certify_ok = 1` bit!
- **Acceptance Corpus (`100%` Lean-checked):**
  - `examples/slab_scan.lsr`, `examples/http_head.lsr`,
  - `std/sha256.lsr` (`95/95` deleted checks), `std/fmt_bytes.lsr` (`14/14` deleted checks),
  - Target B (`http1_parse.lsr`, `webhook_json.lsr`, `conn_machine.lsr` — **`158/158` deleted checks across all 5 modules**).
- **Adversarial Mutation Suite (Mandatory Negative Controls):**
  - Mutate 6 distinct ways on a valid `.lsrw` witness: (1) perturb one Farkas multiplier, (2) weaken a loop invariant, (3) flip an unproved check to `unchecked = true`, (4) forge `wrap_add` promotion without proving no-overflow, (5) tamper with `ir_hash` / `spec_hash`, (6) forge a false `ensures:` clause. Assert **`laser-lean-check` rejects 6/6 with exit code != 0**!

---

### 1.5 Step 4.4 — `ibex3-laser-optin` Sync & Explicit Non-Goals for Phase 4

- **Refresh `/home/ccheever/projects/ibex3-laser-optin` (`feat/laser-phase2-optin`):**
  - Regenerate the opt-in A0/A1/A2/A3 C11 headers/sources in the sibling worktree using the Phase 3.5 + Step 4.0 hardened `laser` compiler (picking up movable SBO `LaserArena`/`LaserPool`, `param_passing.rs`, and trap-safe cleanup).
  - Run `cargo test` both with and without Laser features (`108/108` passing); keep branch local (do not push to `expo/ibex3` without human confirmation).
- **Explicitly OUT of scope for Phase 4 (deferred cleanly to Phase 4.5 / Phase 5):**
  - Tier-2 SMT (`z3`/`cvc5`) for `forall` array quantifiers (not installed on host; zero current targets blocked on `forall`).
  - `extern fn` / Beam `main()` / replacing Target B's Roc-style platform driver.
  - Formal Core-C / LLVM-IR Alive2 translation validation (Edge 3's matrix + 4,800-exec differential fuzzers remain active and honest).

---

## 2. Execution Sequence & Exit Gates

| Gate | Deliverable | Hard Exit Criteria |
|---|---|---|
| **Step 4.0** | Verifier & Trap-Drop Soundness Closure | All 5 audit findings fixed (`While` preservation, `ensures:`/`decreases:`/callee `requires:`, `Cast`/`Unary::Neg`, trap-exit `Arena`/`Pool` LSan-clean drop, `farkas.rs` `checked_mul`); 5 new adversarial negative regressions + full workspace/Target A0–A3/Target B green. |
| **Step 4.1** | Whole-Function `.lsrw` Witness Generator | `verify_t1` exports canonical `.lsrw` witnesses covering 100% of deleted checks, loop invariants, callee `requires:`, and `ensures:` across `examples/`, `std/`, and Target B; standalone Rust round-trip checker verifies 100% of generated `.lsrw` witnesses. |
| **Step 4.2** | Lean 4.36.0 `lean/LaserCheck/` Checker | `lake build` compiles `laser-lean-check` cleanly with **0 `sorry`, 0 `axiom`, 0 warnings** (`#print axioms checkFn_sound` prints ONLY standard Lean core axioms `propext`/`Quot.sound` or empty); `farkas_sound` + `checkFn_sound` fully proved. |
| **Step 4.3** | Sunfish & CLI `--lean` Replay + Adversarial Suite | `laser verify --lean` passes **100%** on `examples/{slab_scan,http_head}`, `std/{sha256,fmt_bytes}`, and Target B (`158/158` checks) in `< 50 ms` per module; warm Sunfish cache replays fresh `CheckIr`; `--kernel-replay` verified by `lean` on `slab_scan` + `std/fmt_bytes`; 6/6 adversarial witness mutations rejected. |
| **Step 4.4** | `ibex3-laser-optin` Refresh | Regenerated A0/A1/A2/A3 artifacts on `feat/laser-phase2-optin` pass `108/108` `ibex3` tests with and without Laser features. |

---
# Panel Review Instructions

Report ONLY fundamental, directional, or structural issues: wrong problem, wrong approach, a load-bearing assumption that does not hold, a materially simpler design, or a constraint that breaks it. At most five issues, most serious first. For each: the issue, why it is fundamental, and what you would do instead.

Also explicitly weigh in on the four directional forks in LLP 0018 §2 (Fork 1: Whole-function Lean checker vs VC-only checker; Fork 2: Compiled Lean binary vs kernel replay; Fork 3: Phase 4 sequencing — Soundness + Lean Edge-2 vs Tier-2 SMT vs deeper ibex3/exact product work; Fork 4: Modular `+%`/`-%` handling in Lean operational semantics).

Do not report nitpicks, naming, edge cases, or details that implementation will surface. If you have no fundamental concerns, say so — that is a useful answer.
End with a clear verdict (`Ready` / `Ready with minor fixes` / `Needs revision` / `Wrong direction`) and your confidence as a number (0-100).
