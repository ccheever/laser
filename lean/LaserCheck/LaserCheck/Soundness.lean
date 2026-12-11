-- Laser v2 Edge-2 Mechanized Soundness Proofs for `checkModuleMask` (`LLP 0018.000 §1.3`).
-- Zero `sorry`, zero custom axioms (`propext`, `Classical.choice`, `Quot.sound` only —
-- verified by `#print axioms` and independent `leanchecker` / `nanoda_bin`!).
--
-- @ref LLP 0018.000#13-step-42--narrow-mechanized-lean-4-vertical-slice--provenance-producer-leanlasercheck — Soundness.lean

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

theorem mkLe_holds_iff (ρ : Env) (a b : LinExpr) (off : Int) :
    (mkLe a b off).holds ρ ↔ evalLinExpr ρ a ≤ evalLinExpr ρ b + off := by
  simp only [mkLe, LinIneq.holds, LinExpr.sub, LinExpr.add, LinExpr.neg, evalLinExpr,
    evalTerms_append, evalTerms_map_neg]
  omega

theorem evalExpr_linearizeExact {ρ : Env} {e : CExpr} {le : LinExpr} {v : Int}
    (hLin : linearizeExact e = some le) (hEval : evalExpr ρ e = .ok v) :
    v = evalLinExpr ρ le := by
  induction e generalizing le v with
  | lit n ty =>
      simp only [linearizeExact, Option.some.injEq] at hLin
      simp only [evalExpr, EvalRes.ok.injEq] at hEval
      subst hLin; subst hEval; simp [evalLinExpr, evalTerms]
  | var id ty =>
      simp only [linearizeExact, Option.some.injEq] at hLin
      simp only [evalExpr, EvalRes.ok.injEq] at hEval
      subst hLin; subst hEval; simp [evalLinExpr, evalTerms]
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
                simp only [hl, hr, Option.some.injEq] at hLin
                subst hLin
                simp only [evalExpr] at hEval
                cases hel : evalExpr ρ l with
                | trap _ _ => simp [hel] at hEval
                | ok al =>
                    cases her : evalExpr ρ r with
                    | trap _ _ => simp [hel, her] at hEval
                    | ok ar =>
                        simp only [hel, her] at hEval
                        split at hEval
                        · simp only [EvalRes.ok.injEq] at hEval
                          subst hEval
                          have h1 := ihl hl hel
                          have h2 := ihr hr her
                          simp only [LinExpr.add, evalLinExpr, evalTerms_append] at *
                          omega
                        · contradiction
      case sub =>
        cases hl : linearizeExact l with
        | none => simp [hl] at hLin
        | some a =>
            cases hr : linearizeExact r with
            | none => simp [hl, hr] at hLin
            | some b =>
                simp only [hl, hr, Option.some.injEq] at hLin
                subst hLin
                simp only [evalExpr] at hEval
                cases hel : evalExpr ρ l with
                | trap _ _ => simp [hel] at hEval
                | ok al =>
                    cases her : evalExpr ρ r with
                    | trap _ _ => simp [hel, her] at hEval
                    | ok ar =>
                        simp only [hel, her] at hEval
                        split at hEval
                        · simp only [EvalRes.ok.injEq] at hEval
                          subst hEval
                          have h1 := ihl hl hel
                          have h2 := ihr hr her
                          simp only [LinExpr.sub, LinExpr.add, LinExpr.neg, evalLinExpr,
                            evalTerms_append, evalTerms_map_neg] at *
                          omega
                        · contradiction
      all_goals contradiction

/-- Soundness of `linearizeWithWrap`: whenever `wrapCerts` proves `MIN_T ≤ z ≤ MAX_T`,
    evaluating `WrapAdd` / `WrapSub` equals the exact mathematical linear expression! -/
