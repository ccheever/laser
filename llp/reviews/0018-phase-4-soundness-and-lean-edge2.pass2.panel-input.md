You are one reviewer on a blind Pass 2 panel checking the REVISED Laser v2 Phase 4 RFC (LLP 0018.000) and updated research audit (LLP 0018) after Pass 1 convergence. Do not spawn agents, clone anything, run remote commands, or edit files. Read only.

This is Pass 2 (final check before implementation). Report ONLY remaining fundamental, directional, or load-bearing flaws (at most 5, most serious first) where the revised design still contradicts itself, leaves a hidden TCB hole, or will stall during implementation. Do not report nitpicks or implementation details. If no fundamental blockers remain, say so plainly.

End with a clear verdict (`Ready` / `Ready with minor fixes` / `Needs revision` / `Wrong direction`) and your confidence (0-100).

---
# Revised LLP 0018.000 (Phase 4 Plan RFC)
<a id="llp-0018000-phase-4-sound-contracts-and-lean-edge2-witness-checker"></a>

# LLP 0018.000: Phase 4 Plan — Verifier Soundness Closure, `ibex3` Sync, and Staged Lean 4 Cutpoint Witness Checker

**Type:** RFC
**Status:** Draft
**Systems:** Verification, Compiler, Sunfish, Runtime, Interop
**Author:** Antigravity, requested by ccheever
**Date:** 2026-12-11
**Revision:** 2026-12-11, revised after Pass 1 blind 4-seat panel review (`Astra: Needs revision (90)`, `Fable: Needs revision (80)`, `Opus: Needs revision (76)`, `Neon: Needs revision (90)`; `Grok` timed out in CLI non-interactive mode — noted honestly, never fabricated; §3): (1) expanded Step 4.0 to close the two root bug classes (deletion holes + claim holes), exhaustive AST/IR visitors, `ForCounted` fixpoint pollution, `slice.len <= INT32_MAX` vs `UINT32_MAX` seam, fail-closed `requires:` codegen, call-site `requires:` guards (preserving per-function modularity), signed `WrapSub`/`Shl`/`Shr`/`&&`/`While`-cond codegen fixes, and a **deletion-soundness adversarial fuzzer**; (2) moved **`ibex3-laser-optin` sync to Step 4.1** right after Step 4.0 as a hard product gate; (3) redesigned the Lean 4 checker as a **local cutpoint assertion-map checker** (`Entry`, loop heads, `If`/`SwitchInt`/`Break` merges, post-call, `Return`) with **Farkas + Chvátal–Gomory integer division + interval/wrap rules**, **fail-closed per-site deletion verdicts** (Lean actually controls which `unchecked` flags ship, growing coverage incrementally instead of all-or-nothing), and **staged delivery** (`Step 4.2` vertical slice first — Lean semantics/checker/soundness theorem + **executable 4th differential arm** on the core slice — BEFORE scaling to `Step 4.3` full corpus & Sunfish post-verify `ir_hash` binding); (4) explicitly banned `native_decide`, added `leanchecker`/`nanoda_bin` `.olean` verification, and resolved the `http_head.lsr` `ensures:` contradiction cleanly.
**Parent:** LLP 0018
**Related:** LLP 0000, LLP 0000.000, LLP 0011, LLP 0011.000, LLP 0013.003, LLP 0014, LLP 0016, LLP 0017, LLP 0017.000, LLP 0017.001, LLP 0018, [NOT-DOING](../rules/NOT-DOING.md). Reviews: Pass 1 ([input](reviews/0018-phase-4-soundness-and-lean-edge2.pass1.panel-input.md), [Astra](reviews/0018-phase-4-soundness-and-lean-edge2.pass1.astra.md), [Fable](reviews/0018-phase-4-soundness-and-lean-edge2.pass1.fable.md), [Opus](reviews/0018-phase-4-soundness-and-lean-edge2.pass1.opus.md), [Neon](reviews/0018-phase-4-soundness-and-lean-edge2.pass1.neon.md)).

## Summary

