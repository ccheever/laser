-- Laser v2 Edge-2 Statement-Helper Lemmas & Call Postcondition Soundness (`LLP 0019.000 §1.1`).
-- Zero `sorry`, zero `native_decide`, zero `@[extern]`/`@[implemented_by]`, standard 3 Lean axioms!
--
-- @ref LLP 0019.000#11-step-50--oracle-indexed-big-step-soundness-over-checkir--co-evolved-checkerproducer — StmtHelpers.lean

import LaserCheck.Syntax
import LaserCheck.Farkas
import LaserCheck.Semantics
import LaserCheck.Checker
import LaserCheck.Soundness
import LaserCheck.ExprSoundness
import LaserCheck.BigStepSoundness

namespace LaserCheck

def StmtSafe (fn : FnIr) (w : FnWitness) (breakCut contCut : Option CutId)
    (contShift : Option (VarId × ScalarTy × Int)) (approvedModSites : List SiteId)
    (res : BlockCheckRes) : StmtOut → Prop
  | .trap (some sid) _ => sid ∉ approvedModSites
  | .next _ ρ'         => hypsHold ρ' res.postHyps
  | .brk _ ρ'          => ∀ bc, breakCut = some bc → hypsHold ρ' (lookupCut w bc)
  | .cont _ ρ'         => ∀ cc, contCut = some cc → contHolds contShift ρ' (lookupCut w cc)
  | .ret rv _ ρ'       => (fn.retTy.isSome = true → rv = none → res.ensOk = []) ∧
                          (∀ ei ∈ res.ensOk, ensuresHolds fn ei rv ρ')
  | .trap none _       => True

def SitesBound (scopeSites approvedModSites localApproved : List SiteId) : Prop :=
  ∀ s, s ∈ scopeSites → s ∈ approvedModSites → s ∈ localApproved

theorem trap_not_mod {sub modS locSub : List SiteId} {sid : SiteId}
    (hB : SitesBound sub modS locSub) (hIn : sid ∈ sub) (hNot : sid ∉ locSub) :
    sid ∉ modS :=
  fun hm => hNot (hB sid hIn hm)

theorem exprVars_not_mem_linearize {e : CExpr} {le : LinExpr} {v : VarId}
    (hLin : linearizeExact e = some le) (hNot : v ∉ exprVars e) :
    le.terms.any (fun (u, c) => u == v && c != 0) = false := by
  induction e generalizing le with
  | lit _ _ =>
      simp only [linearizeExact, Option.some.injEq] at hLin; subst hLin; rfl
  | var id _ =>
      simp only [linearizeExact, Option.some.injEq] at hLin; subst hLin
      simp only [exprVars, List.mem_singleton] at hNot
      simp only [List.any_cons, List.any_nil, Bool.or_false, Bool.and_eq_false_iff, beq_eq_false_iff_ne]
      exact Or.inl (Ne.symm hNot)
  | neg _ _ _ | cast _ _ | «opaque» _ => simp [linearizeExact] at hLin
  | bin _ op l r _ ihl ihr =>
      simp only [exprVars, List.mem_append, not_or] at hNot
      cases op <;> simp only [linearizeExact] at hLin
      case add =>
        cases hl : linearizeExact l with
        | none => simp [hl] at hLin
        | some a =>
            cases hr : linearizeExact r with
            | none => simp [hl, hr] at hLin
            | some b =>
                simp only [hl, hr, Option.some.injEq] at hLin; subst hLin
                simp only [LinExpr.add, List.any_append, Bool.or_eq_false_iff]
                exact ⟨ihl hl hNot.1, ihr hr hNot.2⟩
      case sub =>
        cases hl : linearizeExact l with
        | none => simp [hl] at hLin
        | some a =>
            cases hr : linearizeExact r with
            | none => simp [hl, hr] at hLin
            | some b =>
                simp only [hl, hr, Option.some.injEq] at hLin; subst hLin
                simp only [LinExpr.sub, LinExpr.add, LinExpr.neg, List.any_append, Bool.or_eq_false_iff]
                refine ⟨ihl hl hNot.1, ?_⟩
                have hb := ihr hr hNot.2
                rw [List.any_eq_false] at hb ⊢
                intro p hp
                rcases List.mem_map.mp hp with ⟨⟨u, c⟩, hMem, rfl⟩
                have hNeg := hb (u, c) hMem
                simp only [Bool.and_eq_true, beq_iff_eq, bne_iff_ne] at hNeg ⊢
                intro ⟨hu, hnc⟩; exact hNeg ⟨hu, fun hc => hnc (by simp [hc])⟩
      all_goals contradiction

theorem evalTerms_envUpdate_not_mem' (ρ : Env) (v : VarId) (val : Int)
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

theorem evalExpr_linearize_no_advance {o1 o2 : Oracle} {ρ : Env} {e : CExpr} {le : LinExpr} {v : Int}
    (hLin : linearizeExact e = some le) (hEval : evalExpr o1 ρ e = .ok v o2) :
    o2 = o1 := by
  induction e generalizing o1 o2 le v with
  | lit _ _ | var _ _ => simp only [evalExpr, EvalRes.ok.injEq] at hEval; exact hEval.2.symm
  | neg _ _ _ | cast _ _ | «opaque» _ => simp [linearizeExact] at hLin
  | bin _ op l r _ ihl ihr =>
      cases op <;> simp only [linearizeExact] at hLin
      case add | sub =>
        cases hl : linearizeExact l with
        | none => simp [hl] at hLin
        | some a =>
            cases hr : linearizeExact r with
            | none => simp [hl, hr] at hLin
            | some b =>
                simp only [evalExpr] at hEval
                cases hel : evalExpr o1 ρ l with
                | trap _ _ => simp [hel] at hEval
                | ok al oM =>
                    cases her : evalExpr oM ρ r with
                    | trap _ _ => simp [hel, her] at hEval
                    | ok ar oE =>
                        simp only [hel, her] at hEval
                        split at hEval
                        · simp only [EvalRes.ok.injEq] at hEval
                          rw [← hEval.2, ihr hr her, ihl hl hel]
                        · contradiction
      all_goals contradiction

theorem evalExpr_linearize_oracle_indep {o1 o2 : Oracle} {ρ : Env} {e : CExpr} {le : LinExpr} {v : Int}
    (hLin : linearizeExact e = some le) (hEval : evalExpr o1 ρ e = .ok v o1) :
    evalExpr o2 ρ e = .ok v o2 := by
  induction e generalizing le v with
  | lit _ _ | var _ _ =>
      simp only [evalExpr, EvalRes.ok.injEq] at hEval ⊢; exact ⟨hEval.1, trivial⟩
  | neg _ _ _ | cast _ _ | «opaque» _ => simp [linearizeExact] at hLin
  | bin _ op l r _ ihl ihr =>
      cases op <;> simp only [linearizeExact] at hLin
      case add | sub =>
        cases hl : linearizeExact l with
        | none => simp [hl] at hLin
        | some a =>
            cases hr : linearizeExact r with
            | none => simp [hl, hr] at hLin
            | some b =>
                simp only [evalExpr] at hEval ⊢
                cases hel : evalExpr o1 ρ l with
                | trap _ _ => simp [hel] at hEval
                | ok al oMid =>
                    have hMidEq := evalExpr_linearize_no_advance hl hel
                    subst hMidEq
                    cases her : evalExpr oMid ρ r with
                    | trap _ _ => simp [hel, her] at hEval
                    | ok ar oEnd =>
                        have hEndEq := evalExpr_linearize_no_advance hr her
                        subst hEndEq
                        simp only [hel, her] at hEval
                        rw [ihl hl hel]; dsimp only
                        rw [ihr hr her]; dsimp only
                        split at hEval
                        · rename_i hIb; simp only [hIb, ↓reduceIte, EvalRes.ok.injEq] at hEval ⊢
                          exact ⟨hEval.1, trivial⟩
                        · contradiction
      all_goals contradiction

theorem calleeLenParamGoals_sound {o o1 : Oracle} {ρ : Env} {hyps : List LinIneq}
    {params : List (VarId × ScalarTy)} {lenParams : List (VarId × Int)}
    {args : List CExpr} {vals : List Int} {goals : List LinIneq}
    (hHyps : hypsHold ρ hyps)
    (hND : paramsNoDup params = true)
    (hEval : evalArgs o ρ args = .inr (vals, o1))
    (hLen : params.length = vals.length)
    (hGoals : calleeLenParamGoals hyps params args lenParams = some goals)
    (hHold : hypsHold ρ goals)
    (hLpsInParams : ∀ lv ml, (lv, ml) ∈ lenParams → (lv, .u32) ∈ params) :
    lenParamsOk (bindCalleeParams params vals (fun _ => 0)) lenParams = true := by
  have hPvar := bindCalleeParams_varRangeHyps params vals (fun _ => 0) hLen hND
  induction lenParams generalizing goals with
  | nil => rfl
  | cons hd tl ih =>
      rcases hd with ⟨lv, ml⟩
      have hLvBounds : 0 ≤ bindCalleeParams params vals (fun _ => 0) lv ∧
          bindCalleeParams params vals (fun _ => 0) lv ≤ 4294967295 := by
        have hInP := hLpsInParams lv ml (List.mem_cons_self ..)
        have h1 : ({ terms := [(lv, -1)], rhs := -ScalarTy.u32.minVal } : LinIneq) ∈
            (params.map (fun (v, ty) => varRangeHyps v ty)).flatten := by
          refine List.mem_flatten.mpr ⟨varRangeHyps lv .u32, List.mem_map.mpr ⟨(lv, .u32), hInP, rfl⟩, ?_⟩
          simp [varRangeHyps]
        have h2 : ({ terms := [(lv, 1)], rhs := ScalarTy.u32.maxVal } : LinIneq) ∈
            (params.map (fun (v, ty) => varRangeHyps v ty)).flatten := by
          refine List.mem_flatten.mpr ⟨varRangeHyps lv .u32, List.mem_map.mpr ⟨(lv, .u32), hInP, rfl⟩, ?_⟩
          simp [varRangeHyps]
        have hp1 := hPvar _ h1; have hp2 := hPvar _ h2
        simp only [LinIneq.holds, evalTerms, ScalarTy.minVal, ScalarTy.maxVal] at hp1 hp2
        omega
      simp only [calleeLenParamGoals] at hGoals
      by_cases hGe : ml ≥ 4294967295
      · simp only [hGe, ↓reduceIte] at hGoals
        simp only [lenParamsOk, List.all_cons, Bool.and_eq_true, decide_eq_true_eq]
        exact ⟨⟨hLvBounds.1, by omega⟩, ih hGoals hHold (fun v m hm => hLpsInParams v m (List.mem_cons_of_mem _ hm))⟩
      · simp only [hGe, ↓reduceIte] at hGoals
        cases hSub : substIneq hyps params args { terms := [(lv, 1)], rhs := ml } with
        | none => rw [hSub] at hGoals; contradiction
        | some gHi =>
            cases hRest : calleeLenParamGoals hyps params args tl with
            | none => rw [hSub, hRest] at hGoals; contradiction
            | some rest =>
                rw [hSub, hRest] at hGoals
                simp only [Option.some.injEq] at hGoals; subst hGoals
                have hgHiHold : gHi.holds ρ := hHold gHi (List.mem_cons_self ..)
                have hCalleeHi := (substIneq_iff hHyps hND hEval hSub (fun _ => 0)).mp hgHiHold
                simp only [LinIneq.holds, evalTerms] at hCalleeHi
                simp only [lenParamsOk, List.all_cons, Bool.and_eq_true, decide_eq_true_eq]
                exact ⟨⟨hLvBounds.1, by omega⟩,
                  ih hRest (fun h hm => hHold h (List.mem_cons_of_mem _ hm))
                    (fun v m hm => hLpsInParams v m (List.mem_cons_of_mem _ hm))⟩

theorem substAllReqs_sound {o o1 : Oracle} {ρ : Env} {hyps : List LinIneq}
    {params : List (VarId × ScalarTy)} {args : List CExpr} {vals : List Int}
    {reqs subs : List LinIneq}
    (hHyps : hypsHold ρ hyps)
    (hND : paramsNoDup params = true)
    (hEval : evalArgs o ρ args = .inr (vals, o1))
    (hMap : substAllReqs hyps params args reqs = some subs)
    (hHold : hypsHold ρ subs) :
    reqs.all (fun r => decide (evalTerms (bindCalleeParams params vals (fun _ => 0)) r.terms ≤ r.rhs)) = true := by
  induction reqs generalizing subs with
  | nil => rfl
  | cons r rtl ih =>
      simp only [substAllReqs] at hMap
      cases hS : substIneq hyps params args r with
      | none => rw [hS] at hMap; contradiction
      | some sr =>
          cases hRest : substAllReqs hyps params args rtl with
          | none => rw [hS, hRest] at hMap; contradiction
          | some srest =>
              rw [hS, hRest] at hMap
              simp only [Option.some.injEq] at hMap; subst hMap
              simp only [List.all_cons, Bool.and_eq_true, decide_eq_true_eq]
              have hrHold := (substIneq_iff hHyps hND hEval hS (fun _ => 0)).mp (hHold sr (List.mem_cons_self ..))
              exact ⟨hrHold, ih hRest (fun h hm => hHold h (List.mem_cons_of_mem _ hm))⟩

theorem evalArgs_length {o o1 : Oracle} {ρ : Env} {args : List CExpr} {vals : List Int}
    (h : evalArgs o ρ args = .inr (vals, o1)) : vals.length = args.length := by
  induction args generalizing o o1 vals with
  | nil => simp [evalArgs] at h; rcases h with ⟨rfl, _⟩; rfl
  | cons a atl ih =>
      simp only [evalArgs] at h
      cases ha : evalExpr o ρ a with
      | trap _ _ => rw [ha] at h; contradiction
      | ok va oM =>
          rw [ha] at h; dsimp only at h
          cases hR : evalArgs oM ρ atl with
          | inl _ => rw [hR] at h; contradiction
          | inr pr =>
              rcases pr with ⟨vtl, oE⟩
              rw [hR] at h; simp only [Sum.inr.injEq, Prod.mk.injEq] at h
              rcases h with ⟨rfl, rfl⟩
              simp [ih hR]

theorem substIneq_ensures_sound {o o1 : Oracle} {ρ ρPost : Env} {hyps : List LinIneq}
    {params : List (VarId × ScalarTy)} {args : List CExpr} {vals : List Int}
    {d rvId : VarId} {rty : ScalarTy} {retVal : Int} {ineq sub : LinIneq}
    (hHyps : hypsHold ρ hyps)
    (hND : paramsNoDup ((rvId, rty) :: params) = true)
    (hEval : evalArgs o ρ args = .inr (vals, o1))
    (hDstVal : ρPost d = wrapTy rty retVal)
    (hArgsAg : ∀ a ∈ args, ∀ v ∈ exprVars a, ρPost v = ρ v)
    (hDstNotInArgs : ∀ a ∈ args, d ∉ exprVars a)
    (hSub : substIneq (dropVar d hyps ++ varRangeHyps d rty) ((rvId, rty) :: params) (.var d rty :: args) ineq = some sub) :
    ineq.holds (envUpdate (bindCalleeParams params vals (fun _ => 0)) rvId (wrapTy rty retVal)) →
    sub.holds ρPost := by
  intro hIn
  let ρMix := envUpdate ρ d (wrapTy rty retVal)
  have hHypsMix : hypsHold ρMix (dropVar d hyps ++ varRangeHyps d rty) :=
    hypsHold_append (dropVar_preserved ρ d _ hyps hHyps) (varRangeHyps_holds ρ d rty retVal)
  have hArgsMix : ∀ a ∈ args, ∀ v ∈ exprVars a, ρMix v = ρ v := by
    intro a ha v hv
    simp only [ρMix, envUpdate, beq_iff_eq, ite_eq_right_iff]
    intro hEq; exact absurd (hEq ▸ hv) (hDstNotInArgs a ha)
  have hEvalMix : evalArgs o ρMix (.var d rty :: args) = .inr (wrapTy rty retVal :: vals, o1) := by
    simp only [evalArgs, evalExpr, ρMix, envUpdate, beq_self_eq_true, ↓reduceIte]
    have hE : evalArgs o ρMix args = .inr (vals, o1) := by
      have hAg : ∀ a ∈ args, ∀ v ∈ exprVars a, ρMix v = ρ v := hArgsMix
      clear hDstNotInArgs hHypsMix hIn hSub hArgsAg hDstVal hND hHyps hArgsMix
      induction args generalizing o vals with
      | nil => exact hEval
      | cons a atl ih =>
          have ha : evalExpr o ρMix a = evalExpr o ρ a := evalExpr_env_agree (hAg a (List.mem_cons_self ..))
          simp only [evalArgs, ha] at hEval ⊢
          cases hEv : evalExpr o ρ a with
          | trap _ _ => rw [hEv] at hEval; contradiction
          | ok va oM =>
              rw [hEv] at hEval; dsimp only at hEval ⊢
              cases hR : evalArgs oM ρ atl with
              | inl _ => rw [hR] at hEval; contradiction
              | inr pr =>
                  rcases pr with ⟨vtl, oE⟩
                  rw [hR] at hEval; simp only [Sum.inr.injEq, Prod.mk.injEq] at hEval
                  rcases hEval with ⟨rfl, rfl⟩
                  rw [ih hR (fun b hb => hAg b (List.mem_cons_of_mem _ hb))]
    rw [hE]
  have hMixHolds : sub.holds ρMix := by
    have hIff := substIneq_iff hHypsMix hND hEvalMix hSub (fun _ => 0)
    have hBindEq : bindCalleeParams ((rvId, rty) :: params) (wrapTy rty retVal :: vals) (fun _ => 0) =
        envUpdate (bindCalleeParams params vals (fun _ => 0)) rvId (wrapTy rty retVal) := by
      simp only [paramsNoDup, List.map_cons] at hND
      have ⟨hRvNot, _⟩ := listNoDup_cons hND
      have hW := wrapTy_inBounds rty retVal
      have hWIdem : wrapTy rty (wrapTy rty retVal) = wrapTy rty retVal :=
        wrapTy_in_range rty _ hW.1 hW.2
      funext u
      simp only [bindCalleeParams, hWIdem]
      by_cases hu : u = rvId
      · subst hu
        rw [bindCalleeParams_not_mem params vals _ u hRvNot]
        simp [envUpdate]
      · simp only [envUpdate, beq_false_of_ne hu, Bool.false_eq_true, ↓reduceIte]
        clear hIn hIff hEvalMix hArgsMix hHypsMix hSub hArgsAg hDstVal hHyps hEval hW hWIdem
        have hUpd : ∀ (ps : List (VarId × ScalarTy)) (vs : List Int) (e1 e2 : Env),
            (∀ w, w ≠ rvId → e1 w = e2 w) → bindCalleeParams ps vs e1 u = bindCalleeParams ps vs e2 u := by
          intro ps
          induction ps with
          | nil => intro _ e1 e2 hEq; exact hEq u hu
          | cons hd ptl ih =>
              rcases hd with ⟨p, pty⟩
              intro vs e1 e2 hEq
              cases vs with
              | nil => exact hEq u hu
              | cons val vtl =>
                  simp only [bindCalleeParams]
                  apply ih vtl
                  intro w hw
                  simp only [envUpdate]
                  split
                  · rfl
                  · exact hEq w hw
        exact hUpd params vals _ _ (fun w hw => by simp [envUpdate, beq_false_of_ne hw])
    rw [hBindEq] at hIff
    exact hIff.mpr hIn
  have hSubTermsAg : ∀ p ∈ sub.terms, p.2 = 0 ∨ ρPost p.1 = ρMix p.1 := by
    simp only [substIneq] at hSub
    split at hSub
    · contradiction
    · have hGoVars : ∀ (ts accT : List (VarId × Int)) (accC : Int) (out : LinIneq),
          (∀ p ∈ accT, p.2 = 0 ∨ ρPost p.1 = ρMix p.1) →
          substIneq.go (dropVar d hyps ++ varRangeHyps d rty) ((rvId, rty) :: params) (.var d rty :: args) ineq ts accT accC = some out →
          ∀ p ∈ out.terms, p.2 = 0 ∨ ρPost p.1 = ρMix p.1 := by
        intro ts
        induction ts with
        | nil =>
            intro accT accC out hAcc hG
            simp only [substIneq.go, Option.some.injEq] at hG; subst hG; exact hAcc
        | cons hd tl ih =>
            intro accT accC out hAcc hG
            rcases hd with ⟨v, k⟩
            simp only [substIneq.go] at hG
            split at hG
            · exact ih accT accC out hAcc hG
            · simp only [List.zip_cons_cons] at hG
              cases hF : List.find? (fun x => x.1.1 == v) (((rvId, rty), CExpr.var d rty) :: params.zip args) with
              | none => rw [hF] at hG; contradiction
              | some pair =>
                  rcases pair with ⟨⟨p, pty⟩, argE⟩
                  rw [hF] at hG; dsimp only at hG
                  split at hG
                  · rename_i hFitsArg
                    cases hLin : linearizeExact argE with
                    | none => simp [hLin] at hG
                    | some le =>
                        simp only [hLin] at hG
                        have hInZip := List.mem_of_find?_eq_some hF
                        have hArgMem : argE = .var d rty ∨ argE ∈ args := by
                          simp only [List.mem_cons] at hInZip
                          rcases hInZip with hEq | hInTl
                          · exact Or.inl (Prod.mk.inj hEq).2
                          · exact Or.inr (List.of_mem_zip hInTl).2
                        have hLeAg : ∀ q ∈ le.terms, ρPost q.1 = ρMix q.1 := by
                          have hSubVars : ∀ q ∈ le.terms, q.1 ∈ exprVars argE := by
                            clear hFitsArg hArgMem hInZip hG hF hAcc hMixHolds hEvalMix hArgsMix hHypsMix hSub hIn
                            induction argE generalizing le with
                            | lit _ _ => simp only [linearizeExact, Option.some.injEq] at hLin; subst hLin; intro _ h; cases h
                            | var id _ =>
                                simp only [linearizeExact, Option.some.injEq] at hLin; subst hLin
                                intro q hq; simp only [List.mem_singleton] at hq; subst hq; simp [exprVars]
                            | neg _ _ _ | cast _ _ | «opaque» _ => simp [linearizeExact] at hLin
                            | bin _ op l r _ ihl ihr =>
                                cases op <;> simp only [linearizeExact] at hLin
                                case add =>
                                  cases hl : linearizeExact l <;> cases hr : linearizeExact r <;> simp only [hl, hr] at hLin
                                  · contradiction
                                  · contradiction
                                  · contradiction
                                  · simp only [Option.some.injEq] at hLin; subst hLin
                                    intro q hq; simp only [LinExpr.add, List.mem_append, exprVars] at hq ⊢
                                    rcases hq with h1 | h2
                                    · exact Or.inl (ihl _ hl q h1)
                                    · exact Or.inr (ihr _ hr q h2)
                                case sub =>
                                  cases hl : linearizeExact l <;> cases hr : linearizeExact r <;> simp only [hl, hr] at hLin
                                  · contradiction
                                  · contradiction
                                  · contradiction
                                  · simp only [Option.some.injEq] at hLin; subst hLin
                                    intro q hq; simp only [LinExpr.sub, LinExpr.add, LinExpr.neg, List.mem_append, exprVars] at hq ⊢
                                    rcases hq with h1 | h2
                                    · exact Or.inl (ihl _ hl q h1)
                                    · rcases List.mem_map.mp h2 with ⟨q0, hq0, rfl⟩
                                      exact Or.inr (ihr _ hr q0 hq0)
                                all_goals contradiction
                          intro q hq
                          have hInE := hSubVars q hq
                          rcases hArgMem with rfl | hInA
                          · simp only [exprVars, List.mem_singleton] at hInE
                            rw [hInE, hDstVal]; simp [ρMix, envUpdate]
                          · rw [hArgsAg argE hInA q.1 hInE, hArgsMix argE hInA q.1 hInE]
                        apply ih _ _ out _ hG
                        intro q hq
                        rcases List.mem_append.mp hq with h1 | h2
                        · exact hAcc q h1
                        · rcases List.mem_map.mp h2 with ⟨q0, hq0, rfl⟩
                          exact Or.inr (hLeAg q0 hq0)
                  · contradiction
      exact hGoVars ineq.terms [] 0 sub (fun _ h => by cases h) hSub
  simp only [LinIneq.holds] at hMixHolds ⊢
  have hTermsEq : evalTerms ρPost sub.terms = evalTerms ρMix sub.terms := by
    clear hMixHolds
    generalize sub.terms = ts at hSubTermsAg ⊢
    induction ts with
    | nil => rfl
    | cons hd tl ih =>
        rcases hd with ⟨v, c⟩
        have hH := hSubTermsAg (v, c) (List.mem_cons_self ..)
        have hT := ih (fun p hp => hSubTermsAg p (List.mem_cons_of_mem _ hp))
        simp only [evalTerms, hT]
        rcases hH with rfl | hEq
        · simp
        · rw [hEq]
  rw [hTermsEq]; exact hMixHolds

def callNextEnv (o3 : Oracle) (ρHav : Env) (dst : Option VarId) (retTy : Option ScalarTy) : Env :=
  match dst, retTy with
  | some d, some rty => envUpdate ρHav d (wrapTy rty (o3.nextInt o3.step rty))
  | _, _ => ρHav

def callRetEnv (o3 : Oracle) (ρHav : Env) (dst : Option VarId) (rvOpt : Option Int) (retTy : Option ScalarTy) : Env :=
  match dst, rvOpt, retTy with
  | some d, some rv, some rty => envUpdate ρHav d (wrapTy rty rv)
  | some d, some rv, none => envUpdate ρHav d rv
  | some d, none, some rty => envUpdate ρHav d (wrapTy rty (o3.nextInt o3.step rty))
  | _, _, _ => ρHav

def callPostHyps (hyps : List LinIneq) (args : List CExpr) (dst : Option VarId)
    (havocs : List (VarId × Int × Int)) (cf : FnIr) (certEns : List Nat) : List LinIneq :=
  let havocked := havocs.foldl (fun hs x => dropVar x.1 hs ++ rangeHyps x.1 x.2.1 x.2.2) hyps
  let havockedWithDst :=
    match dst with
    | some d =>
        match cf.retTy with
        | some rty => dropVar d havocked ++ varRangeHyps d rty
        | none => dropVar d havocked
    | none => havocked
  let modVars := havocs.map Prod.fst ++ (match dst with | some d => [d] | none => [])
  let ensHyps :=
    if args.any (fun a => (exprVars a).any (fun v => modVars.contains v)) || !checkCalleeResultDistinct cf then []
    else match dst, cf.resultVar, cf.retTy with
      | some d, some rv, some rty =>
          (certEns.filterMap (fun idx => cf.ensures[idx]?)).filterMap (fun ineq =>
            substIneq (dropVar d hyps ++ varRangeHyps d rty) ((rv, rty) :: cf.params) (.var d rty :: args) ineq)
      | _, _, _ => []
  havockedWithDst ++ ensHyps

theorem callPostHyps_next_sound {o2 : Oracle} {ρ : Env} {hyps : List LinIneq}
    {args : List CExpr} {dst : Option VarId} {havocs : List (VarId × Int × Int)}
    {cf : FnIr} {certEns : List Nat}
    (hHyps : hypsHold ρ hyps)
    (hFallNil : cf.retTy.isSome = true → certEns = []) :
    hypsHold (callNextEnv (applyHavocs o2 ρ havocs).1 (applyHavocs o2 ρ havocs).2 dst cf.retTy)
      (callPostHyps hyps args dst havocs cf certEns) := by
  have hHavHold := applyHavocs_sound o2 ρ hyps havocs hHyps
  unfold callNextEnv callPostHyps
  apply hypsHold_append
  · cases dst with
    | none => exact hHavHold
    | some d =>
        cases cf.retTy with
        | none =>
            intro h hm; simp only [dropVar, List.mem_filter] at hm; exact hHavHold h hm.1
        | some rty =>
            exact hypsHold_append (dropVar_preserved _ d _ _ hHavHold) (varRangeHyps_holds _ d rty _)
  · by_cases hSkip : ((args.any fun a => (exprVars a).any fun v =>
        (havocs.map Prod.fst ++ match dst with | some d => [d] | none => []).contains v) || !checkCalleeResultDistinct cf) = true
    · simp only [hSkip, ↓reduceIte]; exact hypsHold_nil _
    · simp only [hSkip]
      cases dst with
      | none => exact hypsHold_nil _
      | some d =>
          cases cf.resultVar with
          | none => exact hypsHold_nil _
          | some rv =>
              cases hRt : cf.retTy with
              | none => exact hypsHold_nil _
              | some rty =>
                  have hNil : certEns = [] := hFallNil (by simp [hRt])
                  simp [hNil]; exact hypsHold_nil _

theorem callPostHyps_ret_sound {o o1 o2 : Oracle} {ρ ρRet : Env} {hyps : List LinIneq}
    {args : List CExpr} {vals : List Int} {dst : Option VarId}
    {havocs : List (VarId × Int × Int)} {cf : FnIr} {certEns : List Nat} {rvOpt : Option Int}
    (hHyps : hypsHold ρ hyps)
    (hA : evalArgs o ρ args = .inr (vals, o1))
    (hNoneNil : cf.retTy.isSome = true → rvOpt = none → certEns = [])
    (hEnsAll : ∀ ei ∈ certEns,
      ensuresHolds cf ei rvOpt ρRet ∧
      (∀ ineq, cf.ensures[ei]? = some ineq →
        ∀ p ∈ ineq.terms, p.2 = 0 ∨ cf.resultVar = some p.1 ∨
          ρRet p.1 = bindCalleeParams cf.params vals (fun _ => 0) p.1)) :
    hypsHold (callRetEnv (applyHavocs o2 ρ havocs).1 (applyHavocs o2 ρ havocs).2 dst rvOpt cf.retTy)
      (callPostHyps hyps args dst havocs cf certEns) := by
  have hHavHold := applyHavocs_sound o2 ρ hyps havocs hHyps
  let o3 := (applyHavocs o2 ρ havocs).1
  let ρHav := (applyHavocs o2 ρ havocs).2
  unfold callRetEnv callPostHyps
  apply hypsHold_append
  · cases dst with
    | none =>
        cases rvOpt <;> cases cf.retTy <;> exact hHavHold
    | some d =>
        cases rvOpt with
        | none =>
            cases cf.retTy with
            | none =>
                intro h hm; simp only [dropVar, List.mem_filter] at hm; exact hHavHold h hm.1
            | some rty =>
                exact hypsHold_append (dropVar_preserved _ d _ _ hHavHold) (varRangeHyps_holds _ d rty _)
        | some rv =>
            cases cf.retTy with
            | none =>
                exact dropVar_preserved _ d rv _ hHavHold
            | some rty =>
                exact hypsHold_append (dropVar_preserved _ d _ _ hHavHold) (varRangeHyps_holds _ d rty rv)
  · by_cases hSkip : ((args.any fun a => (exprVars a).any fun v =>
        (havocs.map Prod.fst ++ match dst with | some d => [d] | none => []).contains v) || !checkCalleeResultDistinct cf) = true
    · simp only [hSkip, ↓reduceIte]; exact hypsHold_nil _
    · simp only [hSkip]
      simp only [Bool.or_eq_true, Bool.not_eq_true', not_or] at hSkip
      rcases hSkip with ⟨hNoOverlap, hResDist⟩
      have hResDistT : checkCalleeResultDistinct cf = true := by
        cases hD : checkCalleeResultDistinct cf
        · exact absurd hD hResDist
        · rfl
      cases dst with
      | none => exact hypsHold_nil _
      | some d =>
          cases hRv : cf.resultVar with
          | none => exact hypsHold_nil _
          | some rvId =>
              cases hRt : cf.retTy with
              | none => exact hypsHold_nil _
              | some rty =>
                  cases rvOpt with
                  | none =>
                      have hNil : certEns = [] := hNoneNil (by simp [hRt]) rfl
                      simp [hNil]; exact hypsHold_nil _
                  | some retVal =>
                      intro h hm
                      rcases List.mem_filterMap.mp hm with ⟨ineq, hInKeep, hSub⟩
                      rcases List.mem_filterMap.mp hInKeep with ⟨ei, hEiMem, hEnsAt⟩
                      have ⟨hEnsH, hNoMut⟩ := hEnsAll ei hEiMem
                      simp only [ensuresHolds, hEnsAt, hRv, hRt] at hEnsH
                      have hArgsNoMod : ∀ a ∈ args, ∀ v ∈ exprVars a,
                          v ≠ d ∧ v ∉ havocs.map Prod.fst := by
                        intro a ha v hv
                        constructor
                        · intro hEq
                          apply hNoOverlap; rw [List.any_eq_true]
                          refine ⟨a, ha, List.any_eq_true.mpr ⟨v, hv, ?_⟩⟩
                          rw [List.contains_iff_mem]
                          exact List.mem_append_right _ (hEq ▸ List.mem_cons_self ..)
                        · intro hInH
                          apply hNoOverlap; rw [List.any_eq_true]
                          refine ⟨a, ha, List.any_eq_true.mpr ⟨v, hv, ?_⟩⟩
                          rw [List.contains_iff_mem]
                          exact List.mem_append_left _ hInH
                      have hArgsAg2 : ∀ a ∈ args, ∀ v ∈ exprVars a,
                          envUpdate ρHav d (wrapTy rty retVal) v = ρ v := by
                        intro a ha v hv
                        have ⟨hNeD, hNotH⟩ := hArgsNoMod a ha v hv
                        have hHavV := applyHavocs_preserves_not_mem o2 ρ havocs v hNotH
                        simp only [envUpdate, beq_false_of_ne hNeD, Bool.false_eq_true, ↓reduceIte]
                        exact hHavV
                      have hDstNotInArgs : ∀ a ∈ args, d ∉ exprVars a :=
                        fun a ha hd => (hArgsNoMod a ha d hd).1 rfl
                      have hNDExt : paramsNoDup ((rvId, rty) :: cf.params) = true := by
                        simp only [checkCalleeResultDistinct, hRv, Bool.and_eq_true, Bool.not_eq_true'] at hResDistT
                        simp only [paramsNoDup, List.map_cons, listNoDup, Bool.and_eq_true, Bool.not_eq_true']
                        exact ⟨hResDistT.2, hResDistT.1⟩
                      have hEnsOnEntry : ineq.holds (envUpdate (bindCalleeParams cf.params vals (fun _ => 0)) rvId (wrapTy rty retVal)) := by
                        simp only [LinIneq.holds] at hEnsH ⊢
                        have hTermsEq : evalTerms (envUpdate (bindCalleeParams cf.params vals (fun _ => 0)) rvId (wrapTy rty retVal)) ineq.terms =
                            evalTerms (envUpdate ρRet rvId (wrapTy rty retVal)) ineq.terms := by
                          have hAgTerms := hNoMut ineq hEnsAt
                          clear hEnsH hSub hNDExt hDstNotInArgs hArgsAg2 hArgsNoMod
                          generalize ineq.terms = ts at hAgTerms ⊢
                          induction ts with
                          | nil => rfl
                          | cons hd tl iht =>
                              rcases hd with ⟨v, c⟩
                              have hH := hAgTerms (v, c) (List.mem_cons_self ..)
                              have hT := iht (fun p hp => hAgTerms p (List.mem_cons_of_mem _ hp))
                              simp only [evalTerms, hT]
                              rcases hH with rfl | hRvEq | hEq
                              · simp
                              · simp only [hRv, Option.some.injEq] at hRvEq
                                subst hRvEq; simp [envUpdate]
                              · simp only [envUpdate]
                                split
                                · rfl
                                · rw [hEq]
                        rw [hTermsEq]; exact hEnsH
                      exact substIneq_ensures_sound hHyps hNDExt hA
                        (by simp [envUpdate]) hArgsAg2 hDstNotInArgs hSub hEnsOnEntry

end LaserCheck