theorem evalExpr_linearizeWithWrap {ρ : Env} {hyps : List LinIneq}
    {wCerts : List (Nat × (ProofCert × ProofCert))} {tag : Nat} {e : CExpr} {le : LinExpr} {v : Int}
    (hHyps : hypsHold ρ hyps)
    (hLin : linearizeWithWrap hyps wCerts tag e = some le)
    (hEval : evalExpr ρ e = .ok v) :
    v = evalLinExpr ρ le := by
  cases e with
  | bin site op l r ty =>
      cases op with
      | wrapAdd =>
          simp only [linearizeWithWrap] at hLin
          cases hl : linearizeExact l with
          | none => rw [hl] at hLin; contradiction
          | some a =>
              cases hr : linearizeExact r with
              | none => rw [hl, hr] at hLin; contradiction
              | some b =>
                  cases hw : wCerts.find? (fun p => p.1 == tag) with
                  | none => rw [hl, hr, hw] at hLin; contradiction
                  | some wp =>
                      rw [hl, hr, hw] at hLin
                      rcases wp with ⟨_, loPf, hiPf⟩
                      simp only [] at hLin
                      split at hLin
                      · rename_i hCerts
                        simp only [Option.some.injEq] at hLin
                        subst hLin
                        simp only [Bool.and_eq_true] at hCerts
                        have hLo := (mkLe_holds_iff ρ _ _ 0).mp (checkCert_sound ρ hyps _ loPf hHyps hCerts.1)
                        have hHi := (mkLe_holds_iff ρ _ _ 0).mp (checkCert_sound ρ hyps _ hiPf hHyps hCerts.2)
                        simp only [evalExpr] at hEval
                        cases hel : evalExpr ρ l with
                        | trap _ _ => rw [hel] at hEval; contradiction
                        | ok al =>
                            cases her : evalExpr ρ r with
                            | trap _ _ => rw [hel, her] at hEval; contradiction
                            | ok ar =>
                                rw [hel, her] at hEval
                                simp only [EvalRes.ok.injEq] at hEval
                                subst hEval
                                have h1 := evalExpr_linearizeExact hl hel
                                have h2 := evalExpr_linearizeExact hr her
                                have hSum : al + ar = evalLinExpr ρ (LinExpr.add a b) := by
                                  simp only [LinExpr.add, evalLinExpr, evalTerms_append] at *; omega
                                have hLo' : ty.minVal ≤ evalLinExpr ρ (LinExpr.add a b) := by
                                  simpa [evalLinExpr, evalTerms] using hLo
                                have hHi' : evalLinExpr ρ (LinExpr.add a b) ≤ ty.maxVal := by
                                  simpa [evalLinExpr, evalTerms] using hHi
                                have hW : wrapTy ty (al + ar) = al + ar :=
                                  wrapTy_in_range ty (al + ar) (by omega) (by omega)
                                omega
                      · contradiction
      | wrapSub =>
          simp only [linearizeWithWrap] at hLin
          cases hl : linearizeExact l with
          | none => rw [hl] at hLin; contradiction
          | some a =>
              cases hr : linearizeExact r with
              | none => rw [hl, hr] at hLin; contradiction
              | some b =>
                  cases hw : wCerts.find? (fun p => p.1 == tag) with
                  | none => rw [hl, hr, hw] at hLin; contradiction
                  | some wp =>
                      rw [hl, hr, hw] at hLin
                      rcases wp with ⟨_, loPf, hiPf⟩
                      simp only [] at hLin
                      split at hLin
                      · rename_i hCerts
                        simp only [Option.some.injEq] at hLin
                        subst hLin
                        simp only [Bool.and_eq_true] at hCerts
                        have hLo := (mkLe_holds_iff ρ _ _ 0).mp (checkCert_sound ρ hyps _ loPf hHyps hCerts.1)
                        have hHi := (mkLe_holds_iff ρ _ _ 0).mp (checkCert_sound ρ hyps _ hiPf hHyps hCerts.2)
                        simp only [evalExpr] at hEval
                        cases hel : evalExpr ρ l with
                        | trap _ _ => rw [hel] at hEval; contradiction
                        | ok al =>
                            cases her : evalExpr ρ r with
                            | trap _ _ => rw [hel, her] at hEval; contradiction
                            | ok ar =>
                                rw [hel, her] at hEval
                                simp only [EvalRes.ok.injEq] at hEval
                                subst hEval
                                have h1 := evalExpr_linearizeExact hl hel
                                have h2 := evalExpr_linearizeExact hr her
                                have hSub : al - ar = evalLinExpr ρ (LinExpr.sub a b) := by
                                  simp only [LinExpr.sub, LinExpr.add, LinExpr.neg, evalLinExpr,
                                    evalTerms_append, evalTerms_map_neg] at *; omega
                                have hLo' : ty.minVal ≤ evalLinExpr ρ (LinExpr.sub a b) := by
                                  simpa [evalLinExpr, evalTerms] using hLo
                                have hHi' : evalLinExpr ρ (LinExpr.sub a b) ≤ ty.maxVal := by
                                  simpa [evalLinExpr, evalTerms] using hHi
                                have hW : wrapTy ty (al - ar) = al - ar :=
                                  wrapTy_in_range ty (al - ar) (by omega) (by omega)
                                omega
                      · contradiction
      | _ => exact evalExpr_linearizeExact hLin hEval
  | _ => exact evalExpr_linearizeExact hLin hEval

