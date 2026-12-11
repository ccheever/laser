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

## 1. Concrete Soundness & Completeness Findings in `laser-verify`, `laser-emit-c`, and `laser-sunfish` (`[observed]`)

Putting a Lean witness checker on top of `laser-verify` **before** auditing `verify_t1.rs`'s existing proof obligations and compiler seams would certify an incomplete/unsound contract model. Direct line-by-line inspection (initial audit + Pass 1 blind panel code checks across Opus, Fable, and blind Neon) revealed **two distinct bug classes** across nine concrete findings:

### Class A — Active Check-Deletion & Memory-Safety Soundness Holes (`-O3` Can Execute Unchecked UB/OOB!)

#### Finding 1 (P0 Deletion Hole): Both `IrStmt::While` AND `IrStmt::ForCounted` Pollute `loop_head` With Unproved `invariants` Inside Their Fixpoint Loop!
- **Source:** [crates/laser-verify/src/verify_t1.rs:730–733](file:///home/ccheever/projects/laser/crates/laser-verify/src/verify_t1.rs#L730-L733) (`ForCounted`), [verify_t1.rs:886–890](file:///home/ccheever/projects/laser/crates/laser-verify/src/verify_t1.rs#L886-L890) (`While`), and [verify_t1.rs:147](file:///home/ccheever/projects/laser/crates/laser-verify/src/verify_t1.rs#L147) (`certified_bounds_eliminated`).
- **What happens:**
  - `While` checks `entry_invs_ok`, blindly assumes every `invariant` inside the fixpoint loop, and **never checks back-edge preservation at all**.
  - `ForCounted` checks preservation *after* the widening fixpoint, **but still assumes unproved `invariants` inside the widening fixpoint itself** (lines 730–733), polluting `loop_head` even if preservation later fails!
  - `certified_bounds_eliminated` (line 147) checks only `!residuals.any(|r| r.kind == "bounds_check")`, ignoring `LoopEntry` / `LoopPreservation` residuals!
- **Impact:** A false `invariant` that holds on entry can trick `verify_t1` into **unsoundly deleting bounds checks** inside loops.

#### Finding 2 (P0 Deletion Hole): Private Callee `requires:` Are Assumed Without Checking Call Sites AND Omitted in `-O3`, Plus `emit_pure_expr` Silently Drops Unsupported `requires:`!
- **Source:** [crates/laser-verify/src/verify_t1.rs:286–289](file:///home/ccheever/projects/laser/crates/laser-verify/src/verify_t1.rs#L286-L289), [verify_t1.rs:628–656](file:///home/ccheever/projects/laser/crates/laser-verify/src/verify_t1.rs#L628-L656), [crates/laser-emit-c/src/emit.rs:470–477](file:///home/ccheever/projects/laser/crates/laser-emit-c/src/emit.rs#L470-L477), [crates/laser-emit-c/src/emit_expr.rs:415–441](file:///home/ccheever/projects/laser/crates/laser-emit-c/src/emit_expr.rs#L415-L441), [crates/laser-sunfish/src/lib.rs:271–272](file:///home/ccheever/projects/laser/crates/laser-sunfish/src/lib.rs#L271-L272).
- **What happens:**
  1. `emit.rs:471` emits runtime `requires:` guards ONLY when `f.export_abi || self.opts.force_all_checks`, while `verify_t1` assumes `f.requires` unconditionally and never checks callee `requires:` at `IrStmt::Call`. Calling a private helper with a bad index executes **unchecked OOB at `-O3`**.
  2. `emit_expr.rs:415–441` (`emit_pure_expr`) returns `None` for `ContainerLen`, `Unary` (`!`, `-`), `Cast`, `FieldGet`, `Mul`/`Div`, and `Byte` (and emits `l_0` instead of `*l_0` on pointer params), **silently dropping** `@export_abi` runtime `requires:` guards while `verify_t1` still assumes them!
  3. `SunfishCache::compute_lsri_bytes` hashes only `f.requires.len()` and `f.ensures.len()` — editing a `pub fn`'s contract without changing its clause count fails to invalidate callers.

#### Finding 3 (P0 Seam & Codegen Holes): C11 `(uint32_t)(idx)` Truncation, Unenforced `slice.len <= INT32_MAX`, Unsound Signed `WrapSub`, Raw C11 `Shl`/`Shr` UB, and Eager Short-Circuit/While-Cond Evaluation
- **Source:** [emit.rs:523–885,1018–1028](file:///home/ccheever/projects/laser/crates/laser-emit-c/src/emit.rs#L523-L576), [verify_t1.rs:273](file:///home/ccheever/projects/laser/crates/laser-verify/src/verify_t1.rs#L273), [domain_ops.rs:443–465](file:///home/ccheever/projects/laser/crates/laser-verify/src/domain_ops.rs#L443-L465), [emit_expr.rs:256–362](file:///home/ccheever/projects/laser/crates/laser-emit-c/src/emit_expr.rs#L256-L362).
- **What happens:**
  1. Runtime bounds checks in `emit.rs` cast index expressions to `(uint32_t)(idx_s)` before comparing against `len` (`if ((uint32_t)(idx) >= slice.len)`), and `ForCounted` casts loop bounds to `uint32_t` — silently truncating 64-bit (`u64`/`i64`/`usize`) indices (e.g., `1u64 << 32` passes the guard and then indexes OOB!) and diverging from Pilot.
  2. `verify_t1` assumes `0 <= slice.len <= i32::MAX` for every slice parameter, but `emit.rs` emits zero `@export_abi` entry guard enforcing `len <= INT32_MAX` (unlike `Arena`/`Pool` in `rt_h.rs`), allowing a C caller passing `len = 3_000_000_000u` to trigger unchecked `u32` overflow in `-O3`.
  3. `domain_ops.rs:443,459` treats `a -% b` as `a - b` whenever `b <= a` without checking signedness — unsound for signed `i32`/`i64` (e.g. `INT_MAX -% (-1)` wraps!).
  4. `emit_expr.rs:361–362` lowers `<<`/`>>` to raw C11 shifts with no width mask or UB guard (`n >= bitwidth` or negative signed LHS is C11 UB).
  5. `emit_expr.rs:256–257` evaluates `rhs` checked-arith temporaries *before* short-circuit `&&`/`||`, contradicting `verify_t1.rs:1023–1040`; `emit.rs:1028` hoists `While` condition checked-arith temporaries *before* the loop instead of evaluating per iteration.

#### Finding 4 (P1 Runtime Safety): `LaserArena` / `LaserPool` Heap Memory Leak on Trap Exit Paths
- **Source:** [crates/laser-emit-c/src/emit.rs:447–961](file:///home/ccheever/projects/laser/crates/laser-emit-c/src/emit.rs#L447-L961).
- **What happens:** Local trap returns (`return LASER_TRAP_*`) skip dropping live heap-spilled `Arena`/`Pool` locals in the current frame, and `emit.rs:447` leaves `LaserArena.desc.drop_fn` uninitialized before `arena_new`.

### Class B — False-Claim (`PROVED` / `no_trap`) & Witness-Readiness Holes (Runtime Checks Stay, Claims Overstate)

#### Finding 5 (P0 Claim Hole): `ensures:`, `decreases:`, `PureExpr::Cast`, and `UnaryOp::Neg` Produce False `PROVED` / `no_trap` Claims Due to Silent Wildcard Visitors
- **Source:** [verify_t1.rs:99,1027–1088](file:///home/ccheever/projects/laser/crates/laser-verify/src/verify_t1.rs#L1027-L1088), [emit_expr.rs:227–240](file:///home/ccheever/projects/laser/crates/laser-emit-c/src/emit_expr.rs#L227-L240).
- **What happens:**
  1. `verify_t1` computes `local_trap_free = rep.residuals.is_empty() && !has_pool_trap` over visitors with silent `_ => {}` wildcard arms (`verify_t1.rs:238,372,1086`).
  2. Consequently, `PureExpr::Cast` skips visiting checked arithmetic inside `as_u32(a + b)` (keeping the C runtime check while falsely claiming `no_trap`!), `UnaryOp::Neg` on `i32`/`i64` keeps `laser_i32_neg_checked` while falsely claiming `no_trap`, and `ensures:` / `decreases:` are never checked at all (falsely reporting `PROVED`!).
  3. Notice WHY the existing 3-arm fuzzer, 200-fn generator, and DST missed both Class A and Class B bugs: they never generated adversarial `while`/`for` invariants, callers violating private `requires:`, `INT_MIN` negation, or arithmetic inside `Cast`, and had no deletion-soundness oracle asserting that no site marked `unchecked = true` can ever trap!

#### Finding 6 (Witness-Design Reality): `farkas.rs` Overflows, Rational Farkas Cannot Replay Integer Octagon Tightening, and Sunfish Doesn't Bind Post-Verify `ir_hash`
- **Source:** [farkas.rs:46–71](file:///home/ccheever/projects/laser/crates/laser-verify/src/farkas.rs#L46-L71), [octagon.rs:186,199,477,503](file:///home/ccheever/projects/laser/crates/laser-verify/src/octagon.rs#L186-L199), [laser-sunfish/src/lib.rs:373,421,728–778](file:///home/ccheever/projects/laser/crates/laser-sunfish/src/lib.rs#L373-L421).
- **What happens:**
  1. `farkas.rs` uses `saturating_mul` instead of `checked_mul` and only brute-forces `<= 3` hypotheses over `<= 64` entries; `0/158` Target B deleted checks emit any `FarkasCert` today.
  2. `octagon.rs` performs integer tightening (`2x <= 2k + 1 => x <= k`), which pure rational Farkas (`sum m_i h_i <= goal`) **cannot** replay — a Chvátal–Gomory integer division step (`k > 0`, `acc == k * goal.coeffs`, `floor(rhs_sum / k) <= goal.rhs`) is required in the v1 witness format!
  3. `SunfishCache` computes `pre_ir_hash` *before* `verify_module` (all `unchecked = false`), and `hash_stmt_canonical` omits `ForCounted.invariants` and falls back to `Debug` (including `Span` byte offsets!) for `While`, `SliceReadLe`, `SliceEqAt`, `Arena*`, and `Pool*`.

### Host Toolchain & Product Reality (`[observed]`)
- **Lean 4.36.0 IS installed locally** at `$HOME/.elan/toolchains/leanprover--lean4---v4.36.0/bin/` — along with **independent kernel checkers `leanchecker`, `lean4lean`, and `nanoda_bin`**!
- **`z3`, `cvc5`, `cbmc`, and `alive-tv` are MISSING** on this host, and [NOT-DOING.md](../rules/NOT-DOING.md) excludes SMT integration unless explicitly moved.
- **`/home/ccheever/projects/ibex3-laser-optin`** (`feat/laser-phase2-optin`, commit `12efda5`) still carries pre-Phase-3.5 generated artifacts and MUST be re-synced right after Step 4.0 so real `ibex3` tests validate the hardened compiler immediately.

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
