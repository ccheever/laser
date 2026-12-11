# Blind Panel Review — Opus Seat (Pass 1)

**Document reviewed:** [LLP 0019](../0019-post-phase-4-empirical-reassessment-and-phase-5-options.research.md) & [LLP 0019.000](../0019.000-phase-5-big-step-soundness-real-consumer-and-edge3.rfc.md)
**Seat:** Opus (`claude-opus-4-6`, `--effort max`, `claude -p`)
**Date:** 2026-12-11
**Input artifact:** [`0019-phase-5-plan.pass1.panel-input.md`](0019-phase-5-plan.pass1.panel-input.md)

---

I've now read all the critical code: `Soundness.lean`, `Semantics.lean`, `Checker.lean`, `Syntax.lean`, `NOT-DOING.md`, `emit.rs`, `rt_h.rs`, the witness generation in `witness.rs`, and verified the sibling repo structures. Here is my review.

---

# Blind Panel Review — LLP 0019 & LLP 0019.000

## Fundamental Issues

### 1. The big-step theorem's call/ensures transfer requires a mutual induction the RFC calls a "corollary"

The RFC (§1.1 point 3) describes `checkModuleMask_bigstep_sound` as a "corollary" of `checkStmts_eval_sound`. It is not. The two must be proved together as a mutual induction.

**Why fundamental:** `checkStmts_eval_sound` takes `callees : List (FnIr × List Nat)` as given, but `evalStmts` looks up functions from `fns : List FnIr` — a different list with a different type. The `.call` case in the proof needs: "for every `(cf, certEnsIdxs)` in `callees`, executing `cf.body` under any valid precondition never traps at approved sites, and every return satisfies every `ensures[i]` for `i ∈ certEnsIdxs`." This is precisely the module-level theorem applied to already-certified functions — it's the inductive hypothesis of the bottom-up walk in `checkModuleMaskAux`, not a consequence of the statement-level theorem. Treating it as a corollary risks underestimating the proof's real structure and discovering mid-proof that the induction scheme needs redesign.

**What I'd do:** State the proof plan as two mutually dependent theorems: a statement-level `checkStmts_eval_sound` parameterized by a "callee soundness" hypothesis, and a module-level `checkModuleMaskAux_sound` that builds this hypothesis bottom-up. Sketch the precise type of the callee hypothesis before writing any Lean.

### 2. `forCounted` back-edge soundness depends on loop-variable immutability — unstated in the RFC

The checker models the `forCounted` back-edge by applying `shiftVarInIneq iv 1` to the body's postHyps (`Checker.lean:374`). The semantics (`Semantics.lean:190`) ignores whatever the body did to `iv` and re-assigns `iv := wrapTy ivTy (sv + 1)` from the mathematical iteration counter. The proof can connect these only if the body did not modify `iv` (so `ρ_body_end iv = ρ_entry iv`, making the shift correct). No immutability invariant for `iv` appears in `Syntax.lean`, the checker, or the proposed theorem signature.

**Why fundamental:** If the body CAN assign to `iv`, then `shiftVarInIneq` produces hypotheses about a value (`ρ_body_end iv + 1`) that differs from the actual next `iv` (`wrapTy ivTy (sv + 1)`). The wrapping cases are saved by contradiction (I verified this — when `sv + 1 > maxVal`, the shifted hyps conflict with `varRangeHyps` and the proof goes through vacuously). But the non-wrapping, body-modified-`iv` case is a genuine gap: the proof would assert `hypsHold ρ' headInv` where `ρ'` has the wrong `iv` value. This isn't unsound (the checker would likely fail closed in practice), but it means `checkStmts_eval_sound` cannot be stated without an additional well-formedness hypothesis, and the RFC doesn't mention one.

**What I'd do:** Add a well-formedness predicate `bodyDoesNotAssign iv body` as a hypothesis to the `forCounted` case, or prove it as a lemma from the Rust-side IR's lowering invariants. Acknowledge this in the RFC so it doesn't become a mid-proof surprise.

### 3. Phase 5 is scoped as four phases packed into one

Steps 5.0 (big-step Lean theorem), 5.1 (ibex3 graduation + Clang 23 gate), 5.2 (wasm32 target + non-ibex3 consumer), and 5.3 (Core-C lift-back validator) are each independently substantial. Big-step induction proofs over real checkers routinely take longer than expected. If 5.0 slips, it blocks 5.1 (which depends on `--lean` certification), and the phase has no "done" state short of completing all four.

**Why fundamental:** Phases 0–4 each had a clear single theme (syntax, verification, Lean certification, etc.). Phase 5 combines formal methods, production shipping, a new platform, and a new validation tool. The plan lacks a clear priority ordering for the case where only 2 of 4 steps ship. The RFC asks the panel "is this too broad?" — yes, it is.