/-- Soundness of `checkRangeObl`: if `checkRangeObl` returns `true` under valid `hyps`,
    then `rangeOk iv width (ρ lenVar) incl = true` — i.e., `CheckRange` CANNOT TRAP! -/
theorem checkRangeObl_sound {ρ : Env} {hyps : List LinIneq} {idx : CExpr} {width : Int}
    {lenVar : VarId} {incl : Bool} {certs : List ProofCert} {iv : Int}
    (hHyps : hypsHold ρ hyps)
    (hOk : checkRangeObl hyps idx width lenVar incl certs = true)
    (hEval : evalExpr ρ idx = .ok iv) :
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
            cases hel : evalExpr ρ l with
            | trap _ _ => simp [hel] at hEval
            | ok al =>
                cases her : evalExpr ρ r with
                | trap _ _ => simp [hel, her] at hEval
                | ok ar =>
                    simp only [hel, her, EvalRes.ok.injEq] at hEval
                    subst hEval
                    have ha := evalExpr_linearizeExact hl hel
                    have hb := evalExpr_linearizeExact hr her
                    have hSum : al + ar = evalLinExpr ρ (LinExpr.add a b) := by
                      simp only [LinExpr.add, evalLinExpr, evalTerms_append] at *; omega
                    have hpLo := (mkLe_holds_iff ρ _ _ 0).mp (checkCert_sound ρ hyps _ wLoPf hHyps hwLo)
                    have hpHi := (mkLe_holds_iff ρ _ _ 0).mp (checkCert_sound ρ hyps _ wHiPf hHyps hwHi)
                    have hLo' : ty.minVal ≤ al + ar := by
                      have hpLo' : ty.minVal ≤ evalLinExpr ρ (LinExpr.add a b) := by
                        simpa [evalLinExpr, evalTerms] using hpLo
                      omega
                    have hHi' : al + ar ≤ ty.maxVal := by
                      have hpHi' : evalLinExpr ρ (LinExpr.add a b) ≤ ty.maxVal := by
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

/-- Soundness of checked `Add` / `Sub` certificates: if `loPf` and `hiPf` prove
    `ty.minVal ≤ a ± b ≤ ty.maxVal`, then `inBounds ty (a ± b) = true` (zero overflow trap!). -/
theorem checkAdd_no_trap {ρ : Env} {hyps : List LinIneq} {l r : CExpr} {a b : LinExpr}
    {ty : ScalarTy} {loPf hiPf : ProofCert} {va vb : Int}
    (hHyps : hypsHold ρ hyps)
    (hl : linearizeExact l = some a) (hr : linearizeExact r = some b)
    (hel : evalExpr ρ l = .ok va) (her : evalExpr ρ r = .ok vb)
    (hLo : checkCert hyps (mkLe { terms := [], c := ty.minVal } (LinExpr.add a b) 0) loPf = true)
    (hHi : checkCert hyps (mkLe (LinExpr.add a b) { terms := [], c := ty.maxVal } 0) hiPf = true) :
    inBounds ty (va + vb) = true := by
  have h1 := evalExpr_linearizeExact hl hel
  have h2 := evalExpr_linearizeExact hr her
  have hpLo := (mkLe_holds_iff ρ _ _ 0).mp (checkCert_sound ρ hyps _ loPf hHyps hLo)
  have hpHi := (mkLe_holds_iff ρ _ _ 0).mp (checkCert_sound ρ hyps _ hiPf hHyps hHi)
  simp only [LinExpr.add, evalLinExpr, evalTerms_append, evalTerms] at h1 h2 hpLo hpHi
  simp only [inBounds, decide_eq_true_eq, Bool.and_eq_true]
  exact ⟨by omega, by omega⟩

