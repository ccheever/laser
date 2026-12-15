-- Site membership for checked expressions, subexpressions and conditions.
-- @ref LLP 0035.002#checked-strides — scaled products preserve both children.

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
      case mul =>
        cases hL : linearizeExact l <;> cases hR : linearizeExact r <;> simp only [hL, hR] at hs
        · exact hSubOnly s hs
        · exact hSubOnly s hs
        · exact hSubOnly s hs
        · split at hs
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

end LaserCheck