[observed] Following Phase 3.5 (`3ee07d22`..`96284867`) and the empirical soundness audit in [LLP 0018](0018-post-phase-35-soundness-and-phase-4-reassessment.research.md), Laser v2 has a fast, proven-competitive compiler (`209.9k req/s` Target B, `6/6` blind authoring trials `PROVED` in `< 9 ms`), **Lean 4.36.0** + **`leanchecker` / `lean4lean` / `nanoda_bin`** installed locally (`~/.elan`), and `z3`/`cvc5` absent (and excluded by [NOT-DOING.md](../rules/NOT-DOING.md)). Direct audit + Pass 1 panel inspection uncovered **two systemic verifier/seam bug classes** (active `-O3` check-deletion holes and false `no_trap`/`PROVED` claim holes) that must be closed before writing Lean proofs.

Per 4/4 Pass 1 panel convergence, Phase 4 executes in **four clean, risk-ordered stages**:

1. **Step 4.0 — Verifier Soundness, Seam Closure, & Deletion-Soundness Fuzzer (Mandatory P0 Hotfix):** Close BOTH bug classes structurally (fail-closed `no_trap` computed from IR, exhaustive visitors, sound `ForCounted`/`While` fixpoints, modular call-site `requires:` checking, fail-closed `requires:` C emission, exact `UINT32_MAX` vs `@export_abi` `INT32_MAX` slice contract, signed `WrapSub` + `Shl`/`Shr` + `&&`/`While`-cond fixes, trap-exit `Arena`/`Pool` LSan-clean drops, canonical `.lsri` contract hashing, `farkas.rs` `checked_mul`, AND a **deletion-soundness adversarial fuzzer**).
2. **Step 4.1 — `ibex3-laser-optin` Hard Product Resync (Moved Early!):** Immediately refresh `/home/ccheever/projects/ibex3-laser-optin` (`feat/laser-phase2-optin`) with Phase 3.5 + Step 4.0 hardened artifacts (movable SBO `LaserArena`/`LaserPool`, `param_passing.rs`, trap-safe drops, fail-closed `requires:`) and verify `108/108` `ibex3` tests + zero benchmark regression BEFORE spending proof engineering on Lean.
3. **Step 4.2 — Narrow Mechanized Lean 4 Vertical Slice (`lean/LaserCheck/` — Mathematical Semantics First!):** Define the exact cutpoint assertion-map witness format (`.lsrw v1`: Farkas + Chvátal–Gomory integer division + interval/wrap promotion rules), formalize the **executable relational+concrete semantics** (`Semantics.lean`) and **kernel-reducible cutpoint checker** (`Checker.lean`, structural/fuel recursion, **0 `sorry`, 0 `axiom`, `native_decide` banned**), prove **`Theorem farkas_cg_sound`** and **`Theorem checkModule_sound`** (module-level with explicit call contracts!), verify `.olean` with `leanchecker`/`nanoda_bin`, run `Semantics.lean` as a **4th differential arm** against Pilot + `-O0` C + `-O3` C, AND wire **fail-closed per-site deletion verdicts** (Lean sets the `unchecked` flags that `emit.rs` actually ships!) on a focused vertical slice (`slab_scan`, wrapping-counter loops, slices, `if`/`else`, calls, `requires`/`ensures`)!
4. **Step 4.3 — Incremental Corpus Expansion, Sunfish Post-Verify Binding, & Adversarial Suite:** Expand the Lean-certified fragment step-by-step across `std/fmt_bytes.lsr`, `std/sha256.lsr`, `examples/http_head.lsr`, and Target B (`http1_parse`, `webhook_json`, `conn_machine`) + dedicated non-defensive inductive loop benchmarks, publishing an honest **Lean-certified deletion coverage curve** (`K / N` deletions Lean-certified; any uncertified site fails closed to a runtime check and throughput is re-measured!), binding Sunfish `.o` traces to `post_verify_ir_hash = BLAKE3(CheckIr(pre_ir, lean_unchecked_mask))`, and proving 100% rejection on adversarial witness mutations.

---

## 1. Architectural Contracts & Resolved Pass 1 Design Decisions

### 1.1 Step 4.0 — Closing Both Verifier Bug Classes & Compiler Seams Structurally