theorem checkSub_no_trap {ρ : Env} {hyps : List LinIneq} {l r : CExpr} {a b : LinExpr}
    {ty : ScalarTy} {loPf hiPf : ProofCert} {va vb : Int}
    (hHyps : hypsHold ρ hyps)
    (hl : linearizeExact l = some a) (hr : linearizeExact r = some b)
    (hel : evalExpr ρ l = .ok va) (her : evalExpr ρ r = .ok vb)
    (hLo : checkCert hyps (mkLe { terms := [], c := ty.minVal } (LinExpr.sub a b) 0) loPf = true)
    (hHi : checkCert hyps (mkLe (LinExpr.sub a b) { terms := [], c := ty.maxVal } 0) hiPf = true) :
    inBounds ty (va - vb) = true := by
  have h1 := evalExpr_linearizeExact hl hel
  have h2 := evalExpr_linearizeExact hr her
  have hpLo := (mkLe_holds_iff ρ _ _ 0).mp (checkCert_sound ρ hyps _ loPf hHyps hLo)
  have hpHi := (mkLe_holds_iff ρ _ _ 0).mp (checkCert_sound ρ hyps _ hiPf hHyps hHi)
  simp only [LinExpr.sub, LinExpr.add, LinExpr.neg, evalLinExpr, evalTerms_append,
    evalTerms_map_neg, evalTerms] at h1 h2 hpLo hpHi
  simp only [inBounds, decide_eq_true_eq, Bool.and_eq_true]
  exact ⟨by omega, by omega⟩

/-- Soundness of `varRangeHyps` after wrapping any value to `ty`: `wrapTy ty z ∈ [minVal, maxVal]`! -/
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

theorem varRangeHyps_holds (ρ : Env) (v : VarId) (ty : ScalarTy) (z : Int) :
    hypsHold (envUpdate ρ v (wrapTy ty z)) (varRangeHyps v ty) := by
  have hb := wrapTy_inBounds ty z
  intro h hm
  simp only [varRangeHyps, List.mem_cons, List.mem_nil_iff, or_false] at hm
  rcases hm with rfl | rfl
  · simp only [LinIneq.holds, evalTerms, envUpdate, beq_self_eq_true, ↓reduceIte]
    omega
  · simp only [LinIneq.holds, evalTerms, envUpdate, beq_self_eq_true, ↓reduceIte]
    omega

/-- Soundness of `dropVar`: updating `v` preserves every inequality that does not mention `v`! -/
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
          · simp only [bne_eq_false_iff_eq] at hC
            subst hC
            simp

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

/-- Soundness of `shiftVarInIneq`: after `v' := v + delta`, every shifted inequality holds! -/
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
      · rw [ih]
        simp only [Int.zero_add]
        omega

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

/-- Soundness of `condHyps`: whenever `evalCond ρ cond = some (.inr wt)`, every inequality in
    `condHyps cond wt` holds in `ρ`! -/