**What I'd do:** Split into Phase 5 (5.0 + 5.1: close the formal gap and graduate ibex3) and Phase 6 (5.2 + 5.3: new consumer + Edge-3). The formal closure and ibex3 graduation are tightly coupled and high-value. The consumer port and lift-back validator are independent bets that shouldn't block ibex3.

### 4. Step 5.3 (Core-C lift-back validator) is dominated by differential testing extended with wasm32

The RFC proposes ~1–2k LOC of custom Rust that parses emitted C11 and checks structural equivalence against `CheckIr`. But Step 5.2 already adds `wasm32` as a fourth differential arm (`Native -O3 == ASan -O0 == Pilot == Wasm32`). A codegen bug in `laser-emit-c` that produces wrong C11 will almost certainly produce a *different* wrong answer on at least one of four independent execution paths. The lift-back validator catches only structural divergences in the emitted text, not semantic bugs in `laser_rt.h` or in Clang's compilation of the emitted C11.

**Why fundamental:** The lift-back validator adds ~1–2k LOC of trusted parsing code (itself a new TCB edge), catches a strict subset of what 4-arm differential testing catches, and costs a full step of implementation. The 400+ adversarial fuzz executions + `edge3_matrix` + `LASER_TRAP_UNSOUND_DELETION` already exist. The marginal value is low relative to the cost.

**What I'd do:** Replace 5.3 with an explicit 4-arm differential gate (Native + ASan + Pilot + Wasm32 parity on all Tier-1 modules), which falls out of 5.2 for free. If a specific class of codegen bug is later found that evades 4-arm testing, revisit.

---

## Answers to Open Questions (§3)

**Q1 — Ordering & Scope:** The sequence [5.0 → 5.1 → 5.2 → 5.3] is correctly ordered within each pair, but the phase is too broad. Split into two phases: (5.0 + 5.1) and (5.2 + 5.3). Within the first phase, 5.0 must come first — the big-step theorem is the highest-value single deliverable because it closes the one honest critique of Phase 4.

**Q2 — Big-Step Soundness Pitfalls:** Two real ones beyond what the RFC names:
1. **`forCounted` loop-variable immutability** (Issue #2 above). The body can assign to `iv` in the current IR grammar, breaking the `shiftVarInIneq` model. Needs an explicit well-formedness hypothesis.
2. **`call` requires/ensures transfer** (Issue #1 above). The module-level and statement-level theorems are mutually dependent, not a corollary relationship. The `opaque` semantics concern the RFC already flags is real but manageable: `applyAssignHyps` only assumes `varRangeHyps` for opaque RHS (the `none` branch of `linearizeWithWrap`), and `wrapTy_inBounds` guarantees `minVal` is in range, so the deterministic `minVal` choice is sound. The relational generalization (quantifying over all in-range values) would strengthen the theorem but isn't required for correctness.

**Q3 — Real Consumer Choice:** `exact-svg-filter` is the right first target. It's the smallest (553 LOC), zero-dependency, needs `wasm32` (testing the platform story), and exercises flat binary wire encode/decode (a different shape from ibex3's dispatch/codec workloads). `snapback6-wire` is tempting but `#![forbid(unsafe_code)]` on `snapback6` core crates (confirmed by grep — at least 10 crates enforce it) means FFI boundary design becomes a project in itself. `exact-num` at 2,190 LOC is too large for a first port.

**Q4 — Edge-3 Lift-Back vs. Alternatives:** The lift-back validator is dominated by 4-arm differential testing extended with wasm32 (see Issue #4). The 3-arm suite is already strong; adding wasm32 as a 4th arm from Step 5.2 catches strictly more bugs (semantic, not just structural) at zero additional implementation cost beyond the wasm32 target itself. Defer the lift-back unless a specific bug class is found that evades 4-arm testing.

**Q5 — Clang 23 `preserve_none` on A3:** The RFC correctly identifies the tension. A3 (`dispatch_arith_laser.h`) currently uses `static LASER_ALWAYS_INLINE` to inline into `dispatch.c`'s computed-goto loop. `musttail call preserve_nonecc` is designed for direct tail calls between separately-compiled handler functions — it is irrelevant when the handler inlines into the caller. The gate would only be meaningful if `dispatch.c` itself converted from computed-goto to tail-call threaded dispatch, which is a different (larger) design change. I'd keep the Clang 23 gate but test what actually matters for A3: verify that the inlined code has zero callee-saved spills and that the computed-goto jump table is intact. `preserve_none` testing makes sense for a future phase where dispatch.c adopts tail-call threading.

---

## Verdict

**Ready with minor fixes.** Confidence: **72**.

The empirical claims in LLP 0019 check out against the code. The strategic direction (Track 4 hybrid) is sound. The main fixes needed: (1) acknowledge the mutual-induction structure of the big-step proof rather than calling it a corollary, (2) state the `forCounted` well-formedness hypothesis explicitly, (3) split Phase 5 into two phases to avoid a scope that has no meaningful intermediate "done" state, and (4) replace the Core-C lift-back with 4-arm differential testing extended by wasm32.
