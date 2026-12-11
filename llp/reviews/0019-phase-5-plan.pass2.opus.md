# Blind Panel Review — Opus Seat (Pass 2)

**Document reviewed:** [LLP 0019](../0019-post-phase-4-empirical-reassessment-and-phase-5-options.research.md) & [LLP 0019.000](../0019.000-phase-5-big-step-soundness-real-consumer-and-edge3.rfc.md) (Revised Pass 2 Draft)
**Seat:** Opus (`claude-opus-4-6`, `--effort max`, `claude -p`)
**Date:** 2026-12-11
**Input artifact:** [`0019-phase-5-plan.pass2.panel-input.md`](0019-phase-5-plan.pass2.panel-input.md)

---

I've verified the key claims directly against code. All ten reported bugs and gaps are confirmed. Here is my review.

---

# Pass 2 Blind Review — LLP 0019.000 (Revised Phase 5 RFC)

## Verification of Empirical Claims

Every code-level claim I checked holds:

- **`Soundness.lean` conjunction, not big-step:** Confirmed. The top-level theorem is `checkFnMask_fail_closed` (line 700), which proves the fail-closed empty-mask property — no `evalStmts` induction exists anywhere in the file.
- **`Semantics.lean` opaque determinism:** Confirmed. `CExpr.opaque ty => .ok ty.minVal` (line 43), `Cond.opaque => some (.inr false)` (line 92).
- **`shl`/`shr` hardcoded 63:** Confirmed (lines 86–87); should be `ty.bitWidth - 1`.
- **`call` semantics (5 sub-bugs):** All confirmed at lines 207–227: collapsed arg-trap SiteIds, no `havocVars` execution, no `lenParams` binding, `.brk`/`.cont` silently mapped to `.next`, `dst` written unconditionally on `.ret none`.
- **`emit_contract_expr` unguarded signed ops:** Confirmed (lines 545–569): bare `+`, `-`, `*`, `/`, `<<`, `>>` on potentially adversarial C-caller inputs.
- **`rt_h.rs:275` pointer-addition wrap:** Confirmed: `sa + a_bytes <= sb` can wrap on near-`UINTPTR_MAX` pointers.
- **`witness.rs` `Match` arm bodies dropped:** Confirmed (lines 1096–1102): inner `ser_stmts_with_breaks` results are assigned to `_` and never added to `out`.
- **`witness.rs` `ArenaPush` as no-op:** Confirmed (line 1154): falls into the catch-all empty branch, so Lean never sees a length mutation.
- **`Checker.lean` `substIneq` leaks non-param vars:** Confirmed (line 296): non-param `(v, k)` is passed through to `accTerms`.
- **`Checker.lean` `calleePost` after `havocVars`:** Confirmed (line 416): `ensHyps` substituted from pre-call args are appended to `havocked` state, conflating pre- and post-call values.
- **`forCounted` no well-formedness guard:** Confirmed (lines 367–382): no check that body doesn't assign `iv` or `endE` vars. And `Semantics.lean:190` uses `sv + 1` without `wrapTy`, so overflow is possible if `endE > ivTy.maxVal`.
- **`sliceTail`/`sliceTake` no self-alias guard:** Confirmed (lines 322–350): when `dstLen == srcLen`, the emitted equality `dstLen = srcLen - off` constrains `off`, not `dstLen`.

The empirical work in LLP 0019 is honest and thoroughly code-verified.

---

## Assessment of Revised Design

The Pass 1 response is strong. All four unanimous cuts (C11 lift-back parser, `preserve_none`/`musttail` A3 gate, `exact-svg-filter` port, vacuous deterministic-opaque proof) are correctly executed. The two-pillar + bounded-spike structure is well-motivated. The honest TCB boundary statement ("big-step safety over `CheckIr`, with `TypedIR → CheckIr` explicitly in the TCB") is a major improvement over the original overclaim. Oracle-indexed semantics and intrinsic `SiteId`s are the right architectural choices.

---

## Remaining Structural Concerns (2 findings, most serious first)

### 1. The big-step proof (Stage 5.0d) lacks a checkpoint, complexity estimate, or contingency

The proposed `checkStmts_eval_sound` is a mutual induction over all `CStmt` cases × `CalleeSound` × oracle threading × `envWellTyped` preservation — far larger than anything in the current 741-LOC `Soundness.lean`. A realistic estimate is 1500–2500 LOC of Lean proof code. The staging (5.0a → 5.0b → 5.0c → 5.0d) is correct: code changes land first, so the system is tested and correct before the proof begins. But the RFC specifies no intermediate checkpoint within 5.0d itself, no complexity budget, and no contingency for what happens if the proof turns out harder than expected.

**Recommendation:** Add a defined checkpoint after the `sorry`-outlined skeleton is complete and the first two non-trivial cases (`ifElse` and `forCounted`) are discharged. At that checkpoint, assess whether the remaining cases (especially `call` with mutual `CalleeSound`) compose cleanly or require a redesign. If the proof significantly exceeds 2500 LOC or the `call` mutual induction step doesn't terminate, the contingency should be: prove soundness for the Tier-1 statement subset first (arithmetic, slicing, `if`, `for`, `while`, `break`, `continue`, `ret`) with `call` left as a `sorry`-marked axiom, shipping the partial proof with an honest `1 sorry` count and a Phase 6 plan to close it. This is not a direction change — it is checkpoint discipline on the most ambitious deliverable.

### 2. Coverage regression from soundness fixes needs an explicit acceptance policy in the exit gate

Steps 5.0b–c fix ten bugs that make the checker genuinely more conservative: `substIneq` rejecting non-param variables, `calleePost` gated on no-variable-overlap, `sliceTail`/`sliceTake` self-alias conservatively dropped, `contStmt` requiring iv-shift, `ensures` cleared on fall-through. Some of these will cause existing witness files to produce weaker proofs, potentially reducing the current 259/259 (100.0%) Lean coverage on the proven Target B + std modules. The exit gate says "re-measured 10-module corpus coverage curve" but does not state what an acceptable outcome looks like.

**Recommendation:** Add this policy to the §3 exit gate: "Soundness regression is never acceptable. Coverage regression from soundness fixes is accepted when each lost site has a code-level explanation recorded in the coverage ledger (e.g., '`sha256:call` site lost because `substIneq` now correctly rejects leaked local VarId'). The post-fix coverage floor for Target B + std modules is 240/259 (92.7%); below that, investigate whether the fix is too conservative before proceeding to 5.0d." The exact floor number matters less than the existence of a threshold that forces investigation rather than silent acceptance.

---

## Verdict

**Ready with minor fixes** — 82

The direction is correct, the scope is well-bounded, and the revised design addresses every Pass 1 finding honestly. The two concerns above are both addressable with additions to the exit gates (checkpoint discipline for 5.0d; coverage regression policy) rather than redesign. The plan is ready to implement once those are incorporated.