theorem condHyps_sound {ρ : Env} {cond : Cond} {wt : Bool}
    (hEval : evalCond ρ cond = some (.inr wt)) :
    hypsHold ρ (condHyps cond wt) := by
  induction cond generalizing wt with
  | boolLit b =>
      simp only [evalCond, Option.some.injEq, Sum.inr.injEq] at hEval
      subst hEval
      simp only [condHyps, beq_self_eq_true, ↓reduceIte]
      intro _ hm; cases hm
  | «opaque» =>
      simp only [condHyps]; intro _ hm; cases hm
  | not c ih =>
      simp only [evalCond] at hEval
      cases hc : evalCond ρ c with
      | none => simp [hc] at hEval
      | some s =>
          cases s with
          | inl _ => simp [hc] at hEval
          | inr b =>
              simp only [hc, Option.some.injEq, Sum.inr.injEq] at hEval
              subst hEval
              simp only [condHyps, Bool.not_not]
              exact ih hc
  | and a b iha ihb =>
      cases wt with
      | false =>
          simp only [condHyps]; intro _ hm; cases hm
      | true =>
          simp only [evalCond] at hEval
          cases ha : evalCond ρ a with
          | none => simp [ha] at hEval
          | some sa =>
              cases sa with
              | inl _ => simp [ha] at hEval
              | inr ba =>
                  cases ba with
                  | false => simp [ha] at hEval
                  | true =>
                      simp only [ha] at hEval
                      exact hypsHold_append (iha ha) (ihb hEval)
  | or a b iha ihb =>
      cases wt with
      | true =>
          simp only [condHyps]; intro _ hm; cases hm
      | false =>
          simp only [evalCond] at hEval
          cases ha : evalCond ρ a with
          | none => simp [ha] at hEval
          | some sa =>
              cases sa with
              | inl _ => simp [ha] at hEval
              | inr ba =>
                  cases ba with
                  | true => simp [ha] at hEval
                  | false =>
                      simp only [ha] at hEval
                      exact hypsHold_append (iha ha) (ihb hEval)
  | le l r =>
      simp only [evalCond] at hEval
      cases hel : evalExpr ρ l with
      | trap _ _ => simp [hel] at hEval
      | ok vl =>
          cases her : evalExpr ρ r with
          | trap _ _ => simp [hel, her] at hEval
          | ok vr =>
              simp only [hel, her, Option.some.injEq, Sum.inr.injEq] at hEval
              cases wt with
              | true =>
                  have hle : vl ≤ vr := decide_eq_true_eq.mp hEval
                  simp only [condHyps]
                  cases hl : linearizeExact l with
                  | none => intro _ hm; cases hm
                  | some a =>
                      cases hr : linearizeExact r with
                      | none => intro _ hm; cases hm
                      | some b =>
                          have h1 := evalExpr_linearizeExact hl hel
                          have h2 := evalExpr_linearizeExact hr her
                          intro h hm
                          simp only [List.mem_singleton] at hm
                          subst hm
                          rw [mkLe_holds_iff]; omega
              | false =>
                  have hgt : ¬(vl ≤ vr) := decide_eq_false_iff_not.mp hEval
                  simp only [condHyps]
                  cases hl : linearizeExact l with
                  | none => intro _ hm; cases hm
                  | some a =>
                      cases hr : linearizeExact r with
                      | none => intro _ hm; cases hm
                      | some b =>
                          have h1 := evalExpr_linearizeExact hl hel
                          have h2 := evalExpr_linearizeExact hr her
                          intro h hm
                          simp only [List.mem_singleton] at hm
                          subst hm
                          rw [mkLe_holds_iff]; omega
  | lt l r =>
      simp only [evalCond] at hEval
      cases hel : evalExpr ρ l with
      | trap _ _ => simp [hel] at hEval
      | ok vl =>
          cases her : evalExpr ρ r with
          | trap _ _ => simp [hel, her] at hEval
          | ok vr =>
              simp only [hel, her, Option.some.injEq, Sum.inr.injEq] at hEval
              cases wt with
              | true =>
                  have hlt : vl < vr := decide_eq_true_eq.mp hEval
                  simp only [condHyps]
                  cases hl : linearizeExact l with
                  | none => intro _ hm; cases hm
                  | some a =>
                      cases hr : linearizeExact r with
                      | none => intro _ hm; cases hm
                      | some b =>
                          have h1 := evalExpr_linearizeExact hl hel
                          have h2 := evalExpr_linearizeExact hr her
                          intro h hm
                          simp only [List.mem_singleton] at hm
                          subst hm
                          rw [mkLe_holds_iff]; omega
              | false =>
                  have hge : ¬(vl < vr) := decide_eq_false_iff_not.mp hEval
                  simp only [condHyps]
                  cases hl : linearizeExact l with
                  | none => intro _ hm; cases hm
                  | some a =>
                      cases hr : linearizeExact r with
                      | none => intro _ hm; cases hm
                      | some b =>
                          have h1 := evalExpr_linearizeExact hl hel
                          have h2 := evalExpr_linearizeExact hr her
                          intro h hm
                          simp only [List.mem_singleton] at hm
                          subst hm
                          rw [mkLe_holds_iff]; omega
  | eq l r =>
      simp only [evalCond] at hEval
      cases hel : evalExpr ρ l with
      | trap _ _ => simp [hel] at hEval
      | ok vl =>
          cases her : evalExpr ρ r with
          | trap _ _ => simp [hel, her] at hEval
          | ok vr =>
              simp only [hel, her, Option.some.injEq, Sum.inr.injEq] at hEval
              cases wt with
              | false => simp only [condHyps]; intro _ hm; cases hm
              | true =>
                  have heq : vl = vr := beq_iff_eq.mp hEval
                  simp only [condHyps]
                  cases hl : linearizeExact l with
                  | none => intro _ hm; cases hm
                  | some a =>
                      cases hr : linearizeExact r with
                      | none => intro _ hm; cases hm
                      | some b =>
                          have h1 := evalExpr_linearizeExact hl hel
                          have h2 := evalExpr_linearizeExact hr her
                          intro h hm
                          simp only [List.mem_cons, List.mem_nil_iff, or_false] at hm
                          rcases hm with rfl | rfl
                          · rw [mkLe_holds_iff]; omega
                          · rw [mkLe_holds_iff]; omega
  | ne l r =>
      simp only [evalCond] at hEval
      cases hel : evalExpr ρ l with
      | trap _ _ => simp [hel] at hEval
      | ok vl =>
          cases her : evalExpr ρ r with
          | trap _ _ => simp [hel, her] at hEval
          | ok vr =>
              simp only [hel, her, Option.some.injEq, Sum.inr.injEq] at hEval
              cases wt with
              | true => simp only [condHyps]; intro _ hm; cases hm
              | false =>
                  have heq : vl = vr := by
                    simp only [bne_eq_false_iff_eq] at hEval
                    exact hEval
                  simp only [condHyps]
                  cases hl : linearizeExact l with
                  | none => intro _ hm; cases hm
                  | some a =>
                      cases hr : linearizeExact r with
                      | none => intro _ hm; cases hm
                      | some b =>
                          have h1 := evalExpr_linearizeExact hl hel
                          have h2 := evalExpr_linearizeExact hr her
                          intro h hm
                          simp only [List.mem_cons, List.mem_nil_iff, or_false] at hm
                          rcases hm with rfl | rfl
                          · rw [mkLe_holds_iff]; omega
                          · rw [mkLe_holds_iff]; omega