Rather than patching isolated bugs, Step 4.0 closes the two root bug classes (`Opus #3`, `Fable #3`, `Neon #2`) plus every concrete seam hole:

1. **Structural Class A Closure (Deletion-Soundness Invariants):**
   - **Sound `ForCounted` & `While` fixpoints (`verify_t1.rs`):** NEVER assume unproved user `invariants` inside either `ForCounted`'s or `While`'s widening fixpoint! Run the widening fixpoint purely from entry + loop body + guard; check entry (`LoopEntry`) and back-edge preservation (`LoopPreservation`) on a dry clone using ONLY entry-validated invariants; assume an invariant in the final check-deletion pass ONLY if BOTH entry AND preservation succeeded! Gate `certified_bounds_eliminated` on zero `bounds_check` AND zero `LoopEntry`/`LoopPreservation` residuals.
   - **Modular call-site `requires:` checking (`Opus #5`, `Astra #1`):**
     - Every callee unconditionally assumes its own `requires:` (keeping per-function locality intact!).
     - Every `@export_abi` / `pub` entry point ALWAYS emits its runtime `requires:` entry guards.
     - Every internal `IrStmt::Call` / cross-module `__modcall_*` checks the callee's `requires:[args/params]` as a **local call-site obligation** (`verify_t1` + `ModuleInterface` carrying canonical `requires`/`ensures`); if unproved at that call site, `emit.rs` emits `if (!(req[args/params])) return LASER_TRAP_CONTRACT;` **at that call site** (and marks the call site non-`no_trap`), keeping callee codegen 100% caller-independent!
   - **Fail-closed `requires:` C emission & complete `.lsri` hashing (`Neon #2`):** Replace partial `emit_pure_expr` (which returned `None` and silently dropped guards!) with a total, pointer-param-aware contract emitter (compile error `LSR3001` if any `requires:` expression cannot be emitted in C11 — never silently omit a guard!). Hash full canonical `requires:` and `ensures:` expressions into `.lsri` (`SunfishCache::compute_lsri_bytes`) and make `hash_stmt_canonical` span-free and complete for every `IrStmt` variant (no `Debug` fallback!).
   - **Consistent `slice.len` bound (`Neon #2`):** Enforce `if (l_i.len > (uint32_t)INT32_MAX) return LASER_TRAP_CONTRACT;` on `@export_abi` slice params under `force_all_checks` AND in `-O3` whenever `verify_t1` relied on `len <= INT32_MAX` (OR better: seed slice parameters with exact `0 <= len <= u32::MAX` unless bounded by `requires:`, keeping `INT32_MAX` strictly for `Arena`/`Pool` whose `rt_h.rs` constructors already enforce `<= INT32_MAX`! Check all existing targets during Step 4.0: `i < s.len` already gives `i <= u32::MAX - 1`, so `i + 1 <= u32::MAX` holds without any artificial `INT32_MAX` cap!).
   - **Exact signed `WrapSub`, `Shl`/`Shr`, and short-circuit/while-cond codegen (`Neon #2`, `Neon Fork 4`):**
     - Fix `domain_ops.rs:443,459` so `WrapSub` (`a -% b`) only promotes to `a - b` when `MIN_T <= a - b <= MAX_T` (for unsigned `T`, `b <= a`; for signed `T`, both bounds proved!).
     - Lower `Shl`/`Shr` with explicit shift-width masking (`& (bitwidth - 1)`, unsigned shift for logical `>>`) matching Pilot (`eval_pure.rs:64–65`) so C11 shift UB is impossible!
     - Fix `emit_expr.rs` short-circuit `&&`/`||` so `rhs` checked-arith temporaries evaluate **only inside the short-circuited branch** (never eagerly before `&&`/`||`), and fix `emit.rs` `While` condition lowering (`while (1) { <cond_stmts>; if (!cond) break; ... }`) so checked-arith in `while` conditions evaluates on every iteration!
   - **Trap-safe `Arena`/`Pool` cleanup:** Zero-initialize `LaserArena` (`data = NULL; len = 0u; cap = 0u; desc.drop_fn = NULL;`) and `LaserPool` (`heap_block = NULL; len = 0u; bump_next = 0u; desc.drop_fn = NULL;`) at function entry, and route local trap exits in functions holding live `AffineRaii` locals through a shared `_laser_trap:` cleanup epilogue (zero overhead on `0`-trap certified functions!). Add an ASan/LSan leak-freedom test on heap-spilled trapping `Arena` + `Pool`.

