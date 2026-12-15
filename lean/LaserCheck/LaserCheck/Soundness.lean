-- Laser v2 Edge-2 Mechanized Expression, Condition, Assignment, & Site-Uniqueness Soundness
-- (`LLP 0019.000 §1.1 Stage 5.0d`).
-- Zero `sorry`, zero custom axioms (`propext`, `Classical.choice`, `Quot.sound` only!).
--
-- @ref LLP 0019.000#11-step-50--oracle-indexed-big-step-soundness-over-checkir--co-evolved-checkerproducer — Soundness.lean

import LaserCheck.Syntax
import LaserCheck.Farkas
import LaserCheck.Semantics
import LaserCheck.Checker

namespace LaserCheck

def hypsHold (ρ : Env) (hyps : List LinIneq) : Prop :=
  ∀ h ∈ hyps, h.holds ρ

theorem hypsHold_append {ρ : Env} {a b : List LinIneq}
    (ha : hypsHold ρ a) (hb : hypsHold ρ b) : hypsHold ρ (a ++ b) := by
  intro h hm
  rcases List.mem_append.mp hm with h1 | h2
  · exact ha h h1
  · exact hb h h2

theorem hypsHold_nil (ρ : Env) : hypsHold ρ [] := by
  intro _ hm; cases hm

theorem checkAllGoals_sound {ρ : Env} {hyps target : List LinIneq} {certs : List ProofCert}
    (hAll : hypsHold ρ hyps) (hOk : checkAllGoals hyps target certs = true) :
    hypsHold ρ target := by
  induction target generalizing certs with
  | nil => intro _ hm; cases hm
  | cons g gs ih =>
      cases certs with
      | nil => simp [checkAllGoals] at hOk
      | cons c cs =>
          simp only [checkAllGoals, Bool.and_eq_true] at hOk
          intro h hm
          cases hm with
          | head => exact checkCert_sound ρ hyps g c hAll hOk.1
          | tail _ hIn => exact ih hOk.2 h hIn

theorem hypsUnreachable_false {ρ : Env} {hyps : List LinIneq}
    (hAll : hypsHold ρ hyps) (hUn : hypsUnreachable hyps = true) : False := by
  simp only [hypsUnreachable, List.any_eq_true, Bool.and_eq_true] at hUn
  rcases hUn with ⟨h, hMem, hZero, hNeg⟩
  have hHold := hAll h hMem
  simp only [LinIneq.holds] at hHold
  have hEvalZero : evalTerms ρ h.terms = 0 := by
    have hz : ∀ p ∈ h.terms, p.2 = 0 := by
      intro p hp
      exact beq_iff_eq.mp (List.all_eq_true.mp hZero p hp)
    clear hMem hZero hNeg hHold hAll
    generalize h.terms = ts at hz ⊢
    induction ts with
    | nil => rfl
    | cons hd tl ih =>
        rcases hd with ⟨v, c⟩
        have hc : c = 0 := hz (v, c) (List.mem_cons_self ..)
        have htl : evalTerms ρ tl = 0 := ih (fun p hp => hz p (List.mem_cons_of_mem _ hp))
        simp [evalTerms, hc, htl]
  have hLt : h.rhs < 0 := decide_eq_true_eq.mp hNeg
  omega

theorem evalTerms_append (ρ : Env) (a b : List (VarId × Int)) :
    evalTerms ρ (a ++ b) = evalTerms ρ a + evalTerms ρ b := by
  induction a with
  | nil => simp [evalTerms]
  | cons hd tl ih =>
      rcases hd with ⟨v, c⟩
      simp only [List.cons_append, evalTerms, ih]
      omega

theorem evalTerms_map_neg (ρ : Env) (ts : List (VarId × Int)) :
    evalTerms ρ (ts.map (fun (v, k) => (v, -k))) = -(evalTerms ρ ts) := by
  induction ts with
  | nil => simp [evalTerms]
  | cons hd tl ih =>
      rcases hd with ⟨v, c⟩
      simp only [List.map_cons, evalTerms, ih]
      have hneg : (-c) * ρ v = -(c * ρ v) := Int.neg_mul c (ρ v)
      omega

theorem evalTerms_map_scale (ρ : Env) (k : Int) (ts : List (VarId × Int)) :
    evalTerms ρ (ts.map (fun (u, c) => (u, k * c))) = k * evalTerms ρ ts := by
  induction ts with
  | nil => simp [evalTerms]
  | cons hd tl ih =>
      rcases hd with ⟨u, c⟩
      simp only [List.map_cons, evalTerms, ih]
      have h1 : k * c * ρ u = k * (c * ρ u) := Int.mul_assoc k c (ρ u)
      have h2 : k * (c * ρ u + evalTerms ρ tl) = k * (c * ρ u) + k * evalTerms ρ tl :=
        Int.mul_add k (c * ρ u) (evalTerms ρ tl)
      omega

theorem mkLe_holds_iff (ρ : Env) (a b : LinExpr) (off : Int) :
    (mkLe a b off).holds ρ ↔ evalLinExpr ρ a ≤ evalLinExpr ρ b + off := by
  simp only [mkLe, LinIneq.holds, LinExpr.sub, LinExpr.add, LinExpr.neg, evalLinExpr,
    evalTerms_append, evalTerms_map_neg]
  omega