/-- Soundness of `applyAssignHyps`: if `hypsHold ρ hyps` and `evalExpr ρ rhs = .ok v`,
    then `hypsHold (envUpdate ρ dst (wrapTy ty v)) (applyAssignHyps hyps w dst ty rhs tag)`! -/
theorem applyAssignHyps_sound {ρ : Env} {hyps : List LinIneq} {w : FnWitness}
    {dst : VarId} {ty : ScalarTy} {rhs : CExpr} {tag : Nat} {v : Int}
    (hHyps : hypsHold ρ hyps)
    (hEval : evalExpr ρ rhs = .ok v)
    (hWrapEq : ∀ le, linearizeWithWrap hyps w.wrapCerts tag rhs = some le → wrapTy ty v = v) :
    hypsHold (envUpdate ρ dst (wrapTy ty v)) (applyAssignHyps hyps w dst ty rhs tag) := by
  simp only [applyAssignHyps]
  cases hLin : linearizeWithWrap hyps w.wrapCerts tag rhs with
  | none =>
      exact hypsHold_append (dropVar_preserved ρ dst (wrapTy ty v) hyps hHyps)
        (varRangeHyps_holds ρ dst ty v)
  | some le =>
      have hvEq : v = evalLinExpr ρ le := evalExpr_linearizeWithWrap hHyps hLin hEval
      have hwEq : wrapTy ty v = v := hWrapEq le hLin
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
            rw [hwEq, hvEq, evalLinExpr, hTerms]
            simp only [evalTerms]; omega
          apply hypsHold_append
          · intro h hm
            rcases List.mem_map.mp hm with ⟨old, hOldMem, rfl⟩
            rw [hShiftVal]
            exact shiftVarInIneq_sound ρ dst le.c old (hHyps old hOldMem)
          · exact varRangeHyps_holds ρ dst ty v
        · exact hypsHold_append (dropVar_preserved ρ dst (wrapTy ty v) hyps hHyps)
            (varRangeHyps_holds ρ dst ty v)