2. **Structural Class B Closure (Fail-Closed Claims & Exhaustive Visitors):**
   - **Compute `certified_no_trap` from the post-verify IR, NEVER from `residuals.is_empty()` (`Opus #3`):** Walk the verified function IR exhaustively (zero `_ => {}` wildcard arms in `check_pure_expr`, `exec_stmts_flow`, and `collect_fn_effects`!). A function is `certified_no_trap` **if and only if** ZERO trap-capable IR nodes remain unchecked (including `SliceLoad/Store/Tail/Take/EqAt/ReadLe`, `V128LoadU`, `ArenaGet/Set`, `PoolGet/Update`, checked `Add/Sub/Mul/Div/Rem`, signed `Unary::Neg`, unchecked call-site `requires:`, non-`no_trap` callees, and `fail`/loop-invariant residuals!).
   - **Visit `PureExpr::Cast` & check `UnaryOp::Neg` (`i32`/`i64` `> INT_MIN`):** Add `unchecked: bool` on `PureExpr::Unary`; emit `arith_overflow` residual when `INT_MIN` negation is not ruled out.
   - **Honest per-clause contract verdicts (`ensures:` & `decreases:`):**
     - Report every `ensures:` and `decreases:` clause explicitly as `Proved | Unproved | Unsupported` — NEVER mark a function `PROVED` if any `ensures:` or `decreases:` clause is `Unproved` or `Unsupported`!
     - Support constructor-local `RecordLit`/`SumLit` unfolding into `WhenIs` at `Return` + multi-variable linear loop invariants checked via Farkas/CG (`Neon #3`), and update `examples/http_head.lsr` (resetting `path_len = 0` when `stage == 0` and stating `path_off + path_len <= pos` in its loop invariant) so `examples/http_head.lsr`'s real anti-malleability postcondition is genuinely proved (zero contradiction between Step 4.0 and the acceptance corpus!).
     - For `while` loops with explicit `decreases: m`, prove `m >= 0` on entry and `m_after <= m_before - 1` across the body (note: `decreases` proves termination of that loop; if `facets: fuel` is used instead, termination is explicitly NOT claimed by the Edge-2 safety theorem — `Astra #1`).
   - **Checked-only `farkas.rs`:** Replace `saturating_mul` with `checked_mul`.

3. **Deletion-Soundness Adversarial Fuzzer (`Opus #3`, `Fable #3`):**
   - Extend `crates/laser-sunfish/tests/edge3_matrix.rs` (or a sibling `verify_soundness_fuzz.rs`) with an adversarial verifier-soundness fuzzer generating contracted functions with **intentionally broken/tricky** `while`/`for` invariants, callers violating private `requires:`, `INT_MIN` negation, checked arithmetic inside `Cast`, signed `WrapSub`, and `&&`/`||` guards.
   - **Deletion-soundness oracle:** Emit an instrumented arm where every site marked `unchecked = true` by `verify_t1` executes a distinct trap check returning `LASER_TRAP_UNSOUND_DELETION (99u)` if violated on valid inputs (satisfying `@export_abi` entry `requires:`). Assert **0 `LASER_TRAP_UNSOUND_DELETION` hits** across all generated cases — mechanically catching future Class A bugs even outside Lean's current coverage!

---

### 1.2 Step 4.1 — Early `ibex3-laser-optin` Hard Product Resync (`Opus Fork 3`, `Fable #4`, `Astra Fork 3`, `Neon Fork 3`)