theorem wrapTy_inBounds (ty : ScalarTy) (z : Int) :
    ty.minVal ≤ wrapTy ty z ∧ wrapTy ty z ≤ ty.maxVal := by
  cases ty <;>
    simp only [wrapTy, ScalarTy.minVal, ScalarTy.maxVal, ScalarTy.modulus, ScalarTy.isSigned,
      Bool.false_eq_true, ↓reduceIte]
  · have h := Int.emod_nonneg z (by decide : (256 : Int) ≠ 0)
    have h2 := Int.emod_lt_of_pos z (by decide : (0 : Int) < 256)
    omega
  · have h := Int.emod_nonneg z (by decide : (4294967296 : Int) ≠ 0)
    have h2 := Int.emod_lt_of_pos z (by decide : (0 : Int) < 4294967296)
    omega
  · have h := Int.emod_nonneg z (by decide : (4294967296 : Int) ≠ 0)
    have h2 := Int.emod_lt_of_pos z (by decide : (0 : Int) < 4294967296)
    omega
  · have h := Int.emod_nonneg z (by decide : (18446744073709551616 : Int) ≠ 0)
    have h2 := Int.emod_lt_of_pos z (by decide : (0 : Int) < 18446744073709551616)
    omega
  · have h := Int.emod_nonneg z (by decide : (18446744073709551616 : Int) ≠ 0)
    have h2 := Int.emod_lt_of_pos z (by decide : (0 : Int) < 18446744073709551616)
    omega

theorem clampToRange_inBounds (lo hi z : Int) (hLe : lo ≤ hi) :
    lo ≤ clampToRange lo hi z ∧ clampToRange lo hi z ≤ hi := by
  unfold clampToRange
  split
  · exact ⟨Int.le_refl lo, hLe⟩
  · split
    · exact ⟨hLe, Int.le_refl hi⟩
    · omega

theorem varRangeHyps_holds (ρ : Env) (v : VarId) (ty : ScalarTy) (z : Int) :
    hypsHold (envUpdate ρ v (wrapTy ty z)) (varRangeHyps v ty) := by
  have hb := wrapTy_inBounds ty z
  intro h hm
  simp only [varRangeHyps, List.mem_cons, List.mem_nil_iff, or_false] at hm
  rcases hm with rfl | rfl <;>
    (simp only [LinIneq.holds, evalTerms, envUpdate, beq_self_eq_true, ↓reduceIte]; omega)

theorem rangeHyps_holds (ρ : Env) (v : VarId) (lo hi val : Int)
    (hB : lo ≤ val ∧ val ≤ hi) :
    hypsHold (envUpdate ρ v val) (rangeHyps v lo hi) := by
  unfold rangeHyps
  split
  · intro h hm
    simp only [List.mem_cons, List.mem_nil_iff, or_false] at hm
    rcases hm with rfl | rfl <;>
      (simp only [LinIneq.holds, evalTerms, envUpdate, beq_self_eq_true, ↓reduceIte]; omega)
  · exact hypsHold_nil _

theorem rangeHyps_holds_clamp (ρ : Env) (v : VarId) (lo hi raw : Int) :
    hypsHold (envUpdate ρ v (clampToRange lo hi raw)) (rangeHyps v lo hi) := by
  unfold rangeHyps
  split
  · rename_i hLe
    have hb := clampToRange_inBounds lo hi raw hLe
    intro h hm
    simp only [List.mem_cons, List.mem_nil_iff, or_false] at hm
    rcases hm with rfl | rfl <;>
      (simp only [LinIneq.holds, evalTerms, envUpdate, beq_self_eq_true, ↓reduceIte]; omega)
  · exact hypsHold_nil _

private theorem evalTerms_envUpdate_not_mem (ρ : Env) (v : VarId) (val : Int)
    (ts : List (VarId × Int)) (hNot : ts.any (fun (u, c) => u == v && c != 0) = false) :
    evalTerms (envUpdate ρ v val) ts = evalTerms ρ ts := by
  induction ts with
  | nil => rfl
  | cons hd tl ih =>
      rcases hd with ⟨u, c⟩
      simp only [List.any_cons, Bool.or_eq_false_iff, Bool.and_eq_false_iff] at hNot
      rcases hNot with ⟨hHead, hTail⟩
      simp only [evalTerms, ih hTail, envUpdate]
      cases hEq : (u == v) with
      | false => rfl
      | true =>
          rcases hHead with hF | hC
          · rw [hEq] at hF; contradiction
          · simp only [bne_eq_false_iff_eq] at hC; subst hC; simp

