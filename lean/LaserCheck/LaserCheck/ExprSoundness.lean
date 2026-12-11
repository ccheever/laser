-- Laser v2 Edge-2 Mechanized Expression, Condition, & Site-Uniqueness Soundness
-- (`LLP 0019.000 §1.1 Stage 5.0d`).
-- Zero `sorry`, zero custom axioms (`propext`, `Classical.choice`, `Quot.sound` only!).
--
-- @ref LLP 0019.000#11-step-50--oracle-indexed-big-step-soundness-over-checkir--co-evolved-checkerproducer — ExprSoundness.lean

import LaserCheck.Syntax
import LaserCheck.Farkas
import LaserCheck.Semantics
import LaserCheck.Checker
import LaserCheck.Soundness

namespace LaserCheck

-- ---------------------------------------------------------------------------
-- 1. Site-Uniqueness & Site-Subset Lemmas (`listNoDup` + `collect*Sites`)
-- ---------------------------------------------------------------------------

theorem listNoDup_cons {x : SiteId} {xs : List SiteId}
    (h : listNoDup (x :: xs) = true) : x ∉ xs ∧ listNoDup xs = true := by
  simp only [listNoDup, Bool.and_eq_true, Bool.not_eq_true'] at h
  exact ⟨fun hm => by
    have hc : xs.contains x = true := List.contains_iff_mem.mpr hm
    rw [hc] at h; exact absurd h.1 (by decide), h.2⟩

theorem listNoDup_append {a b : List SiteId}
    (h : listNoDup (a ++ b) = true) :
    listNoDup a = true ∧ listNoDup b = true ∧ (∀ x, x ∈ a → x ∉ b) := by
  induction a with
  | nil => exact ⟨rfl, h, fun _ hm => by cases hm⟩
  | cons x xs ih =>
      simp only [List.cons_append] at h
      have ⟨hxNot, hTail⟩ := listNoDup_cons h
      have ⟨hA, hB, hDisj⟩ := ih hTail
      refine ⟨?_, hB, ?_⟩
      · simp only [listNoDup, Bool.and_eq_true, Bool.not_eq_true']
        refine ⟨?_, hA⟩
        cases hc : xs.contains x with
        | false => rfl
        | true =>
            have hm : x ∈ xs := List.contains_iff_mem.mp hc
            exact absurd (List.mem_append_left b hm) hxNot
      · intro y hy hyB
        rcases List.mem_cons.mp hy with rfl | hys
        · exact hxNot (List.mem_append_right xs hyB)
        · exact hDisj y hys hyB

theorem checkExprSites_bin_mem (hyps : List LinIneq) (w : FnWitness)
    (siteOpt : Option SiteId) (op : BinOp) (l r : CExpr) (ty : ScalarTy) (s : SiteId)
    (hs : s ∈ checkExprSites hyps w (.bin siteOpt op l r ty)) :
    (siteOpt = some s) ∨ s ∈ checkExprSites hyps w l ∨ s ∈ checkExprSites hyps w r := by
  simp only [checkExprSites] at hs
  cases siteOpt with
  | none =>
      simp only [] at hs
      rcases List.mem_append.mp hs with h1 | h2
      · exact Or.inr (Or.inl h1)
      · exact Or.inr (Or.inr h2)
  | some s0 =>
      have hPush : ∀ x ∈ s0 :: (checkExprSites hyps w l ++ checkExprSites hyps w r),
          some s0 = some x ∨ x ∈ checkExprSites hyps w l ∨ x ∈ checkExprSites hyps w r := by
        intro x hx
        rcases List.mem_cons.mp hx with rfl | hSub
        · exact Or.inl rfl
        · rcases List.mem_append.mp hSub with h1 | h2
          · exact Or.inr (Or.inl h1)
          · exact Or.inr (Or.inr h2)
      have hSubOnly : ∀ x ∈ checkExprSites hyps w l ++ checkExprSites hyps w r,
          some s0 = some x ∨ x ∈ checkExprSites hyps w l ∨ x ∈ checkExprSites hyps w r := by
        intro x hx
        rcases List.mem_append.mp hx with h1 | h2
        · exact Or.inr (Or.inl h1)
        · exact Or.inr (Or.inr h2)
      cases op
      case add | sub =>
        cases hL : linearizeExact l <;> cases hR : linearizeExact r <;> simp only [hL, hR] at hs
        · exact hSubOnly s hs
        · exact hSubOnly s hs
        · exact hSubOnly s hs
        · cases hC : lookupSiteCerts w s0 with
          | nil => simp only [hC] at hs; exact hSubOnly s hs
          | cons p1 r1 =>
              cases r1 with
              | nil => simp only [hC] at hs; exact hSubOnly s hs
              | cons p2 r2 =>
                  cases r2 with
                  | cons _ _ => simp only [hC] at hs; exact hSubOnly s hs
                  | nil =>
                      simp only [hC] at hs
                      split at hs
                      · exact hPush s hs
                      · exact hSubOnly s hs
      case div | rem =>
        cases hR : linearizeExact r with
        | none => simp only [hR] at hs; exact hSubOnly s hs
        | some _ =>
            cases hSg : ty.isSigned with
            | true => simp only [hR, hSg] at hs; exact hSubOnly s hs
            | false =>
                cases hC : lookupSiteCerts w s0 with
                | nil => simp only [hR, hSg, hC] at hs; exact hSubOnly s hs
                | cons p1 r1 =>
                    cases r1 with
                    | cons _ _ => simp only [hR, hSg, hC] at hs; exact hSubOnly s hs
                    | nil =>
                        simp only [hR, hSg, hC] at hs
                        split at hs
                        · exact hPush s hs
                        · exact hSubOnly s hs
      all_goals exact hSubOnly s hs

theorem checkExprSites_subset (hyps : List LinIneq) (w : FnWitness) (e : CExpr) :
    ∀ s ∈ checkExprSites hyps w e, s ∈ collectExprSites e := by
  induction e with
  | lit _ _ | var _ _ | «opaque» _ => intro _ h; cases h
  | cast inner _ ih => exact ih
  | neg siteOpt inner ty ih =>
      intro s hs
      simp only [checkExprSites] at hs
      simp only [collectExprSites]
      cases siteOpt with
      | none => exact ih s hs
      | some s0 =>
          cases hSg : ty.isSigned with
          | false => simp only [hSg] at hs; exact List.mem_cons_of_mem _ (ih s hs)
          | true =>
              cases hLin : linearizeExact inner with
              | none => simp only [hSg, hLin] at hs; exact List.mem_cons_of_mem _ (ih s hs)
              | some ie =>
                  cases hC : lookupSiteCerts w s0 with
                  | nil => simp only [hSg, hLin, hC] at hs; exact List.mem_cons_of_mem _ (ih s hs)
                  | cons pf rest =>
                      cases rest with
                      | cons _ _ => simp only [hSg, hLin, hC] at hs; exact List.mem_cons_of_mem _ (ih s hs)
                      | nil =>
                          simp only [hSg, hLin, hC] at hs
                          split at hs
                          · rcases List.mem_cons.mp hs with rfl | hSub
                            · exact List.mem_cons_self ..
                            · exact List.mem_cons_of_mem _ (ih s hSub)
                          · exact List.mem_cons_of_mem _ (ih s hs)
  | bin siteOpt op l r ty ihl ihr =>
      intro s hs
      rcases checkExprSites_bin_mem hyps w siteOpt op l r ty s hs with hEq | hL | hR
      · subst hEq; simp [collectExprSites]
      · simp only [collectExprSites]
        have hm := List.mem_append_left (collectExprSites r) (ihl s hL)
        cases siteOpt with | none => exact hm | some _ => exact List.mem_cons_of_mem _ hm
      · simp only [collectExprSites]
        have hm := List.mem_append_right (collectExprSites l) (ihr s hR)
        cases siteOpt with | none => exact hm | some _ => exact List.mem_cons_of_mem _ hm

theorem checkCondSites_subset (hyps : List LinIneq) (w : FnWitness) (c : Cond) :
    ∀ s ∈ checkCondSites hyps w c, s ∈ collectCondSites c := by
  induction c generalizing hyps with
  | boolLit _ | «opaque» => intro _ h; cases h
  | not c ih => exact ih hyps
  | and a b iha ihb =>
      intro s hs
      simp only [checkCondSites, collectCondSites, List.mem_append] at hs ⊢
      rcases hs with h1 | h2
      · exact Or.inl (iha hyps s h1)
      · exact Or.inr (ihb _ s h2)
  | or a b iha ihb =>
      intro s hs
      simp only [checkCondSites, collectCondSites, List.mem_append] at hs ⊢
      rcases hs with h1 | h2
      · exact Or.inl (iha hyps s h1)
      · exact Or.inr (ihb _ s h2)
  | le l r | lt l r | eq l r | ne l r =>
      intro s hs
      simp only [checkCondSites, collectCondSites, List.mem_append] at hs ⊢
      rcases hs with h1 | h2
      · exact Or.inl (checkExprSites_subset hyps w l s h1)
      · exact Or.inr (checkExprSites_subset hyps w r s h2)

theorem evalExpr_trap_mem_sites {o : Oracle} {ρ : Env} {e : CExpr} {sid : SiteId} {k : TrapKind}
    (hTrap : evalExpr o ρ e = .trap (some sid) k) :
    sid ∈ collectExprSites e := by
  induction e generalizing o k with
  | lit _ _ | var _ _ | «opaque» _ => simp [evalExpr] at hTrap
  | cast inner _ ih =>
      simp only [evalExpr] at hTrap
      cases he : evalExpr o ρ inner with
      | ok _ _ => simp [he] at hTrap
      | trap s tk =>
          simp only [he, EvalRes.trap.injEq] at hTrap; rcases hTrap with ⟨rfl, rfl⟩
          exact ih he
  | neg siteOpt inner ty ih =>
      simp only [evalExpr] at hTrap; simp only [collectExprSites]
      cases he : evalExpr o ρ inner with
      | trap s tk =>
          simp only [he, EvalRes.trap.injEq] at hTrap; rcases hTrap with ⟨rfl, rfl⟩
          cases siteOpt with | none => exact ih he | some _ => exact List.mem_cons_of_mem _ (ih he)
      | ok iv o1 =>
          simp only [he] at hTrap
          split at hTrap
          · contradiction
          · simp only [EvalRes.trap.injEq] at hTrap; rcases hTrap with ⟨rfl, _⟩
            exact List.mem_cons_self ..
  | bin siteOpt op l r ty ihl ihr =>
      simp only [evalExpr] at hTrap; simp only [collectExprSites]
      cases hel : evalExpr o ρ l with
      | trap s tk =>
          simp only [hel, EvalRes.trap.injEq] at hTrap; rcases hTrap with ⟨rfl, rfl⟩
          have hm := List.mem_append_left (collectExprSites r) (ihl hel)
          cases siteOpt with | none => exact hm | some _ => exact List.mem_cons_of_mem _ hm
      | ok a o1 =>
          cases her : evalExpr o1 ρ r with
          | trap s tk =>
              simp only [hel, her, EvalRes.trap.injEq] at hTrap; rcases hTrap with ⟨rfl, rfl⟩
              have hm := List.mem_append_right (collectExprSites l) (ihr her)
              cases siteOpt with | none => exact hm | some _ => exact List.mem_cons_of_mem _ hm
          | ok b o2 =>
              simp only [hel, her] at hTrap
              have hSiteEq : siteOpt = some sid := by
                cases op <;> simp only [] at hTrap
                case add | sub | mul =>
                  split at hTrap
                  · contradiction
                  · simp only [EvalRes.trap.injEq] at hTrap; exact hTrap.1
                case div =>
                  split at hTrap
                  · simp only [EvalRes.trap.injEq] at hTrap; exact hTrap.1
                  · split at hTrap
                    · contradiction
                    · simp only [EvalRes.trap.injEq] at hTrap; exact hTrap.1
                case rem =>
                  split at hTrap
                  · simp only [EvalRes.trap.injEq] at hTrap; exact hTrap.1
                  · split at hTrap
                    · simp only [EvalRes.trap.injEq] at hTrap; exact hTrap.1
                    · split at hTrap
                      · contradiction
                      · simp only [EvalRes.trap.injEq] at hTrap; exact hTrap.1
                all_goals contradiction
              subst hSiteEq
              exact List.mem_cons_self ..

theorem evalCond_trap_mem_sites {o : Oracle} {ρ : Env} {c : Cond} {sid : SiteId} {k : TrapKind}
    (hTrap : evalCond o ρ c = .trap (some sid) k) :
    sid ∈ collectCondSites c := by
  induction c generalizing o k with
  | boolLit _ | «opaque» => simp [evalCond] at hTrap
  | not c ih =>
      simp only [evalCond] at hTrap
      cases hc : evalCond o ρ c with
      | ok _ _ => simp [hc] at hTrap
      | trap s tk => simp only [hc, CondRes.trap.injEq] at hTrap; rcases hTrap with ⟨rfl, rfl⟩; exact ih hc
  | and a b iha ihb =>
      simp only [evalCond] at hTrap; simp only [collectCondSites, List.mem_append]
      cases ha : evalCond o ρ a with
      | trap s tk => simp only [ha, CondRes.trap.injEq] at hTrap; rcases hTrap with ⟨rfl, rfl⟩; exact Or.inl (iha ha)
      | ok ba o1 =>
          cases ba with
          | false => simp [ha] at hTrap
          | true => simp only [ha] at hTrap; exact Or.inr (ihb hTrap)
  | or a b iha ihb =>
      simp only [evalCond] at hTrap; simp only [collectCondSites, List.mem_append]
      cases ha : evalCond o ρ a with
      | trap s tk => simp only [ha, CondRes.trap.injEq] at hTrap; rcases hTrap with ⟨rfl, rfl⟩; exact Or.inl (iha ha)
      | ok ba o1 =>
          cases ba with
          | true => simp [ha] at hTrap
          | false => simp only [ha] at hTrap; exact Or.inr (ihb hTrap)
  | le l r | lt l r | eq l r | ne l r =>
      simp only [evalCond] at hTrap; simp only [collectCondSites, List.mem_append]
      cases hel : evalExpr o ρ l with
      | trap s tk =>
          simp only [hel, CondRes.trap.injEq] at hTrap; rcases hTrap with ⟨rfl, rfl⟩
          exact Or.inl (evalExpr_trap_mem_sites hel)
      | ok a o1 =>
          cases her : evalExpr o1 ρ r with
          | trap s tk =>
              simp only [hel, her, CondRes.trap.injEq] at hTrap; rcases hTrap with ⟨rfl, rfl⟩
              exact Or.inr (evalExpr_trap_mem_sites her)
          | ok _ _ => simp [hel, her] at hTrap

-- ---------------------------------------------------------------------------
-- 2. Expression & Condition Check Soundness (Zero `sorry`!)
-- ---------------------------------------------------------------------------

theorem checkExprSites_sound {o : Oracle} {ρ : Env} {hyps : List LinIneq} {w : FnWitness}
    {e : CExpr} {sid : SiteId} {k : TrapKind}
    (hHyps : hypsHold ρ hyps)
    (hNoDup : listNoDup (collectExprSites e) = true)
    (hTrap : evalExpr o ρ e = .trap (some sid) k) :
    sid ∉ checkExprSites hyps w e := by
  induction e generalizing o k with
  | lit _ _ | var _ _ | «opaque» _ => simp [evalExpr] at hTrap
  | cast inner _ ih =>
      simp only [evalExpr] at hTrap
      cases he : evalExpr o ρ inner with
      | ok _ _ => simp [he] at hTrap
      | trap s tk =>
          simp only [he, EvalRes.trap.injEq] at hTrap; rcases hTrap with ⟨rfl, rfl⟩
          exact ih hNoDup he
  | neg siteOpt inner ty ih =>
      simp only [evalExpr] at hTrap; simp only [collectExprSites] at hNoDup
      cases he : evalExpr o ρ inner with
      | trap s tk =>
          simp only [he, EvalRes.trap.injEq] at hTrap; rcases hTrap with ⟨rfl, rfl⟩
          have hInInner := evalExpr_trap_mem_sites he
          cases siteOpt with
          | none => exact ih hNoDup he
          | some s0 =>
              have ⟨hs0Not, hSubND⟩ := listNoDup_cons hNoDup
              have hNe : sid ≠ s0 := fun hEq => hs0Not (hEq ▸ hInInner)
              have hSubNot := ih hSubND he
              intro hMem
              simp only [checkExprSites] at hMem
              cases hSg : ty.isSigned with
              | false => simp only [hSg] at hMem; exact hSubNot hMem
              | true =>
                  cases hLin : linearizeExact inner with
                  | none => simp only [hSg, hLin] at hMem; exact hSubNot hMem
                  | some ie =>
                      cases hC : lookupSiteCerts w s0 with
                      | nil => simp only [hSg, hLin, hC] at hMem; exact hSubNot hMem
                      | cons pf r1 =>
                          cases r1 with
                          | cons _ _ => simp only [hSg, hLin, hC] at hMem; exact hSubNot hMem
                          | nil =>
                              simp only [hSg, hLin, hC] at hMem
                              split at hMem
                              · rcases List.mem_cons.mp hMem with hEq | hIn
                                · exact hNe hEq
                                · exact hSubNot hIn
                              · exact hSubNot hMem
      | ok iv o1 =>
          simp only [he] at hTrap
          split at hTrap
          · contradiction
          · rename_i hNotIb
            simp only [EvalRes.trap.injEq] at hTrap; rcases hTrap with ⟨rfl, _⟩
            have ⟨hsNot, _⟩ := listNoDup_cons hNoDup
            have hNotInSub : sid ∉ checkExprSites hyps w inner :=
              fun hm => hsNot (checkExprSites_subset hyps w inner sid hm)
            intro hMem
            simp only [checkExprSites] at hMem
            cases hSg : ty.isSigned with
            | false => simp only [hSg] at hMem; exact hNotInSub hMem
            | true =>
                cases hLin : linearizeExact inner with
                | none => simp only [hSg, hLin] at hMem; exact hNotInSub hMem
                | some ie =>
                    cases hC : lookupSiteCerts w sid with
                    | nil => simp only [hSg, hLin, hC] at hMem; exact hNotInSub hMem
                    | cons pf r1 =>
                        cases r1 with
                        | cons _ _ => simp only [hSg, hLin, hC] at hMem; exact hNotInSub hMem
                        | nil =>
                            simp only [hSg, hLin, hC] at hMem
                            split at hMem
                            · rename_i hOk
                              simp only [Bool.and_eq_true] at hOk
                              have hFits := exprValueFitsTy_sound hHyps hOk.1 he
                              have hEq := evalExpr_linearizeExact hLin he
                              have hG := (mkLe_holds_iff ρ _ _ 0).mp (checkCert_sound ρ hyps _ pf hHyps hOk.2)
                              have hG' : ty.minVal + 1 ≤ iv := by
                                simp only [evalLinExpr, evalTerms] at hEq hG; omega
                              have hIb : inBounds ty (-iv) = true := by
                                unfold inBounds
                                rw [decide_eq_true_iff, Bool.and_eq_true, decide_eq_true_iff, decide_eq_true_iff]
                                cases ty
                                · simp [ScalarTy.isSigned] at hSg
                                · simp [ScalarTy.isSigned] at hSg
                                · simp only [ScalarTy.minVal, ScalarTy.maxVal] at hFits hG' ⊢
                                  exact ⟨by omega, by omega⟩
                                · simp [ScalarTy.isSigned] at hSg
                                · simp only [ScalarTy.minVal, ScalarTy.maxVal] at hFits hG' ⊢
                                  exact ⟨by omega, by omega⟩
                              exact hNotIb hIb
                            · exact hNotInSub hMem
  | bin siteOpt op l r ty ihl ihr =>
      have hSubND : listNoDup (collectExprSites l ++ collectExprSites r) = true := by
        simp only [collectExprSites] at hNoDup
        cases siteOpt with
        | none => exact hNoDup
        | some _ => exact (listNoDup_cons hNoDup).2
      have ⟨hNDL, hNDR, hDisjLR⟩ := listNoDup_append hSubND
      simp only [evalExpr] at hTrap
      cases hel : evalExpr o ρ l with
      | trap s tk =>
          simp only [hel, EvalRes.trap.injEq] at hTrap; rcases hTrap with ⟨rfl, rfl⟩
          have hInL := evalExpr_trap_mem_sites hel
          have hNotL := ihl hNDL hel
          have hNotR : sid ∉ checkExprSites hyps w r :=
            fun hm => hDisjLR sid hInL (checkExprSites_subset hyps w r sid hm)
          intro hMem
          rcases checkExprSites_bin_mem hyps w siteOpt op l r ty sid hMem with hEq | hL | hR
          · subst hEq
            simp only [collectExprSites] at hNoDup
            exact (listNoDup_cons hNoDup).1 (List.mem_append_left _ hInL)
          · exact hNotL hL
          · exact hNotR hR
      | ok a o1 =>
          cases her : evalExpr o1 ρ r with
          | trap s tk =>
              simp only [hel, her, EvalRes.trap.injEq] at hTrap; rcases hTrap with ⟨rfl, rfl⟩
              have hInR := evalExpr_trap_mem_sites her
              have hNotR := ihr hNDR her
              have hNotL : sid ∉ checkExprSites hyps w l :=
                fun hm => hDisjLR sid (checkExprSites_subset hyps w l sid hm) hInR
              intro hMem
              rcases checkExprSites_bin_mem hyps w siteOpt op l r ty sid hMem with hEq | hL | hR
              · subst hEq
                simp only [collectExprSites] at hNoDup
                exact (listNoDup_cons hNoDup).1 (List.mem_append_right _ hInR)
              · exact hNotL hL
              · exact hNotR hR
          | ok b o2 =>
              simp only [hel, her] at hTrap
              have hSiteEq : siteOpt = some sid := by
                cases op <;> simp only [] at hTrap
                case add | sub | mul =>
                  split at hTrap
                  · contradiction
                  · simp only [EvalRes.trap.injEq] at hTrap; exact hTrap.1
                case div =>
                  split at hTrap
                  · simp only [EvalRes.trap.injEq] at hTrap; exact hTrap.1
                  · split at hTrap
                    · contradiction
                    · simp only [EvalRes.trap.injEq] at hTrap; exact hTrap.1
                case rem =>
                  split at hTrap
                  · simp only [EvalRes.trap.injEq] at hTrap; exact hTrap.1
                  · split at hTrap
                    · simp only [EvalRes.trap.injEq] at hTrap; exact hTrap.1
                    · split at hTrap
                      · contradiction
                      · simp only [EvalRes.trap.injEq] at hTrap; exact hTrap.1
                all_goals contradiction
              subst hSiteEq
              simp only [collectExprSites] at hNoDup
              have ⟨hsNot, _⟩ := listNoDup_cons hNoDup
              have hNotSub : sid ∉ checkExprSites hyps w l ++ checkExprSites hyps w r := by
                intro hm
                rcases List.mem_append.mp hm with h1 | h2
                · exact hsNot (List.mem_append_left _ (checkExprSites_subset hyps w l sid h1))
                · exact hsNot (List.mem_append_right _ (checkExprSites_subset hyps w r sid h2))
              intro hMem
              simp only [checkExprSites] at hMem
              cases op <;> simp only [] at hTrap hMem
              case add =>
                split at hTrap
                · contradiction
                · rename_i hNotIb
                  cases hL : linearizeExact l <;> cases hR : linearizeExact r <;> simp only [hL, hR] at hMem
                  · exact hNotSub hMem
                  · exact hNotSub hMem
                  · exact hNotSub hMem
                  · cases hC : lookupSiteCerts w sid with
                    | nil => simp only [hC] at hMem; exact hNotSub hMem
                    | cons loPf r1 =>
                        cases r1 with
                        | nil => simp only [hC] at hMem; exact hNotSub hMem
                        | cons hiPf r2 =>
                            cases r2 with
                            | cons _ _ => simp only [hC] at hMem; exact hNotSub hMem
                            | nil =>
                                simp only [hC] at hMem
                                split at hMem
                                · rename_i hOk
                                  simp only [Bool.and_eq_true] at hOk
                                  have h1 := evalExpr_linearizeExact hL hel
                                  have h2 := evalExpr_linearizeExact hR her
                                  have hpLo := (mkLe_holds_iff ρ _ _ 0).mp (checkCert_sound ρ hyps _ loPf hHyps hOk.1)
                                  have hpHi := (mkLe_holds_iff ρ _ _ 0).mp (checkCert_sound ρ hyps _ hiPf hHyps hOk.2)
                                  simp only [LinExpr.add, evalLinExpr, evalTerms_append, evalTerms] at h1 h2 hpLo hpHi
                                  have hIb : inBounds ty (a + b) = true := by
                                    simp only [inBounds, decide_eq_true_eq, Bool.and_eq_true]; exact ⟨by omega, by omega⟩
                                  exact hNotIb hIb
                                · exact hNotSub hMem
              case sub =>
                split at hTrap
                · contradiction
                · rename_i hNotIb
                  cases hL : linearizeExact l <;> cases hR : linearizeExact r <;> simp only [hL, hR] at hMem
                  · exact hNotSub hMem
                  · exact hNotSub hMem
                  · exact hNotSub hMem
                  · cases hC : lookupSiteCerts w sid with
                    | nil => simp only [hC] at hMem; exact hNotSub hMem
                    | cons loPf r1 =>
                        cases r1 with
                        | nil => simp only [hC] at hMem; exact hNotSub hMem
                        | cons hiPf r2 =>
                            cases r2 with
                            | cons _ _ => simp only [hC] at hMem; exact hNotSub hMem
                            | nil =>
                                simp only [hC] at hMem
                                split at hMem
                                · rename_i hOk
                                  simp only [Bool.and_eq_true] at hOk
                                  have h1 := evalExpr_linearizeExact hL hel
                                  have h2 := evalExpr_linearizeExact hR her
                                  have hpLo := (mkLe_holds_iff ρ _ _ 0).mp (checkCert_sound ρ hyps _ loPf hHyps hOk.1)
                                  have hpHi := (mkLe_holds_iff ρ _ _ 0).mp (checkCert_sound ρ hyps _ hiPf hHyps hOk.2)
                                  simp only [LinExpr.sub, LinExpr.add, LinExpr.neg, evalLinExpr,
                                    evalTerms_append, evalTerms_map_neg, evalTerms] at h1 h2 hpLo hpHi
                                  have hIb : inBounds ty (a - b) = true := by
                                    simp only [inBounds, decide_eq_true_eq, Bool.and_eq_true]; exact ⟨by omega, by omega⟩
                                  exact hNotIb hIb
                                · exact hNotSub hMem
              case div =>
                cases hR : linearizeExact r with
                | none => simp only [hR] at hMem; exact hNotSub hMem
                | some lb =>
                    cases hSg : ty.isSigned with
                    | true => simp only [hR, hSg] at hMem; exact hNotSub hMem
                    | false =>
                        cases hC : lookupSiteCerts w sid with
                        | nil => simp only [hR, hSg, hC] at hMem; exact hNotSub hMem
                        | cons posPf r1 =>
                            cases r1 with
                            | cons _ _ => simp only [hR, hSg, hC] at hMem; exact hNotSub hMem
                            | nil =>
                                simp only [hR, hSg, hC] at hMem
                                split at hMem
                                · rename_i hOk
                                  simp only [Bool.and_eq_true] at hOk
                                  have hA := exprValueFitsTy_sound hHyps hOk.1 hel
                                  have hB := evalExpr_linearizeExact hR her
                                  have hPos := (mkLe_holds_iff ρ _ _ 0).mp (checkCert_sound ρ hyps _ posPf hHyps hOk.2)
                                  simp only [evalLinExpr, evalTerms] at hB hPos
                                  have hMin0 : ty.minVal = 0 := by cases ty <;> simp [ScalarTy.isSigned, ScalarTy.minVal] at hSg ⊢
                                  have haNonneg : 0 ≤ a := by omega
                                  have hqNonneg : 0 ≤ Int.tdiv a b := Int.tdiv_nonneg haNonneg (by omega)
                                  have hqLe : Int.tdiv a b ≤ a := by
                                    rw [Int.tdiv_eq_ediv_of_nonneg (b := b) haNonneg]
                                    exact Int.ediv_le_self b haNonneg
                                  have hBne0 : (b == 0) = false := beq_false_of_ne (by omega)
                                  rw [hBne0] at hTrap
                                  have hIb : inBounds ty (Int.tdiv a b) = true := by
                                    simp only [inBounds, decide_eq_true_eq, Bool.and_eq_true]; omega
                                  simp [hIb] at hTrap
                                · exact hNotSub hMem
              case rem =>
                cases hR : linearizeExact r with
                | none => simp only [hR] at hMem; exact hNotSub hMem
                | some lb =>
                    cases hSg : ty.isSigned with
                    | true => simp only [hR, hSg] at hMem; exact hNotSub hMem
                    | false =>
                        cases hC : lookupSiteCerts w sid with
                        | nil => simp only [hR, hSg, hC] at hMem; exact hNotSub hMem
                        | cons posPf r1 =>
                            cases r1 with
                            | cons _ _ => simp only [hR, hSg, hC] at hMem; exact hNotSub hMem
                            | nil =>
                                simp only [hR, hSg, hC] at hMem
                                split at hMem
                                · rename_i hOk
                                  simp only [Bool.and_eq_true] at hOk
                                  have hA := exprValueFitsTy_sound hHyps hOk.1.1 hel
                                  have hBfits := exprValueFitsTy_sound hHyps hOk.1.2 her
                                  have hB := evalExpr_linearizeExact hR her
                                  have hPos := (mkLe_holds_iff ρ _ _ 0).mp (checkCert_sound ρ hyps _ posPf hHyps hOk.2)
                                  simp only [evalLinExpr, evalTerms] at hB hPos
                                  have hMin0 : ty.minVal = 0 := by cases ty <;> simp [ScalarTy.isSigned, ScalarTy.minVal] at hSg ⊢
                                  have haNonneg : 0 ≤ a := by omega
                                  have hrNonneg : 0 ≤ Int.tmod a b := Int.tmod_nonneg b haNonneg
                                  have hrLt : Int.tmod a b < b := Int.tmod_lt_of_pos a (by omega)
                                  have hBne0 : (b == 0) = false := beq_false_of_ne (by omega)
                                  rw [hBne0, hSg] at hTrap
                                  have hIb : inBounds ty (Int.tmod a b) = true := by
                                    simp only [inBounds, decide_eq_true_eq, Bool.and_eq_true]; omega
                                  simp [hIb] at hTrap
                                · exact hNotSub hMem
              all_goals exact hNotSub hMem

theorem condHyps_sound {o o' : Oracle} {ρ : Env} {cond : Cond} {wt : Bool}
    (hEval : evalCond o ρ cond = .ok wt o') :
    hypsHold ρ (condHyps cond wt) := by
  induction cond generalizing o o' wt with
  | boolLit b =>
      simp only [evalCond, CondRes.ok.injEq] at hEval; rcases hEval with ⟨rfl, _⟩
      simp only [condHyps, beq_self_eq_true, ↓reduceIte]; exact hypsHold_nil _
  | «opaque» => simp only [condHyps]; exact hypsHold_nil _
  | not c ih =>
      simp only [evalCond] at hEval
      cases hc : evalCond o ρ c with
      | trap _ _ => simp [hc] at hEval
      | ok b o1 =>
          simp only [hc, CondRes.ok.injEq] at hEval; rcases hEval with ⟨rfl, _⟩
          simp only [condHyps, Bool.not_not]; exact ih hc
  | and a b iha ihb =>
      cases wt with
      | false => simp only [condHyps]; exact hypsHold_nil _
      | true =>
          simp only [evalCond] at hEval
          cases ha : evalCond o ρ a with
          | trap _ _ => simp [ha] at hEval
          | ok ba o1 =>
              cases ba with
              | false => simp [ha] at hEval
              | true => simp only [ha] at hEval; exact hypsHold_append (iha ha) (ihb hEval)
  | or a b iha ihb =>
      cases wt with
      | true => simp only [condHyps]; exact hypsHold_nil _
      | false =>
          simp only [evalCond] at hEval
          cases ha : evalCond o ρ a with
          | trap _ _ => simp [ha] at hEval
          | ok ba o1 =>
              cases ba with
              | true => simp [ha] at hEval
              | false => simp only [ha] at hEval; exact hypsHold_append (iha ha) (ihb hEval)
  | le l r =>
      simp only [evalCond] at hEval
      cases hel : evalExpr o ρ l with
      | trap _ _ => simp [hel] at hEval
      | ok vl o1 =>
          cases her : evalExpr o1 ρ r with
          | trap _ _ => simp [hel, her] at hEval
          | ok vr o2 =>
              simp only [hel, her, CondRes.ok.injEq] at hEval; rcases hEval with ⟨hB, _⟩
              cases wt with
              | true =>
                  have hle : vl ≤ vr := decide_eq_true_eq.mp hB
                  simp only [condHyps]
                  cases hl : linearizeExact l with
                  | none => exact hypsHold_nil _
                  | some a =>
                      cases hr : linearizeExact r with
                      | none => exact hypsHold_nil _
                      | some b =>
                          have h1 := evalExpr_linearizeExact hl hel; have h2 := evalExpr_linearizeExact hr her
                          intro h hm; simp only [List.mem_singleton] at hm; subst hm; rw [mkLe_holds_iff]; omega
              | false =>
                  have hgt : ¬(vl ≤ vr) := decide_eq_false_iff_not.mp hB
                  simp only [condHyps]
                  cases hl : linearizeExact l with
                  | none => exact hypsHold_nil _
                  | some a =>
                      cases hr : linearizeExact r with
                      | none => exact hypsHold_nil _
                      | some b =>
                          have h1 := evalExpr_linearizeExact hl hel; have h2 := evalExpr_linearizeExact hr her
                          intro h hm; simp only [List.mem_singleton] at hm; subst hm; rw [mkLe_holds_iff]; omega
  | lt l r =>
      simp only [evalCond] at hEval
      cases hel : evalExpr o ρ l with
      | trap _ _ => simp [hel] at hEval
      | ok vl o1 =>
          cases her : evalExpr o1 ρ r with
          | trap _ _ => simp [hel, her] at hEval
          | ok vr o2 =>
              simp only [hel, her, CondRes.ok.injEq] at hEval; rcases hEval with ⟨hB, _⟩
              cases wt with
              | true =>
                  have hlt : vl < vr := decide_eq_true_eq.mp hB
                  simp only [condHyps]
                  cases hl : linearizeExact l with
                  | none => exact hypsHold_nil _
                  | some a =>
                      cases hr : linearizeExact r with
                      | none => exact hypsHold_nil _
                      | some b =>
                          have h1 := evalExpr_linearizeExact hl hel; have h2 := evalExpr_linearizeExact hr her
                          intro h hm; simp only [List.mem_singleton] at hm; subst hm; rw [mkLe_holds_iff]; omega
              | false =>
                  have hge : ¬(vl < vr) := decide_eq_false_iff_not.mp hB
                  simp only [condHyps]
                  cases hl : linearizeExact l with
                  | none => exact hypsHold_nil _
                  | some a =>
                      cases hr : linearizeExact r with
                      | none => exact hypsHold_nil _
                      | some b =>
                          have h1 := evalExpr_linearizeExact hl hel; have h2 := evalExpr_linearizeExact hr her
                          intro h hm; simp only [List.mem_singleton] at hm; subst hm; rw [mkLe_holds_iff]; omega
  | eq l r =>
      simp only [evalCond] at hEval
      cases hel : evalExpr o ρ l with
      | trap _ _ => simp [hel] at hEval
      | ok vl o1 =>
          cases her : evalExpr o1 ρ r with
          | trap _ _ => simp [hel, her] at hEval
          | ok vr o2 =>
              simp only [hel, her, CondRes.ok.injEq] at hEval; rcases hEval with ⟨hB, _⟩
              cases wt with
              | false => simp only [condHyps]; exact hypsHold_nil _
              | true =>
                  have heq : vl = vr := beq_iff_eq.mp hB
                  simp only [condHyps]
                  cases hl : linearizeExact l with
                  | none => exact hypsHold_nil _
                  | some a =>
                      cases hr : linearizeExact r with
                      | none => exact hypsHold_nil _
                      | some b =>
                          have h1 := evalExpr_linearizeExact hl hel; have h2 := evalExpr_linearizeExact hr her
                          intro h hm; simp only [List.mem_cons, List.mem_nil_iff, or_false] at hm
                          rcases hm with rfl | rfl <;> (rw [mkLe_holds_iff]; omega)
  | ne l r =>
      simp only [evalCond] at hEval
      cases hel : evalExpr o ρ l with
      | trap _ _ => simp [hel] at hEval
      | ok vl o1 =>
          cases her : evalExpr o1 ρ r with
          | trap _ _ => simp [hel, her] at hEval
          | ok vr o2 =>
              simp only [hel, her, CondRes.ok.injEq] at hEval; rcases hEval with ⟨hB, _⟩
              cases wt with
              | true => simp only [condHyps]; exact hypsHold_nil _
              | false =>
                  have heq : vl = vr := by simp only [bne_eq_false_iff_eq] at hB; exact hB
                  simp only [condHyps]
                  cases hl : linearizeExact l with
                  | none => exact hypsHold_nil _
                  | some a =>
                      cases hr : linearizeExact r with
                      | none => exact hypsHold_nil _
                      | some b =>
                          have h1 := evalExpr_linearizeExact hl hel; have h2 := evalExpr_linearizeExact hr her
                          intro h hm; simp only [List.mem_cons, List.mem_nil_iff, or_false] at hm
                          rcases hm with rfl | rfl <;> (rw [mkLe_holds_iff]; omega)

theorem checkCondSites_sound {o : Oracle} {ρ : Env} {hyps : List LinIneq} {w : FnWitness}
    {c : Cond} {sid : SiteId} {k : TrapKind}
    (hHyps : hypsHold ρ hyps)
    (hNoDup : listNoDup (collectCondSites c) = true)
    (hTrap : evalCond o ρ c = .trap (some sid) k) :
    sid ∉ checkCondSites hyps w c := by
  induction c generalizing o k hyps with
  | boolLit _ | «opaque» => simp [evalCond] at hTrap
  | not c ih =>
      simp only [evalCond] at hTrap
      cases hc : evalCond o ρ c with
      | ok _ _ => simp [hc] at hTrap
      | trap s tk => simp only [hc, CondRes.trap.injEq] at hTrap; rcases hTrap with ⟨rfl, rfl⟩; exact ih hHyps hNoDup hc
  | and a b iha ihb =>
      simp only [collectCondSites] at hNoDup
      have ⟨hNDA, hNDB, hDisj⟩ := listNoDup_append hNoDup
      simp only [evalCond] at hTrap
      simp only [checkCondSites, List.mem_append, not_or]
      cases ha : evalCond o ρ a with
      | trap s tk =>
          simp only [ha, CondRes.trap.injEq] at hTrap; rcases hTrap with ⟨rfl, rfl⟩
          have hInA := evalCond_trap_mem_sites ha
          exact ⟨iha hHyps hNDA ha, fun hm => hDisj sid hInA (checkCondSites_subset _ w b sid hm)⟩
      | ok ba o1 =>
          cases ba with
          | false => simp [ha] at hTrap
          | true =>
              simp only [ha] at hTrap
              have hInB := evalCond_trap_mem_sites hTrap
              have hA := condHyps_sound ha
              exact ⟨fun hm => hDisj sid (checkCondSites_subset _ w a sid hm) hInB,
                     ihb (hypsHold_append hHyps hA) hNDB hTrap⟩
  | or a b iha ihb =>
      simp only [collectCondSites] at hNoDup
      have ⟨hNDA, hNDB, hDisj⟩ := listNoDup_append hNoDup
      simp only [evalCond] at hTrap
      simp only [checkCondSites, List.mem_append, not_or]
      cases ha : evalCond o ρ a with
      | trap s tk =>
          simp only [ha, CondRes.trap.injEq] at hTrap; rcases hTrap with ⟨rfl, rfl⟩
          have hInA := evalCond_trap_mem_sites ha
          exact ⟨iha hHyps hNDA ha, fun hm => hDisj sid hInA (checkCondSites_subset _ w b sid hm)⟩
      | ok ba o1 =>
          cases ba with
          | true => simp [ha] at hTrap
          | false =>
              simp only [ha] at hTrap
              have hInB := evalCond_trap_mem_sites hTrap
              have hA := condHyps_sound ha
              exact ⟨fun hm => hDisj sid (checkCondSites_subset _ w a sid hm) hInB,
                     ihb (hypsHold_append hHyps hA) hNDB hTrap⟩
  | le l r | lt l r | eq l r | ne l r =>
      simp only [collectCondSites] at hNoDup
      have ⟨hNDL, hNDR, hDisj⟩ := listNoDup_append hNoDup
      simp only [evalCond] at hTrap
      simp only [checkCondSites, List.mem_append, not_or]
      cases hel : evalExpr o ρ l with
      | trap s tk =>
          simp only [hel, CondRes.trap.injEq] at hTrap; rcases hTrap with ⟨rfl, rfl⟩
          have hInL := evalExpr_trap_mem_sites hel
          exact ⟨checkExprSites_sound hHyps hNDL hel,
                 fun hm => hDisj sid hInL (checkExprSites_subset hyps w r sid hm)⟩
      | ok a o1 =>
          cases her : evalExpr o1 ρ r with
          | trap s tk =>
              simp only [hel, her, CondRes.trap.injEq] at hTrap; rcases hTrap with ⟨rfl, rfl⟩
              have hInR := evalExpr_trap_mem_sites her
              exact ⟨fun hm => hDisj sid (checkExprSites_subset hyps w l sid hm) hInR,
                     checkExprSites_sound hHyps hNDR her⟩
          | ok _ _ => simp [hel, her] at hTrap

end LaserCheck