4 / 4 panel seats unanimously recommended moving `ibex3-laser-optin` resync **immediately after Step 4.0** (before investing in Lean):
- Regenerate A0/A1/A2/A3 generated C/headers/Rust wrappers in `/home/ccheever/projects/ibex3-laser-optin` (`feat/laser-phase2-optin`) using the Step 4.0 hardened `laser` binary (incorporating Phase 3.5's `param_passing.rs` + movable SBO `LaserArena`/`LaserPool` + Step 4.0's fail-closed `requires:` & trap-safe drops).
- Run `cargo test` both with and without Laser features (`108/108` tests passing) + verify A2/A3 performance budgets hold (`<= 1.0×` Rust / C).
- Keep the branch local (never push to `expo/ibex3` without human confirmation).

---

### 1.3 Step 4.2 — Narrow Mechanized Lean 4 Vertical Slice: Local Cutpoint Assertion-Map Checker + Executable 4th Arm (`Opus #1/#2/#4`, `Fable #1/#2`, `Astra #1/#2/#3`, `Neon #1/#4/#5`)

Per unanimous 4/4 convergence, **do NOT build a monolithic witness producer before the Lean checker**, and **do NOT build a general VCGen inside Lean**:

1. **Architecture — Result-Certified Cutpoint Assertion-Map Checker (Besson/Jensen/Pichardie & Necula style):**
   - Instead of only loop-head invariants (which cause $O(2^k)$ path blowup across `If`/`SwitchInt`/`Break` merges!), `.lsrw v1` supplies a **minimal/sliced conjunction of linear inequalities at every CFG cutpoint**: function entry, every loop head (`ForCounted`/`While`), every merge point (`If` join, `SwitchInt` join, loop exit with `Break`s), post-`Call`, and `Return`.
   - Lean's checker walks each basic straight-line segment linearly ($O(|\text{AST}|)$, zero Octagon closure, zero widening, zero exponential branching!), checking each local obligation `(local_hyps => goal)` via a **small, extensible, machine-checked certificate language (`ProofCert`)**:
     - **`FarkasCG (mults : List (Nat × Nat)) (div : Nat)`:** Positive-integer linear combination `acc = sum(m_i * h_i)` followed by optional **Chvátal–Gomory integer division** (`div > 0`, `acc == div * goal.coeffs`, `Int.ediv rhs_sum div <= goal.rhs`) — **4/4 seats converged on this** as mandatory to replay `octagon.rs`'s integer tightening!
     - **`WrapPromote (ty : ScalarTy) (lo_cert hi_cert : ProofCert)`:** Unified exact two's-complement lemma `wrapTy ty z = z` whenever `MIN_T <= z <= MAX_T` (handling unsigned AND signed `WrapAdd`/`WrapSub` + integer `Cast` uniformly — closing `Astra Fork 4`, `Neon Fork 4`, `Fable Fork 4`!).
     - **`IntervalMul` / `RangeAbstract`:** Sound interval-endpoint multiplication rule for bounded non-linear ops (`a * b` / `a *% b`) + conservative type-range abstraction for opaque ops (`Float`, bitwise `&`/`|`/`^`/`~`, array loads, untracked `FieldGet`) so `Semantics.lean` stays small (`< 1,500` LOC total, `< 500` LOC per file) with **0 `sorry`** (`Neon #4`, `Astra #2`, `Fable Fork 4`).

2. **Module-Level Soundness Theorem & Explicit Scope (`Astra #1`):**
   - Define `checkModule (mod : ModIr) (w : ModWitness) : Bool` over a bound acyclic function table (local + imported `.lsri` contract signatures with explicit `inout`/return effects and `requires`/`ensures` contracts).
   - Prove **`Theorem checkModule_sound`** (0 `sorry`, 0 custom axioms — `#print axioms checkModule_sound` contains ONLY standard Lean core axioms `propext`/`Quot.sound` or none):
     > For every acyclic module environment whose imported contracts hold, if `checkModule mod w = true`, then for every function `f` in `mod` called from any state satisfying parameter type bounds, container length invariants, and `f.requires`:
     > 1. **Check-deletion safety:** Executing `f.body` NEVER triggers a trap at any IR site whose `unchecked` flag was approved by `checkModule` (and never violates any proved internal callee `requires:`);
     > 2. **Partial-correctness postconditions:** Every normal `Return` satisfies every Lean-certified `f.ensures` clause.
     > *(Explicit boundary: termination is guaranteed ONLY for `ForCounted` and `While` loops with a Lean-checked `decreases:` certificate; `facets: fuel` loops prove partial safety, not termination.)*