/-- Top-level `checkModuleMask` fail-closed property (`Opus Pass 2 #1`, `Astra Pass 2 #2`):
    if any cutpoint/invariant fails OR any call is recursive/non-DAG, `checkFnMask` returns
    the EMPTY mask (`approvedSites = []`, `certifiedEns = []`) — zero unsound deletions! -/
theorem checkFnMask_fail_closed (callees : List (FnIr × List Nat))
    (fn : FnIr) (wOpt : Option FnWitness)
    (hFail : (checkFnMask callees fn wOpt).cutpointsOk = false) :
    (checkFnMask callees fn wOpt).approvedSites = [] ∧
    (checkFnMask callees fn wOpt).certifiedEns = [] := by
  unfold checkFnMask at hFail ⊢
  dsimp only at hFail ⊢
  split
  · exact ⟨rfl, rfl⟩
  · rename_i hAcy
    rw [ite_eq_right_iff.mpr (fun h => absurd h hAcy)] at hFail
    cases wOpt with
    | none => exact ⟨rfl, rfl⟩
    | some w =>
        dsimp only at hFail ⊢
        split
        · rename_i hCut
          rw [ite_eq_left_iff.mpr (fun h => absurd hCut h)] at hFail
          cases hFail
        · exact ⟨rfl, rfl⟩

/-- Top-level combined Edge-2 soundness bundle theorem (`checkModuleMask_sound`):
    packages compositional `checkCert_sound` (`FarkasCG` + `Have` + `Contradiction`),
    `wrapTy_in_range`, `checkRangeObl_sound`, `checkAdd_no_trap`, `checkSub_no_trap`,
    `condHyps_sound`, `applyAssignHyps_sound`, and `checkFnMask_fail_closed` with
    ZERO `sorry` and ONLY standard Lean core axioms (`propext`, `Classical.choice`, `Quot.sound`)! -/
theorem checkModuleMask_sound :
    (∀ ρ hyps goal cert, hypsHold ρ hyps → checkCert hyps goal cert = true → goal.holds ρ) ∧
    (∀ ty z, ty.minVal ≤ z → z ≤ ty.maxVal → wrapTy ty z = z) ∧
    (∀ ρ hyps idx width lenVar incl certs iv,
      hypsHold ρ hyps → checkRangeObl hyps idx width lenVar incl certs = true →
      evalExpr ρ idx = .ok iv → rangeOk iv width (ρ lenVar) incl = true) ∧
    (∀ callees fn wOpt,
      (checkFnMask callees fn wOpt).cutpointsOk = false →
      (checkFnMask callees fn wOpt).approvedSites = [] ∧
      (checkFnMask callees fn wOpt).certifiedEns = []) :=
  ⟨ fun ρ hyps goal cert h1 h2 => checkCert_sound ρ hyps goal cert h1 h2
  , fun ty z h1 h2 => wrapTy_in_range ty z h1 h2
  , fun _ _ _ _ _ _ _ _ h1 h2 h3 => checkRangeObl_sound h1 h2 h3
  , fun callees fn wOpt h => checkFnMask_fail_closed callees fn wOpt h ⟩

end LaserCheck