theorem dropVar_preserved (ρ : Env) (v : VarId) (val : Int) (hyps : List LinIneq)
    (hAll : hypsHold ρ hyps) :
    hypsHold (envUpdate ρ v val) (dropVar v hyps) := by
  intro h hm
  simp only [dropVar, List.mem_filter, Bool.not_eq_true'] at hm
  rcases hm with ⟨hIn, hNoV⟩
  have hOld := hAll h hIn
  simp only [LinIneq.holds] at hOld ⊢
  rw [evalTerms_envUpdate_not_mem ρ v val h.terms hNoV]
  exact hOld

private theorem evalTerms_envUpdate_shift (ρ : Env) (v : VarId) (delta : Int) (ts : List (VarId × Int)) :
    evalTerms (envUpdate ρ v (ρ v + delta)) ts = evalTerms ρ ts + coeffOf v ts * delta := by
  induction ts with
  | nil => simp [evalTerms, coeffOf]
  | cons hd tl ih =>
      rcases hd with ⟨u, c⟩
      simp only [evalTerms, coeffOf, envUpdate]
      split
      · rename_i huv
        have hEq : u = v := beq_iff_eq.mp huv
        subst hEq
        rw [ih]
        have h1 : c * (ρ u + delta) = c * ρ u + c * delta := Int.mul_add c (ρ u) delta
        have h2 : (c + coeffOf u tl) * delta = c * delta + coeffOf u tl * delta := Int.add_mul c (coeffOf u tl) delta
        omega
      · rw [ih]; simp only [Int.zero_add]; omega

theorem shiftVarInIneq_sound (ρ : Env) (v : VarId) (delta : Int) (ineq : LinIneq)
    (hHold : ineq.holds ρ) :
    (shiftVarInIneq v delta ineq).holds (envUpdate ρ v (ρ v + delta)) := by
  simp only [shiftVarInIneq]
  split
  · rename_i hZero
    have hz : coeffOf v ineq.terms = 0 := beq_iff_eq.mp hZero
    simp only [LinIneq.holds, evalTerms_envUpdate_shift, hz]
    simp only [LinIneq.holds] at hHold
    omega
  · simp only [LinIneq.holds, evalTerms_envUpdate_shift]
    simp only [LinIneq.holds] at hHold
    omega

theorem applyHavocs_sound (o : Oracle) (ρ : Env) (hyps : List LinIneq)
    (vars : List (VarId × Int × Int)) (hHyps : hypsHold ρ hyps) :
    hypsHold (applyHavocs o ρ vars).2
      (vars.foldl (fun hs (v, lo, hi) => dropVar v hs ++ rangeHyps v lo hi) hyps) := by
  induction vars generalizing o ρ hyps with
  | nil => exact hHyps
  | cons hd tl ih =>
      rcases hd with ⟨v, lo, hi⟩
      simp only [applyHavocs, List.foldl_cons]
      have hStep := hypsHold_append
        (dropVar_preserved ρ v (clampToRange lo hi (o.nextInt o.step .i64)) hyps hHyps)
        (rangeHyps_holds_clamp ρ v lo hi (o.nextInt o.step .i64))
      exact ih o.advance (envUpdate ρ v (clampToRange lo hi (o.nextInt o.step .i64))) _ hStep

theorem evalExpr_linearizeExact {o o' : Oracle} {ρ : Env} {e : CExpr} {le : LinExpr} {v : Int}
    (hLin : linearizeExact e = some le) (hEval : evalExpr o ρ e = .ok v o') :
    v = evalLinExpr ρ le := by
  induction e generalizing o o' le v with
  | lit n ty =>
      simp only [linearizeExact, Option.some.injEq] at hLin
      simp only [evalExpr, EvalRes.ok.injEq] at hEval
      subst hLin; rcases hEval with ⟨rfl, _⟩; simp [evalLinExpr, evalTerms]
  | var id ty =>
      simp only [linearizeExact, Option.some.injEq] at hLin
      simp only [evalExpr, EvalRes.ok.injEq] at hEval
      subst hLin; rcases hEval with ⟨rfl, _⟩; simp [evalLinExpr, evalTerms]
  | neg _ _ _ => simp [linearizeExact] at hLin
  | cast _ _ => simp [linearizeExact] at hLin
  | «opaque» _ => simp [linearizeExact] at hLin
  | bin site op l r ty ihl ihr =>
      cases op <;> simp only [linearizeExact] at hLin
      case add =>
        cases hl : linearizeExact l with
        | none => simp [hl] at hLin
        | some a =>
            cases hr : linearizeExact r with
            | none => simp [hl, hr] at hLin
            | some b =>
                simp only [hl, hr, Option.some.injEq] at hLin; subst hLin
                simp only [evalExpr] at hEval
                cases hel : evalExpr o ρ l with
                | trap _ _ => simp [hel] at hEval
                | ok al o1 =>
                    cases her : evalExpr o1 ρ r with
                    | trap _ _ => simp [hel, her] at hEval
                    | ok ar o2 =>
                        simp only [hel, her] at hEval
                        split at hEval
                        · simp only [EvalRes.ok.injEq] at hEval; rcases hEval with ⟨rfl, _⟩
                          have h1 := ihl hl hel; have h2 := ihr hr her
                          simp only [LinExpr.add, evalLinExpr, evalTerms_append] at *; omega
                        · contradiction
      case sub =>
        cases hl : linearizeExact l with
        | none => simp [hl] at hLin
        | some a =>
            cases hr : linearizeExact r with
            | none => simp [hl, hr] at hLin
            | some b =>
                simp only [hl, hr, Option.some.injEq] at hLin; subst hLin
                simp only [evalExpr] at hEval
                cases hel : evalExpr o ρ l with
                | trap _ _ => simp [hel] at hEval
                | ok al o1 =>
                    cases her : evalExpr o1 ρ r with
                    | trap _ _ => simp [hel, her] at hEval
                    | ok ar o2 =>
                        simp only [hel, her] at hEval
                        split at hEval
                        · simp only [EvalRes.ok.injEq] at hEval; rcases hEval with ⟨rfl, _⟩
                          have h1 := ihl hl hel; have h2 := ihr hr her
                          simp only [LinExpr.sub, LinExpr.add, LinExpr.neg, evalLinExpr,
                            evalTerms_append, evalTerms_map_neg] at *; omega
                        · contradiction
      all_goals contradiction

theorem exprValueFitsTy_sound {o o' : Oracle} {ρ : Env} {hyps : List LinIneq}
    {dstTy : ScalarTy} {e : CExpr} {v : Int}
    (hHyps : hypsHold ρ hyps)
    (hFits : exprValueFitsTy hyps dstTy e = true)
    (hEval : evalExpr o ρ e = .ok v o') :
    dstTy.minVal ≤ v ∧ v ≤ dstTy.maxVal := by
  cases e with
  | lit n _ =>
      simp only [evalExpr, EvalRes.ok.injEq] at hEval; rcases hEval with ⟨rfl, _⟩
      simp only [exprValueFitsTy, inBounds, decide_eq_true_eq, Bool.and_eq_true] at hFits
      exact hFits
  | var id _ =>
      simp only [evalExpr, EvalRes.ok.injEq] at hEval; rcases hEval with ⟨rfl, _⟩
      simp only [exprValueFitsTy, Bool.and_eq_true, List.any_eq_true] at hFits
      rcases hFits with ⟨⟨h1, hm1, ht1, hr1⟩, ⟨h2, hm2, ht2, hr2⟩⟩
      have h1h := hHyps h1 hm1; have h2h := hHyps h2 hm2
      have ht1' : h1.terms = [(id, -1)] := beq_iff_eq.mp ht1
      have ht2' : h2.terms = [(id, 1)] := beq_iff_eq.mp ht2
      have hr1' : h1.rhs ≤ -dstTy.minVal := decide_eq_true_eq.mp hr1
      have hr2' : h2.rhs ≤ dstTy.maxVal := decide_eq_true_eq.mp hr2
      simp only [LinIneq.holds, ht1', ht2', evalTerms] at h1h h2h; omega
  | «opaque» ty =>
      simp only [evalExpr, EvalRes.ok.injEq] at hEval; rcases hEval with ⟨rfl, _⟩
      simp only [exprValueFitsTy, decide_eq_true_eq, Bool.and_eq_true] at hFits
      have hb := wrapTy_inBounds ty (o.nextInt o.step ty); omega
  | cast inner to =>
      simp only [evalExpr] at hEval
      cases he : evalExpr o ρ inner with
      | trap _ _ => rw [he] at hEval; contradiction
      | ok iv o1 =>
          rw [he] at hEval; simp only [EvalRes.ok.injEq] at hEval; rcases hEval with ⟨rfl, _⟩
          simp only [exprValueFitsTy, decide_eq_true_eq, Bool.and_eq_true] at hFits
          have hb := wrapTy_inBounds to iv; omega
  | neg _ inner ty =>
      simp only [evalExpr] at hEval
      cases he : evalExpr o ρ inner with
      | trap _ _ => rw [he] at hEval; contradiction
      | ok iv o1 =>
          rw [he] at hEval; simp only [] at hEval
          split at hEval
          · rename_i hIb
            simp only [EvalRes.ok.injEq] at hEval; rcases hEval with ⟨rfl, _⟩
            simp only [inBounds, decide_eq_true_eq, Bool.and_eq_true] at hIb
            simp only [exprValueFitsTy, decide_eq_true_eq, Bool.and_eq_true] at hFits; omega
          · contradiction
  | bin _ op l r ty =>
      simp only [evalExpr] at hEval
      cases hel : evalExpr o ρ l with
      | trap _ _ => simp [hel] at hEval
      | ok a o1 =>
          cases her : evalExpr o1 ρ r with
          | trap _ _ => simp [hel, her] at hEval
          | ok b o2 =>
              simp only [hel, her] at hEval
              cases op <;> simp only [exprValueFitsTy, decide_eq_true_eq, Bool.and_eq_true] at hFits
              case add | sub | mul =>
                simp only [] at hEval
                split at hEval
                · rename_i hIb
                  simp only [EvalRes.ok.injEq] at hEval; rcases hEval with ⟨rfl, _⟩
                  simp only [inBounds, decide_eq_true_eq, Bool.and_eq_true] at hIb; omega
                · contradiction
              case div =>
                simp only [] at hEval
                split at hEval
                · contradiction
                · split at hEval
                  · rename_i hIb
                    simp only [EvalRes.ok.injEq] at hEval; rcases hEval with ⟨rfl, _⟩
                    simp only [inBounds, decide_eq_true_eq, Bool.and_eq_true] at hIb; omega
                  · contradiction
              case rem =>
                simp only [] at hEval
                split at hEval
                · contradiction
                · split at hEval
                  · contradiction
                  · split at hEval
                    · rename_i hIb
                      simp only [EvalRes.ok.injEq] at hEval; rcases hEval with ⟨rfl, _⟩
                      simp only [inBounds, decide_eq_true_eq, Bool.and_eq_true] at hIb; omega
                    · contradiction
              case wrapAdd =>
                simp only [EvalRes.ok.injEq] at hEval; rcases hEval with ⟨rfl, _⟩
                have hb := wrapTy_inBounds ty (a + b); omega
              case wrapSub =>
                simp only [EvalRes.ok.injEq] at hEval; rcases hEval with ⟨rfl, _⟩
                have hb := wrapTy_inBounds ty (a - b); omega
              case wrapMul =>
                simp only [EvalRes.ok.injEq] at hEval; rcases hEval with ⟨rfl, _⟩
                have hb := wrapTy_inBounds ty (a * b); omega
              case band =>
                simp only [EvalRes.ok.injEq] at hEval; rcases hEval with ⟨rfl, _⟩
                have hb := wrapTy_inBounds ty (Int.ofNat (wrapUnsignedNat ty a &&& wrapUnsignedNat ty b)); omega
              case bor =>
                simp only [EvalRes.ok.injEq] at hEval; rcases hEval with ⟨rfl, _⟩
                have hb := wrapTy_inBounds ty (Int.ofNat (wrapUnsignedNat ty a ||| wrapUnsignedNat ty b)); omega
              case bxor =>
                simp only [EvalRes.ok.injEq] at hEval; rcases hEval with ⟨rfl, _⟩
                have hb := wrapTy_inBounds ty (Int.ofNat (wrapUnsignedNat ty a ^^^ wrapUnsignedNat ty b)); omega
              case shl =>
                simp only [EvalRes.ok.injEq] at hEval; rcases hEval with ⟨rfl, _⟩
                have hb := wrapTy_inBounds ty (Int.ofNat (wrapUnsignedNat ty a <<< (wrapUnsignedNat ty b &&& ty.shiftMask))); omega
              case shr =>
                simp only [EvalRes.ok.injEq] at hEval; rcases hEval with ⟨rfl, _⟩
                have hb := wrapTy_inBounds ty (Int.ofNat (wrapUnsignedNat ty a >>> (wrapUnsignedNat ty b &&& ty.shiftMask))); omega
              case eq | ne | lt | le | gt | ge =>
                simp only [EvalRes.ok.injEq] at hEval; rcases hEval with ⟨rfl, _⟩
                split <;> omega

theorem evalExpr_linearizeForAssign {o o' : Oracle} {ρ : Env} {hyps : List LinIneq}
    {wCerts : List (Nat × (ProofCert × ProofCert))} {tag : Nat} {dstTy : ScalarTy}
    {e : CExpr} {le : LinExpr} {v : Int}
    (hHyps : hypsHold ρ hyps)
    (hLin : linearizeForAssign hyps wCerts tag dstTy e = some le)
    (hEval : evalExpr o ρ e = .ok v o') :
    v = evalLinExpr ρ le ∧ wrapTy dstTy v = v := by
  have hLinearCase :
      (match linearizeExact e with
       | some le0 =>
           if exprValueFitsTy hyps dstTy e then some le0
           else
             match wCerts.find? (fun p => p.1 == tag) with
             | some (_, (loPf, hiPf)) =>
                 let loGoal : LinIneq := mkLe { terms := [], c := dstTy.minVal } le0 0
                 let hiGoal : LinIneq := mkLe le0 { terms := [], c := dstTy.maxVal } 0
                 if checkCert hyps loGoal loPf && checkCert hyps hiGoal hiPf then some le0 else none
             | none => none
       | none => none) = some le →
      v = evalLinExpr ρ le ∧ wrapTy dstTy v = v := by
    intro hM
    cases hEx : linearizeExact e with
    | none => rw [hEx] at hM; contradiction
    | some le0 =>
        rw [hEx] at hM; simp only [] at hM
        split at hM
        · rename_i hFits
          simp only [Option.some.injEq] at hM; subst hM
          have hv := evalExpr_linearizeExact hEx hEval
          have hb := exprValueFitsTy_sound hHyps hFits hEval
          exact ⟨hv, wrapTy_in_range dstTy v hb.1 hb.2⟩
        · cases hW : wCerts.find? (fun p => p.1 == tag) with
          | none => rw [hW] at hM; contradiction
          | some wp =>
              rw [hW] at hM; rcases wp with ⟨_, loPf, hiPf⟩; simp only [] at hM
              split at hM
              · rename_i hC
                simp only [Option.some.injEq] at hM; subst hM
                simp only [Bool.and_eq_true] at hC
                have hv := evalExpr_linearizeExact hEx hEval
                have hLo := (mkLe_holds_iff ρ _ _ 0).mp (checkCert_sound ρ hyps _ loPf hHyps hC.1)
                have hHi := (mkLe_holds_iff ρ _ _ 0).mp (checkCert_sound ρ hyps _ hiPf hHyps hC.2)
                have hLo' : dstTy.minVal ≤ evalLinExpr ρ le0 := by
                  simpa [evalLinExpr, evalTerms] using hLo
                have hHi' : evalLinExpr ρ le0 ≤ dstTy.maxVal := by
                  simpa [evalLinExpr, evalTerms] using hHi
                exact ⟨hv, wrapTy_in_range dstTy v (by omega) (by omega)⟩
              · contradiction
  cases e with
  | bin site op l r ty =>
      cases op with
      | wrapAdd =>
          simp only [linearizeForAssign] at hLin
          split at hLin
          · rename_i hSubTy
            simp only [decide_eq_true_eq, Bool.and_eq_true] at hSubTy
            cases hl : linearizeExact l with
            | none => rw [hl] at hLin; contradiction
            | some a =>
                cases hr : linearizeExact r with
                | none => rw [hl, hr] at hLin; contradiction
                | some b =>
                    cases hw : wCerts.find? (fun p => p.1 == tag) with
                    | none => rw [hl, hr, hw] at hLin; contradiction
                    | some wp =>
                        rw [hl, hr, hw] at hLin; rcases wp with ⟨_, loPf, hiPf⟩; simp only [] at hLin
                        split at hLin
                        · rename_i hC
                          simp only [Option.some.injEq] at hLin; subst hLin
                          simp only [Bool.and_eq_true] at hC
                          have hLo := (mkLe_holds_iff ρ _ _ 0).mp (checkCert_sound ρ hyps _ loPf hHyps hC.1)
                          have hHi := (mkLe_holds_iff ρ _ _ 0).mp (checkCert_sound ρ hyps _ hiPf hHyps hC.2)
                          simp only [evalExpr] at hEval
                          cases hel : evalExpr o ρ l with
                          | trap _ _ => simp [hel] at hEval
                          | ok al o1 =>
                              cases her : evalExpr o1 ρ r with
                              | trap _ _ => simp [hel, her] at hEval
                              | ok ar o2 =>
                                  simp only [hel, her, EvalRes.ok.injEq] at hEval; rcases hEval with ⟨rfl, _⟩
                                  have h1 := evalExpr_linearizeExact hl hel; have h2 := evalExpr_linearizeExact hr her
                                  have hSum : al + ar = evalLinExpr ρ (LinExpr.add a b) := by
                                    simp only [LinExpr.add, evalLinExpr, evalTerms_append] at *; omega
                                  have hLo' : ty.minVal ≤ al + ar := by
                                    have hL2 : ty.minVal ≤ evalLinExpr ρ (LinExpr.add a b) := by
                                      simpa [evalLinExpr, evalTerms] using hLo
                                    omega
                                  have hHi' : al + ar ≤ ty.maxVal := by
                                    have hH2 : evalLinExpr ρ (LinExpr.add a b) ≤ ty.maxVal := by
                                      simpa [evalLinExpr, evalTerms] using hHi
                                    omega
                                  have hW1 : wrapTy ty (al + ar) = al + ar := wrapTy_in_range ty _ hLo' hHi'
                                  have hW2 : wrapTy dstTy (al + ar) = al + ar := wrapTy_in_range dstTy _ (by omega) (by omega)
                                  exact ⟨by omega, by rw [hW1, hW2]⟩
                        · contradiction
          · contradiction
      | wrapSub =>
          simp only [linearizeForAssign] at hLin
          split at hLin
          · rename_i hSubTy
            simp only [decide_eq_true_eq, Bool.and_eq_true] at hSubTy
            cases hl : linearizeExact l with
            | none => rw [hl] at hLin; contradiction
            | some a =>
                cases hr : linearizeExact r with
                | none => rw [hl, hr] at hLin; contradiction
                | some b =>
                    cases hw : wCerts.find? (fun p => p.1 == tag) with
                    | none => rw [hl, hr, hw] at hLin; contradiction
                    | some wp =>
                        rw [hl, hr, hw] at hLin; rcases wp with ⟨_, loPf, hiPf⟩; simp only [] at hLin
                        split at hLin
                        · rename_i hC
                          simp only [Option.some.injEq] at hLin; subst hLin
                          simp only [Bool.and_eq_true] at hC
                          have hLo := (mkLe_holds_iff ρ _ _ 0).mp (checkCert_sound ρ hyps _ loPf hHyps hC.1)
                          have hHi := (mkLe_holds_iff ρ _ _ 0).mp (checkCert_sound ρ hyps _ hiPf hHyps hC.2)
                          simp only [evalExpr] at hEval
                          cases hel : evalExpr o ρ l with
                          | trap _ _ => simp [hel] at hEval
                          | ok al o1 =>
                              cases her : evalExpr o1 ρ r with
                              | trap _ _ => simp [hel, her] at hEval
                              | ok ar o2 =>
                                  simp only [hel, her, EvalRes.ok.injEq] at hEval; rcases hEval with ⟨rfl, _⟩
                                  have h1 := evalExpr_linearizeExact hl hel; have h2 := evalExpr_linearizeExact hr her
                                  have hSub : al - ar = evalLinExpr ρ (LinExpr.sub a b) := by
                                    simp only [LinExpr.sub, LinExpr.add, LinExpr.neg, evalLinExpr,
                                      evalTerms_append, evalTerms_map_neg] at *; omega
                                  have hLo' : ty.minVal ≤ al - ar := by
                                    have hL2 : ty.minVal ≤ evalLinExpr ρ (LinExpr.sub a b) := by
                                      simpa [evalLinExpr, evalTerms] using hLo
                                    omega
                                  have hHi' : al - ar ≤ ty.maxVal := by
                                    have hH2 : evalLinExpr ρ (LinExpr.sub a b) ≤ ty.maxVal := by
                                      simpa [evalLinExpr, evalTerms] using hHi
                                    omega
                                  have hW1 : wrapTy ty (al - ar) = al - ar := wrapTy_in_range ty _ hLo' hHi'
                                  have hW2 : wrapTy dstTy (al - ar) = al - ar := wrapTy_in_range dstTy _ (by omega) (by omega)
                                  exact ⟨by omega, by rw [hW1, hW2]⟩
                        · contradiction
          · contradiction
      | _ => exact hLinearCase hLin
  | _ => exact hLinearCase hLin

-- @ref LLP 0035.002#complete-rows — use the source range in the actual
-- hypotheses. A variable's syntactic type alone does not constrain the Env.
theorem strideHyps_sound {o o' : Oracle} {ρ : Env} {hyps : List LinIneq}
    {dst : VarId} {ty : ScalarTy} {rhs : CExpr} {v : Int}
    (hHyps : hypsHold ρ hyps) (hEval : evalExpr o ρ rhs = .ok v o') :
    hypsHold (envUpdate ρ dst (wrapTy ty v)) (strideHyps hyps dst ty rhs) := by
  unfold strideHyps
  split
  · rename_i site op src d
    split
    · rename_i hp
      obtain ⟨hne, hd, _, hfits⟩ := hp
      have hx : 0 ≤ ρ src :=
        (exprValueFitsTy_sound (o := o) (o' := o) (v := ρ src) hHyps hfits rfl).1
      have hneq : (src == dst) = false := by simp [hne]
      have hty : ScalarTy.u32.minVal ≤ v ∧ v ≤ ScalarTy.u32.maxVal :=
        exprValueFitsTy_sound hHyps (by cases op <;> rfl) hEval
      have hw := wrapTy_in_range .u32 v hty.1 hty.2
      split
      · simp only [evalExpr, show (d == 0) = false from by simp; omega, Bool.false_eq_true,
          ↓reduceIte] at hEval
        split at hEval
        · simp only [EvalRes.ok.injEq] at hEval
          have heq := hEval.1
          rw [Int.tdiv_eq_ediv_of_nonneg hx] at heq
          have hsum := Int.mul_ediv_add_emod (ρ src) d
          rw [heq] at hsum
          have hrem := Int.emod_nonneg (ρ src) (by omega : d ≠ 0)
          simp [hypsHold, LinIneq.holds, evalTerms, envUpdate, hw, hneq]
          omega
        · contradiction
      · simp only [evalExpr] at hEval
        split at hEval
        · simp only [EvalRes.ok.injEq] at hEval
          have heq := hEval.1
          rw [Int.mul_comm] at heq
          simp [hypsHold, LinIneq.holds, evalTerms, envUpdate, hw, hneq, Int.neg_mul, heq]
          omega
        · contradiction
      · simp only [evalExpr, show (d == 0) = false from by simp; omega, Bool.false_eq_true,
          ScalarTy.isSigned, Bool.false_and, ↓reduceIte] at hEval
        split at hEval
        · simp only [EvalRes.ok.injEq] at hEval
          have heq := hEval.1
          rw [Int.tmod_eq_emod_of_nonneg hx] at heq
          have bound := Int.emod_lt_of_pos (ρ src) (by omega : 0 < d)
          simp [hypsHold, LinIneq.holds, evalTerms, envUpdate, hw]
          omega
        · contradiction
      · exact hypsHold_nil _
    · exact hypsHold_nil _
  · exact hypsHold_nil _

/-- Unconditional soundness of `applyAssignHyps` (ZERO `hWrapEq` side assumption!). -/
theorem applyAssignHyps_sound {o o' : Oracle} {ρ : Env} {hyps : List LinIneq} {w : FnWitness}
    {dst : VarId} {ty : ScalarTy} {rhs : CExpr} {tag : Nat} {v : Int}
    (hHyps : hypsHold ρ hyps) (hEval : evalExpr o ρ rhs = .ok v o') :
    hypsHold (envUpdate ρ dst (wrapTy ty v)) (applyAssignHyps hyps w dst ty rhs tag) := by
  simp only [applyAssignHyps]
  cases hLin : linearizeForAssign hyps w.wrapCerts tag ty rhs with
  | none =>
      exact hypsHold_append
        (hypsHold_append (dropVar_preserved ρ dst (wrapTy ty v) hyps hHyps)
          (varRangeHyps_holds ρ dst ty v))
        (strideHyps_sound hHyps hEval)
  | some le =>
      have ⟨hvEq, hwEq⟩ := evalExpr_linearizeForAssign hHyps hLin hEval
      simp only []
      split
      · rename_i hNoDst
        apply hypsHold_append
        · exact hypsHold_append (dropVar_preserved ρ dst (wrapTy ty v) hyps hHyps)
            (varRangeHyps_holds ρ dst ty v)
        · intro h hm
          have hNoMent : le.terms.any (fun (u, c) => u == dst && c != 0) = false := by
            simp only [List.all_eq_true, Bool.or_eq_true, bne_iff_ne, beq_iff_eq] at hNoDst
            rw [List.any_eq_false]
            intro ⟨u, c⟩ hIn
            simp only [Bool.and_eq_true, beq_iff_eq, bne_iff_ne]
            intro ⟨hu, hc⟩
            rcases hNoDst (u, c) hIn with hne | hcz
            · exact hne hu
            · exact hc hcz
          have hLeUnch : evalLinExpr (envUpdate ρ dst (wrapTy ty v)) le = evalLinExpr ρ le := by
            simp only [evalLinExpr]
            rw [evalTerms_envUpdate_not_mem ρ dst (wrapTy ty v) le.terms hNoMent]
          simp only [List.mem_cons, List.mem_nil_iff, or_false] at hm
          rcases hm with rfl | rfl
          · rw [mkLe_holds_iff, hLeUnch]
            simp only [evalLinExpr, evalTerms, envUpdate, beq_self_eq_true, ↓reduceIte] at hvEq ⊢
            omega
          · rw [mkLe_holds_iff, hLeUnch]
            simp only [evalLinExpr, evalTerms, envUpdate, beq_self_eq_true, ↓reduceIte] at hvEq ⊢
            omega
      · split
        · rename_i hSelf
          have hTerms : le.terms = [(dst, 1)] := beq_iff_eq.mp hSelf
          have hShiftVal : wrapTy ty v = ρ dst + le.c := by
            rw [hwEq, hvEq, evalLinExpr, hTerms]; simp only [evalTerms]; omega
          apply hypsHold_append
          · intro h hm
            rcases List.mem_map.mp hm with ⟨old, hOldMem, rfl⟩
            rw [hShiftVal]
            exact shiftVarInIneq_sound ρ dst le.c old (hHyps old hOldMem)
          · exact varRangeHyps_holds ρ dst ty v
        · exact hypsHold_append (dropVar_preserved ρ dst (wrapTy ty v) hyps hHyps)
            (varRangeHyps_holds ρ dst ty v)

theorem checkRangeObl_sound {o o' : Oracle} {ρ : Env} {hyps : List LinIneq} {idx : CExpr}
    {width : Int} {lenVar : VarId} {incl : Bool} {certs : List ProofCert} {iv : Int}
    (hHyps : hypsHold ρ hyps)
    (hOk : checkRangeObl hyps idx width lenVar incl certs = true)
    (hEval : evalExpr o ρ idx = .ok iv o') :
    rangeOk iv width (ρ lenVar) incl = true := by
  have helper : ∀ (ie : LinExpr) (loPf hiPf : ProofCert),
      iv = evalLinExpr ρ ie →
      checkCert hyps (mkLe { terms := [], c := 0 } ie 0) loPf = true →
      checkCert hyps (if incl then mkLe ie { terms := [(lenVar, 1)], c := 0 } 0
                      else mkLe (LinExpr.add ie { terms := [], c := width }) { terms := [(lenVar, 1)], c := 0 } 0) hiPf = true →
      rangeOk iv width (ρ lenVar) incl = true := by
    intro ie loPf hiPf hiv h1 h2
    have hLo := (mkLe_holds_iff ρ _ _ 0).mp (checkCert_sound ρ hyps _ loPf hHyps h1)
    have hHi := checkCert_sound ρ hyps _ hiPf hHyps h2
    simp only [evalLinExpr, evalTerms] at hiv hLo
    cases incl with
    | true =>
        simp only [↓reduceIte] at hHi
        have hHi' := (mkLe_holds_iff ρ _ _ 0).mp hHi
        simp only [evalLinExpr, evalTerms] at hHi'
        simp only [rangeOk, ↓reduceIte, decide_eq_true_eq, Bool.and_eq_true]
        exact ⟨by omega, by omega⟩
    | false =>
        simp only [Bool.false_eq_true, ↓reduceIte] at hHi
        have hHi' := (mkLe_holds_iff ρ _ _ 0).mp hHi
        simp only [LinExpr.add, evalLinExpr, evalTerms_append, evalTerms] at hHi'
        simp only [rangeOk, Bool.false_eq_true, ↓reduceIte, decide_eq_true_eq, Bool.and_eq_true]
        exact ⟨by omega, by omega⟩
  unfold checkRangeObl at hOk
  split at hOk
  · rename_i site l r ty loPf hiPf wLoPf wHiPf
    cases hl : linearizeExact l with
    | none => simp [hl] at hOk
    | some a =>
        cases hr : linearizeExact r with
        | none => simp [hl, hr] at hOk
        | some b =>
            simp only [hl, hr, Bool.and_eq_true] at hOk
            rcases hOk with ⟨⟨⟨hwLo, hwHi⟩, hgLo⟩, hgHi⟩
            simp only [evalExpr] at hEval
            cases hel : evalExpr o ρ l with
            | trap _ _ => simp [hel] at hEval
            | ok al o1 =>
                cases her : evalExpr o1 ρ r with
                | trap _ _ => simp [hel, her] at hEval
                | ok ar o2 =>
                    simp only [hel, her, EvalRes.ok.injEq] at hEval; rcases hEval with ⟨rfl, _⟩
                    have ha := evalExpr_linearizeExact hl hel; have hb := evalExpr_linearizeExact hr her
                    have hSum : al + ar = evalLinExpr ρ (LinExpr.add a b) := by
                      simp only [LinExpr.add, evalLinExpr, evalTerms_append] at *; omega
                    have hpLo := (mkLe_holds_iff ρ _ _ 0).mp (checkCert_sound ρ hyps _ wLoPf hHyps hwLo)
                    have hpHi := (mkLe_holds_iff ρ _ _ 0).mp (checkCert_sound ρ hyps _ wHiPf hHyps hwHi)
                    have hLo' : ty.minVal ≤ al + ar := by
                      have hL2 : ty.minVal ≤ evalLinExpr ρ (LinExpr.add a b) := by
                        simpa [evalLinExpr, evalTerms] using hpLo
                      omega
                    have hHi' : al + ar ≤ ty.maxVal := by
                      have hH2 : evalLinExpr ρ (LinExpr.add a b) ≤ ty.maxVal := by
                        simpa [evalLinExpr, evalTerms] using hpHi
                      omega
                    have hW : wrapTy ty (al + ar) = al + ar := wrapTy_in_range ty (al + ar) hLo' hHi'
                    exact helper (LinExpr.add a b) loPf hiPf (by omega) hgLo hgHi
  · rename_i _ loPf hiPf
    cases hLin : linearizeExact idx with
    | none => simp [hLin] at hOk
    | some ie =>
        simp only [hLin, Bool.and_eq_true] at hOk
        exact helper ie loPf hiPf (evalExpr_linearizeExact hLin hEval) hOk.1 hOk.2
  · contradiction

end LaserCheck