3. **Fail-Closed Per-Site Deletion Verdicts (`Opus #1`, `Fable #2`, `Astra #2`):**
   - `laser-lean-check` is NOT a disconnected audit flag! When Lean verification is enabled (`--lean`, becoming the certified default as coverage grows), **the Lean checker's per-site verdict mask directly controls which `unchecked = true` flags `laser-emit-c` ships!**
   - Any check site rejected or outside Lean's current fragment **fails closed (`unchecked = false` -> keeps its runtime C11 guard)** — so Edge 2's TCB claim is 100% honest at every step of the coverage curve!

4. **Executable `Semantics.lean` as a 4th Differential Arm (`Opus #4`):**
   - Keep `evalStmt` fuel-indexed and executable on the deterministic core fragment (`Scalar`, `Slice`, `FixedArray`, `If`, `ForCounted`, `While`, `Break`, `Continue`, `Call`, `Return`, exact `wrapTy` + checked ops), and run it as a **4th differential arm (`Lean Semantics == Pilot == ASan/UBSan -O0 == Native -O3`)** inside Cargo tests — mechanically testing BOTH the Rust `TypedIR → CheckIr` serializer AND `Semantics.lean` fidelity!
   - *(Note: for opaque/non-deterministic operations added in Step 4.3 like `Float` or bitwise ops, concrete execution runs on the deterministic core while the soundness theorem holds over the relational refinement `evalConcrete ⊆ evalRel`.)*

5. **Dual Assurance Model — Compiled Native Binary + Strict Zero-Axiom Kernel Replay (`Opus Fork 2`, `Fable Fork 2`, `Astra Fork 2`, `Neon #5`):**
   - **Dev / Sunfish fast path:** Compile `laser-lean-check` via `lake build` (`< 20 ms` target per module).
   - **Independent `.olean` verification in CI:** Run the locally installed **`leanchecker` / `nanoda_bin`** on `LaserCheck`'s compiled `.olean` artifacts so Lean's elaborator is out of the TCB for `checkModule_sound`!
   - **Strict `--kernel-replay` CI mode (`native_decide` EXPLICITLY BANNED!):** Write `Checker.lean`'s core using kernel-reducible structural/fuel recursion over `List` (no `partial`, no well-founded recursion, no `Array` mutation in the reduced core) so `by decide` / `rfl` terminates inside Lean's kernel on representative modules with `#print axioms` confirming zero `Lean.ofReduceBool`!

6. **Step 4.2 Vertical Slice Exit Gate (Strict Scope & Stop Rule):**
   - Deliver the complete end-to-end vertical slice FIRST on:
     1. `examples/slab_scan.lsr` (`ForCounted`, `SlabView`, `Slice`, `requires:`, `ensures:`),
     2. A wrapping-counter slice loop (`while i < s.len { ... i = i +% 1 }`),
     3. An internal callee with `requires:` + `ensures:` (proving modular interprocedural contract checking!),
     4. An integer-tightened Octagon benchmark (proving Chvátal–Gomory division works end-to-end!).
   - **Stop/budget rule (`Fable #2`):** If Step 4.2's vertical slice cannot reach `0 sorry` + passing 4th-arm parity + `leanchecker` green within a clean, bounded implementation budget (`<= 1,500` LOC Lean across files `< 500` LOC), pause and report exact blockers before expanding to Step 4.3.

---

### 1.4 Step 4.3 — Incremental Corpus Expansion, Sunfish Post-Verify Binding, & Adversarial Suite

Once Step 4.2's vertical slice is proven end-to-end, expand the Lean-certified fragment and proof-producing constraint-graph certificate extractor (`farkas.rs` upgraded from 3-hyp brute-force to shortest-path / Gaussian-elimination CG certificate extraction over cutpoint contexts) across the full corpus:

1. **Incremental Coverage Curve (No Fake 100% Cliff — `Opus #1`, `Fable #2`):**
   - Expand `CheckIr` / `Checker.lean` to cover `SwitchInt`, `Break`/`Continue`, `SliceTail`/`SliceTake`/`SliceEqAt`/`SliceReadLe`, `FixedArray`/`FixedAsSlice`, `Arena`, `RomRef`, `ByteStr`, cross-module `__modcall_*`, constructor-local `RecordLit`/`SumLit`/`WhenIs`, and relational range-abstraction for `Float`/bitwise ops.
   - Publish the exact **Lean-certified check-deletion coverage** across `examples/{slab_scan,http_head}`, `std/{fmt_bytes,sha256}`, Target B (`http1_parse`, `webhook_json`, `conn_machine`), AND dedicated **non-defensive inductive loop benchmarks** (loops without redundant inner `if idx < buf.len` guards — `Neon #5`!). Target `>= 95%` (aiming for `158/158` on Target B) with every uncertified site failing closed to a runtime check and Target B throughput re-measured (`>= 200k req/s`).
2. **Cryptographic Sunfish Post-Verify Binding (`Neon #2`):**
   - Bind Sunfish `.o` traces (`v5`) to `post_verify_ir_hash = BLAKE3(CheckIr(pre_ir, lean_unchecked_mask))` (not `pre_ir_hash`!).
   - On a warm `.o` cache hit with `--lean`: apply the cached witness's `lean_unchecked_mask` to freshly elaborated `pre_ir`, assert `BLAKE3(CheckIr) == trace.post_verify_ir_hash`, AND replay `laser-lean-check` on that exact `CheckIr`! A stale/tampered `.o` or witness fails closed!
3. **Adversarial Mutation Suite (8/8 Mandatory Rejections):**
   - Assert `laser-lean-check` rejects: (1) perturbed Farkas multiplier, (2) invalid CG divisor, (3) weakened cutpoint/loop invariant, (4) forged `unchecked = true` on unproved site, (5) forged signed `WrapSub` promotion without proving both bounds, (6) forged callee `requires:` omission, (7) tampered `post_verify_ir_hash` / `spec_hash`, (8) false `ensures:` clause.

---

## 2. Execution Sequence & Hard Exit Gates

| Gate | Deliverable | Hard Exit Criteria |
|---|---|---|
| **Step 4.0** | Soundness Closure & Deletion-Soundness Fuzzer | Both bug classes closed (exhaustive visitors, IR-derived `no_trap`, sound `ForCounted`/`While` fixpoints, modular call-site `requires:`, fail-closed `requires:` C emission, canonical `.lsri` contracts + span-free `hash_stmt_canonical`, consistent `slice.len` bounds, signed `WrapSub`/`Shl`/`Shr`/`&&`/`While`-cond fixes, LSan-clean trap drops, `farkas.rs` `checked_mul`, `http_head.lsr` `ensures:` proved); **0 `LASER_TRAP_UNSOUND_DELETION`** on adversarial verifier-soundness fuzzer; workspace + A0–A3 + Target B green. |
| **Step 4.1** | `ibex3-laser-optin` Hard Product Resync | Regenerated A0/A1/A2/A3 artifacts on `feat/laser-phase2-optin` pass `108/108` `ibex3` tests (with & without Laser features) with zero performance regression. |
| **Step 4.2** | Lean 4.36.0 Vertical Slice (`lean/LaserCheck/`) | Cutpoint assertion-map `.lsrw v1` + `FarkasCG`/`WrapPromote` + `checkModule_sound` (`0 sorry`, `0` custom axioms, `native_decide` banned); `leanchecker`/`nanoda_bin` green on `.olean`; **4th differential arm** (`Semantics.lean == Pilot == -O0 == -O3`) green; Lean verdicts control emitted `unchecked` flags on the 4 vertical-slice benchmarks; `--kernel-replay` (`by decide`) green on `slab_scan`. |
| **Step 4.3** | Full Corpus Expansion, Sunfish `v5` Binding, & Adversarial Suite | Shortest-path CG extractor + full corpus coverage curve published across `examples/`, `std/{fmt_bytes,sha256}`, Target B (`>= 200k req/s` under fail-closed Lean verdicts), and non-defensive inductive loop benchmarks; warm Sunfish `v5` post-verify replay verified; `8/8` adversarial witness mutations rejected; `npm run check` green. |

---

## 3. Panel Review History & Dispositions (2026-12-11)

### 3.1 Pass 1 Dispositions (`Astra: Needs revision 90`, `Fable: Needs revision 80`, `Opus: Needs revision 76`, `Neon: Needs revision 90`; `Grok` timed out in non-interactive CLI mode — recorded as absent, never fabricated)

| # | Pass 1 Finding | Seats | Resolution Applied (Revised Draft) |
|---|---|---|---|
| **1** | **Pure rational Farkas cannot replay `octagon.rs` integer tightening (`2x <= 2k+1 => x <= k`) or multi-step/nonlinear bounds.** | **4 / 4** (Fable #1, Opus #2, Astra #2, Neon #1) | **Fixed (§1.3):** Extended v1 certificate language with `FarkasCG` (Chvátal–Gomory integer division), `WrapPromote` (unified `MIN_T <= z <= MAX_T`), `IntervalMul`, and `RangeAbstract`; upgraded extractor in Step 4.3 from 3-hyp brute-force to shortest-path CG extraction. |
| **2** | **Replace general VCGen / loop-head-only witnesses with a local cutpoint assertion-map checker (loop heads + `If`/`SwitchInt`/`Break` merges + post-call + `Return`), staged via a narrow vertical slice BEFORE full corpus.** | **4 / 4** (Opus #1/#2, Astra #3, Fable #2, Neon #1/#4) | **Fixed (§1.3, §2):** Cutpoint assertion-map checker (`O(|AST|)`, zero closure in Lean), staged as Step 4.2 narrow vertical slice (mathematical semantics + soundness theorem first!) followed by Step 4.3 incremental corpus expansion with published coverage curve and explicit stop rule. |
| **3** | **Lean verdicts must fail closed and actually control emitted `unchecked` flags (not a disconnected report flag); module-level theorem with modular call-site `requires:` checking.** | **3 / 4** (Opus #1/#5, Astra #1, Fable #2) | **Fixed (§1.1, §1.3):** Call-site `requires:` checks preserve per-function modularity; Lean per-site verdict mask directly sets `unchecked` flags for `emit.rs` (uncertified sites fail closed to runtime checks); `checkModule_sound` proved over a bound module contract environment with explicit partial-correctness vs. termination boundary. |
| **4** | **Close the two root verifier bug classes + seam holes in Step 4.0 and add a deletion-soundness adversarial fuzzer.** | **3 / 4** (Opus #3, Fable #3, Neon #2) | **Fixed (§1.1):** Exhaustive visitors, IR-derived `no_trap`, `ForCounted` + `While` fixpoints fixed, fail-closed `requires:` C emission, `.lsri` full contract hashing + span-free `hash_stmt_canonical`, `slice.len` bound consistency, signed `WrapSub`/`Shl`/`Shr`/`&&`/`While`-cond fixes, Sunfish `v5` `post_verify_ir_hash` binding, and a `LASER_TRAP_UNSOUND_DELETION` adversarial fuzzer. |
| **5** | **Move `ibex3-laser-optin` resync immediately after Step 4.0 (hard gate), ban `native_decide`, run `leanchecker`/`nanoda_bin`, run `Semantics.lean` as a 4th differential arm, and resolve `http_head.lsr` `ensures:` contradiction.** | **4 / 4** (Opus #4/Fork 2/3, Fable #4/Fork 2/3, Astra Fork 2/3, Neon #3/#5/Fork 2/3) | **Fixed (§1.2, §1.3, §1.4):** Moved `ibex3` resync to Step 4.1; banned `native_decide` (structural/fuel core for `by decide` + `leanchecker`/`nanoda_bin` on `.olean`); added 4th-arm differential testing of `Semantics.lean`; specified `RecordLit`/`SumLit` unfolding + `http_head.lsr` invariant update so `ensures:` is genuinely proved. |
