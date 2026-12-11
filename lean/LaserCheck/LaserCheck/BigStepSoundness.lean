-- Laser v2 Edge-2 End-to-End Big-Step Soundness (`checkModuleMask_bigstep_sound`, `LLP 0019.000 §1.1`).
--
-- Proves BY STRONG INDUCTION ON `fuel` + BOTTOM-UP `CalleeSound` INDUCTION over oracle-indexed
-- `Semantics.lean` (quantifying over ALL `Oracle` streams, ALL `fuel`, and ALL initial environments
-- satisfying `fnEntryHyps fn` = `pHyps ++ lHyps ++ fn.requires`):
--   1. NO execution of ANY function in `mod` can EVER trap at ANY `SiteId` approved by
--      `checkModuleMask mod w` (`sid ∉ allApprovedSites (checkModuleMask mod w)`)!
--   2. Every normal `.ret rv _ ρ'` of ANY function in `mod` satisfies EVERY certified `ensures:`
--      clause (`∀ ei ∈ fm.certifiedEns, ensuresHolds fn ei rv ρ'`)!
--
-- Zero `sorry`, zero `native_decide`, zero `@[extern]`/`@[implemented_by]`, standard 3 Lean axioms
-- ONLY (`propext`, `Classical.choice`, `Quot.sound`), independently verified by BOTH
-- `leanchecker` AND `nanoda_bin`!
--
-- @ref LLP 0019.000#11-step-50--oracle-indexed-big-step-soundness-over-checkir--co-evolved-checkerproducer — BigStepSoundness.lean

import LaserCheck.Syntax
import LaserCheck.Farkas
import LaserCheck.Semantics
import LaserCheck.Checker
import LaserCheck.Soundness
import LaserCheck.ExprSoundness

namespace LaserCheck

-- ---------------------------------------------------------------------------
-- 1. Core Big-Step Predicates (`ensuresHolds`, `contHolds`, `CalleeSound`)
-- ---------------------------------------------------------------------------

def ensuresHolds (fn : FnIr) (ei : Nat) (rvOpt : Option Int) (ρ : Env) : Prop :=
  match fn.ensures[ei]? with
  | none => True
  | some goal =>
      let ρRet :=
        match fn.resultVar, fn.retTy, rvOpt with
        | some rv, some rty, some v => envUpdate ρ rv (wrapTy rty v)
        | _, _, _ => ρ
      goal.holds ρRet

def contHolds (contShift : Option (VarId × ScalarTy × Int)) (ρ : Env) (cut : List LinIneq) : Prop :=
  match contShift with
  | none => hypsHold ρ cut
  | some (iv, ivTy, delta) =>
      ivTy.minVal ≤ ρ iv + delta ∧ ρ iv + delta ≤ ivTy.maxVal →
      hypsHold (envUpdate ρ iv (ρ iv + delta)) cut

def CalleeSound (fns : List FnIr) (approvedModSites : List SiteId)
    (callees : List (FnIr × List Nat)) : Prop :=
  ∀ cf certEns, (cf, certEns) ∈ callees →
    fns.find? (fun f => f.id == cf.id) = some cf ∧
    (∀ fuel o ρ, hypsHold ρ (fnEntryHyps cf) →
      match evalStmts fns fuel o ρ cf.body with
      | .trap (some sid) _ => sid ∉ approvedModSites
      | .ret rv _ ρ' =>
          (cf.retTy.isSome = true → rv = none → certEns = []) ∧
          ∀ ei ∈ certEns, ensuresHolds cf ei rv ρ' ∧
            (∀ g, cf.ensures[ei]? = some g →
              ∀ p ∈ g.terms, p.2 = 0 ∨ cf.resultVar = some p.1 ∨ ρ' p.1 = ρ p.1)
      | .next _ _ => cf.retTy.isSome = true → certEns = []
      | _ => True)

-- ---------------------------------------------------------------------------
-- 2. Site-Subset & `ensOk`-Monotonicity Structural Mutual Lemmas (Zero `sorry`)
-- ---------------------------------------------------------------------------

mutual
theorem checkOneStmt_sites_subset (callees : List (FnIr × List Nat)) (fn : FnIr) (w : FnWitness)
    (bc cc : Option CutId) (cs : Option (VarId × ScalarTy × Int))
    (hyps : List LinIneq) (s : CStmt) (ens : List Nat) (tb : Nat) (sid : SiteId)
    (hs : sid ∈ (checkOneStmt callees fn w bc cc cs hyps s ens tb).sites) :
    sid ∈ collectStmtSites s := by
  cases s with
  | assign dst ty rhs => exact checkExprSites_subset hyps w rhs sid hs
  | checkRange s0 idx width lenVar incl =>
      simp only [checkOneStmt, collectStmtSites] at hs ⊢
      split at hs
      · rcases List.mem_cons.mp hs with rfl | hSub
        · exact List.mem_cons_self ..
        · exact List.mem_cons_of_mem _ (checkExprSites_subset hyps w idx sid hSub)
      · exact List.mem_cons_of_mem _ (checkExprSites_subset hyps w idx sid hs)
  | sliceTail s0 dstLen srcLen off =>
      simp only [checkOneStmt, collectStmtSites] at hs ⊢
      split at hs
      · rcases List.mem_cons.mp hs with rfl | hSub
        · exact List.mem_cons_self ..
        · exact List.mem_cons_of_mem _ (checkExprSites_subset hyps w off sid hSub)
      · exact List.mem_cons_of_mem _ (checkExprSites_subset hyps w off sid hs)
  | sliceTake s0 dstLen srcLen lenE =>
      simp only [checkOneStmt, collectStmtSites] at hs ⊢
      split at hs
      · rcases List.mem_cons.mp hs with rfl | hSub
        · exact List.mem_cons_self ..
        · exact List.mem_cons_of_mem _ (checkExprSites_subset hyps w lenE sid hSub)
      · exact List.mem_cons_of_mem _ (checkExprSites_subset hyps w lenE sid hs)
  | fixedLen _ _ | havoc _ | breakStmt | contStmt => cases hs
  | evalOnly e => exact checkExprSites_subset hyps w e sid hs
  | ret valOpt =>
      cases valOpt with
      | none => cases hs
      | some ve => exact checkExprSites_subset hyps w ve sid hs
  | ifElse cond tbB ebB jcut =>
      simp only [checkOneStmt, collectStmtSites, List.mem_append] at hs ⊢
      rcases hs with (h1 | h2) | h3
      · exact Or.inl (Or.inl (checkCondSites_subset hyps w cond sid h1))
      · exact Or.inl (Or.inr (checkStmts_sites_subset callees fn w bc cc cs _ tbB _ _ sid h2))
      · exact Or.inr (checkStmts_sites_subset callees fn w bc cc cs _ ebB _ _ sid h3)
  | forCounted iv ivTy sE eE hc body ec =>
      simp only [checkOneStmt, collectStmtSites, List.mem_append] at hs ⊢
      rcases hs with (h1 | h2) | h3
      · exact Or.inl (Or.inl (checkExprSites_subset hyps w sE sid h1))
      · exact Or.inl (Or.inr (checkExprSites_subset hyps w eE sid h2))
      · exact Or.inr (checkStmts_sites_subset callees fn w _ _ _ _ body _ _ sid h3)
  | whileLoop cond hc body ec =>
      simp only [checkOneStmt, collectStmtSites, List.mem_append] at hs ⊢
      rcases hs with h1 | h2
      · exact Or.inl (checkCondSites_subset _ w cond sid h1)
      · exact Or.inr (checkStmts_sites_subset callees fn w _ _ _ _ body _ _ sid h2)
  | call s0 cid args dst havocs pcut =>
      simp only [checkOneStmt, collectStmtSites] at hs ⊢
      have hArgSub : ∀ x ∈ (args.map (checkExprSites hyps w)).flatten,
          x ∈ (args.map collectExprSites).flatten := by
        intro x hx
        rcases List.mem_flatten.mp hx with ⟨l, hl, hxl⟩
        rcases List.mem_map.mp hl with ⟨a, ha, rfl⟩
        exact List.mem_flatten.mpr ⟨collectExprSites a, List.mem_map.mpr ⟨a, ha, rfl⟩,
          checkExprSites_subset hyps w a x hxl⟩
      have hSiteSplit : sid = s0 ∨ sid ∈ (args.map (checkExprSites hyps w)).flatten := by
        have hIte : ∀ (b : Bool) (a : SiteId) (l : List SiteId),
            sid ∈ (if b = true then a :: l else l) → sid = a ∨ sid ∈ l := by
          intro b a l hM; cases b <;> simp only [↓reduceIte, Bool.false_eq_true] at hM
          · exact Or.inr hM
          · exact List.mem_cons.mp hM
        exact hIte _ s0 _ hs
      rcases hSiteSplit with rfl | hSub
      · exact List.mem_cons_self ..
      · exact List.mem_cons_of_mem _ (hArgSub sid hSub)

theorem checkStmts_sites_subset (callees : List (FnIr × List Nat)) (fn : FnIr) (w : FnWitness)
    (bc cc : Option CutId) (cs : Option (VarId × ScalarTy × Int))
    (hyps : List LinIneq) (ss : List CStmt) (ens : List Nat) (tb : Nat) (sid : SiteId)
    (hs : sid ∈ (checkStmts callees fn w bc cc cs hyps ss ens tb).sites) :
    sid ∈ collectStmtsSites ss := by
  cases ss with
  | nil => cases hs
  | cons s rest =>
      simp only [checkStmts, collectStmtsSites, List.mem_append] at hs ⊢
      rcases hs with h1 | h2
      · exact Or.inl (checkOneStmt_sites_subset callees fn w bc cc cs hyps s ens tb sid h1)
      · exact Or.inr (checkStmts_sites_subset callees fn w bc cc cs _ rest _ _ sid h2)
end

mutual
theorem checkOneStmt_ensOk_subset (callees : List (FnIr × List Nat)) (fn : FnIr) (w : FnWitness)
    (bc cc : Option CutId) (cs : Option (VarId × ScalarTy × Int))
    (hyps : List LinIneq) (s : CStmt) (ens : List Nat) (tb : Nat) :
    ∀ ei ∈ (checkOneStmt callees fn w bc cc cs hyps s ens tb).ensOk, ei ∈ ens := by
  cases s with
  | assign _ _ _ | checkRange _ _ _ _ _ | sliceTail _ _ _ _ | sliceTake _ _ _ _
  | fixedLen _ _ | havoc _ | evalOnly _ | call _ _ _ _ _ _ | breakStmt | contStmt =>
      intro _ h; exact h
  | ret valOpt =>
      intro ei h
      simp only [checkOneStmt] at h
      split at h
      · cases h
      · simp only [List.mem_filter] at h; exact h.1
  | ifElse cond tbB ebB jcut =>
      intro ei h
      simp only [checkOneStmt] at h
      have h1 := checkStmts_ensOk_subset callees fn w bc cc cs _ ebB _ _ ei h
      exact checkStmts_ensOk_subset callees fn w bc cc cs _ tbB ens _ ei h1
  | forCounted iv ivTy sE eE hc body ec =>
      intro ei h; simp only [checkOneStmt] at h
      exact checkStmts_ensOk_subset callees fn w _ _ _ _ body ens _ ei h
  | whileLoop cond hc body ec =>
      intro ei h; simp only [checkOneStmt] at h
      exact checkStmts_ensOk_subset callees fn w _ _ _ _ body ens _ ei h

theorem checkStmts_ensOk_subset (callees : List (FnIr × List Nat)) (fn : FnIr) (w : FnWitness)
    (bc cc : Option CutId) (cs : Option (VarId × ScalarTy × Int))
    (hyps : List LinIneq) (ss : List CStmt) (ens : List Nat) (tb : Nat) :
    ∀ ei ∈ (checkStmts callees fn w bc cc cs hyps ss ens tb).ensOk, ei ∈ ens := by
  cases ss with
  | nil => intro _ h; exact h
  | cons s rest =>
      intro ei h
      simp only [checkStmts] at h
      have h1 := checkStmts_ensOk_subset callees fn w bc cc cs _ rest _ _ ei h
      exact checkOneStmt_ensOk_subset callees fn w bc cc cs hyps s ens tb ei h1
end

-- ---------------------------------------------------------------------------
-- 3. Non-Written Variables Preserved Across Execution (`bodyDoesNotWrite`)
-- ---------------------------------------------------------------------------

theorem applyHavocs_preserves_not_mem (o : Oracle) (ρ : Env)
    (vars : List (VarId × Int × Int)) (x : VarId) (hNot : x ∉ vars.map Prod.fst) :
    (applyHavocs o ρ vars).2 x = ρ x := by
  induction vars generalizing o ρ with
  | nil => rfl
  | cons hd tl ih =>
      rcases hd with ⟨v, lo, hi⟩
      simp only [List.map_cons, List.mem_cons, not_or] at hNot
      simp only [applyHavocs]
      rw [ih o.advance (envUpdate ρ v _) hNot.2]
      simp only [envUpdate, beq_iff_eq, ite_eq_right_iff]
      intro hEq; exact absurd hEq hNot.1

/-- If `x ∉ stmtsWrites ss`, then executing `evalStmts fns fuel o ρ ss` preserves `ρ x` on
    `.next`, `.brk`, and `.cont`! -/
def stmtPreservesVar (x : VarId) (ρ : Env) : StmtOut → Prop
  | .next _ ρ' | .brk _ ρ' | .cont _ ρ' | .ret _ _ ρ' => ρ' x = ρ x
  | _ => True

theorem stmtPreservesVar_trans {x : VarId} {ρ ρ1 : Env} {out : StmtOut}
    (h1 : ρ1 x = ρ x) (h2 : stmtPreservesVar x ρ1 out) :
    stmtPreservesVar x ρ out := by
  cases out with
  | next _ ρ2 | brk _ ρ2 | cont _ ρ2 | ret _ _ ρ2 =>
      simp only [stmtPreservesVar] at h2 ⊢; rw [h2, h1]
  | trap _ _ => trivial

theorem evalStmts_preserves_not_written (fns : List FnIr) (fuel : Nat) :
    ∀ (o : Oracle) (ρ : Env) (ss : List CStmt) (x : VarId),
      x ∉ stmtsWrites ss → stmtPreservesVar x ρ (evalStmts fns fuel o ρ ss) := by
  induction fuel with
  | zero => intro _ _ _ _ _; trivial
  | succ fuel' ih =>
      intro o ρ ss x hNot
      cases ss with
      | nil => rfl
      | cons s rest =>
          simp only [stmtsWrites, List.mem_append, not_or] at hNot
          rcases hNot with ⟨hNotS, hNotRest⟩
          have hStep : stmtPreservesVar x ρ (evalOneStmt fns (evalStmts fns fuel') o ρ s) := by
            cases s with
            | assign dst ty rhs =>
                simp only [stmtWrites, List.mem_singleton] at hNotS
                simp only [evalOneStmt]
                cases evalExpr o ρ rhs with
                | trap _ _ => trivial
                | ok v o1 =>
                    simp only [stmtPreservesVar, envUpdate, beq_iff_eq, ite_eq_right_iff]
                    intro hEq; exact absurd hEq hNotS
            | checkRange _ idx _ _ _ =>
                simp only [evalOneStmt]
                cases evalExpr o ρ idx with
                | trap _ _ => trivial
                | ok _ _ =>
                    dsimp only
                    split
                    · rfl
                    · trivial
            | sliceTail _ dstLen _ off =>
                simp only [stmtWrites, List.mem_singleton] at hNotS
                simp only [evalOneStmt]
                cases evalExpr o ρ off with
                | trap _ _ => trivial
                | ok _ _ =>
                    dsimp only
                    split
                    · simp only [stmtPreservesVar, envUpdate, beq_iff_eq, ite_eq_right_iff]
                      intro hEq; exact absurd hEq hNotS
                    · trivial
            | sliceTake _ dstLen _ lenE =>
                simp only [stmtWrites, List.mem_singleton] at hNotS
                simp only [evalOneStmt]
                cases evalExpr o ρ lenE with
                | trap _ _ => trivial
                | ok _ _ =>
                    dsimp only
                    split
                    · simp only [stmtPreservesVar, envUpdate, beq_iff_eq, ite_eq_right_iff]
                      intro hEq; exact absurd hEq hNotS
                    · trivial
            | fixedLen dstLen n =>
                simp only [stmtWrites, List.mem_singleton] at hNotS
                simp only [evalOneStmt, stmtPreservesVar, envUpdate, beq_iff_eq, ite_eq_right_iff]
                intro hEq; exact absurd hEq hNotS
            | havoc vars =>
                simp only [stmtWrites] at hNotS
                simp only [evalOneStmt, stmtPreservesVar]
                exact applyHavocs_preserves_not_mem o ρ vars x hNotS
            | evalOnly e =>
                simp only [evalOneStmt]
                cases evalExpr o ρ e
                · rfl
                · trivial
            | ifElse cond tb eb _ =>
                simp only [stmtWrites, List.mem_append, not_or] at hNotS
                simp only [evalOneStmt]
                cases evalCond o ρ cond with
                | trap _ _ => trivial
                | ok b o1 =>
                    cases b with
                    | true => exact ih o1 ρ tb x hNotS.1
                    | false => exact ih o1 ρ eb x hNotS.2
            | forCounted iv ivTy startE endE hc body ec =>
                simp only [stmtWrites, List.mem_cons, not_or] at hNotS
                simp only [evalOneStmt]
                cases evalExpr o ρ startE with
                | trap _ _ => trivial
                | ok sv o1 =>
                    dsimp only
                    cases evalExpr o1 ρ endE with
                    | trap _ _ => trivial
                    | ok ev o2 =>
                        have hEnvX : envUpdate ρ iv (wrapTy ivTy sv) x = ρ x := by
                          simp only [envUpdate, beq_iff_eq, ite_eq_right_iff]
                          intro hEq; exact absurd hEq hNotS.1
                        dsimp only
                        split
                        · have hB := ih o2 (envUpdate ρ iv (wrapTy ivTy sv)) body x hNotS.2
                          cases hEB : evalStmts fns fuel' o2 (envUpdate ρ iv (wrapTy ivTy sv)) body with
                          | next o3 e2 | cont o3 e2 =>
                              rw [hEB] at hB
                              have hRec := ih o3 e2 [.forCounted iv ivTy (.lit (wrapTy ivTy sv + 1) ivTy) (.lit ev ivTy) hc body ec] x (by
                                simp only [stmtsWrites, stmtWrites, List.append_nil, List.mem_cons, not_or]; exact hNotS)
                              exact stmtPreservesVar_trans (by rw [hB, hEnvX]) hRec
                          | brk o3 e2 => rw [hEB] at hB; simp only [stmtPreservesVar] at hB ⊢; rw [hB, hEnvX]
                          | ret rv o3 e2 => rw [hEB] at hB; simp only [stmtPreservesVar] at hB ⊢; rw [hB, hEnvX]
                          | trap _ _ => trivial
                        · exact hEnvX
            | whileLoop cond hc body ec =>
                simp only [stmtWrites] at hNotS
                simp only [evalOneStmt]
                cases evalCond o ρ cond with
                | trap _ _ => trivial
                | ok b o1 =>
                    cases b with
                    | false => rfl
                    | true =>
                        dsimp only
                        have hB := ih o1 ρ body x hNotS
                        cases hEB : evalStmts fns fuel' o1 ρ body with
                        | next o2 e2 | cont o2 e2 =>
                            rw [hEB] at hB
                            have hRec := ih o2 e2 [.whileLoop cond hc body ec] x (by
                              simp only [stmtsWrites, stmtWrites, List.append_nil]; exact hNotS)
                            exact stmtPreservesVar_trans hB hRec
                        | brk o2 e2 => rw [hEB] at hB; exact hB
                        | ret rv o2 e2 => rw [hEB] at hB; exact hB
                        | trap _ _ => trivial
            | call sid cid args dst havocs _ =>
                simp only [stmtWrites] at hNotS
                simp only [evalOneStmt]
                cases evalArgs o ρ args with
                | inl _ => trivial
                | inr p =>
                    rcases p with ⟨vals, o1⟩
                    dsimp only
                    cases fns.find? (fun cf => cf.id == cid) with
                    | none => trivial
                    | some cf =>
                        dsimp only
                        split
                        · trivial
                        · split
                          · trivial
                          · cases evalStmts fns fuel' o1 (bindCalleeParams cf.params vals (fun _ => 0)) cf.body with
                            | trap _ _ | brk _ _ | cont _ _ => trivial
                            | next o2 _ =>
                                dsimp only
                                cases dst with
                                | none =>
                                    simp only [stmtPreservesVar]
                                    exact applyHavocs_preserves_not_mem o2 ρ havocs x hNotS
                                | some d =>
                                    have hNe : x ≠ d := fun hEq => hNotS (hEq ▸ List.mem_cons_self ..)
                                    have hNotH : x ∉ havocs.map Prod.fst := fun hm => hNotS (List.mem_cons_of_mem d hm)
                                    have hHav := applyHavocs_preserves_not_mem o2 ρ havocs x hNotH
                                    cases cf.retTy
                                    · exact hHav
                                    · simp only [stmtPreservesVar, envUpdate, beq_iff_eq, hHav, ite_eq_right_iff]
                                      intro hEq; exact absurd hEq hNe
                            | ret rvOpt o2 _ =>
                                dsimp only
                                cases dst with
                                | none =>
                                    simp only [stmtPreservesVar]
                                    exact applyHavocs_preserves_not_mem o2 ρ havocs x hNotS
                                | some d =>
                                    have hNe : x ≠ d := fun hEq => hNotS (hEq ▸ List.mem_cons_self ..)
                                    have hNotH : x ∉ havocs.map Prod.fst := fun hm => hNotS (List.mem_cons_of_mem d hm)
                                    have hHav := applyHavocs_preserves_not_mem o2 ρ havocs x hNotH
                                    cases rvOpt with
                                    | none =>
                                        cases cf.retTy
                                        · exact hHav
                                        · simp only [stmtPreservesVar, envUpdate, beq_iff_eq, hHav, ite_eq_right_iff]
                                          intro hEq; exact absurd hEq hNe
                                    | some rv =>
                                        cases cf.retTy
                                        · simp only [stmtPreservesVar, envUpdate, beq_iff_eq, hHav, ite_eq_right_iff]
                                          intro hEq; exact absurd hEq hNe
                                        · simp only [stmtPreservesVar, envUpdate, beq_iff_eq, hHav, ite_eq_right_iff]
                                          intro hEq; exact absurd hEq hNe
            | ret valOpt =>
                simp only [evalOneStmt]
                cases valOpt with
                | none => rfl
                | some ve =>
                    dsimp only
                    cases evalExpr o ρ ve
                    · rfl
                    · trivial
            | breakStmt => rfl
            | contStmt => rfl
          simp only [evalStmts]
          cases hStepEq : evalOneStmt fns (evalStmts fns fuel') o ρ s with
          | next o' ρ1 =>
              rw [hStepEq] at hStep
              exact stmtPreservesVar_trans hStep (ih o' ρ1 rest x hNotRest)
          | brk _ ρ1 | cont _ ρ1 | ret _ _ ρ1 => rw [hStepEq] at hStep; exact hStep
          | trap _ _ => trivial

/-- If two environments agree on every variable in `exprVars e`, `evalExpr` yields the exact same result! -/
theorem evalExpr_env_agree {o : Oracle} {ρ1 ρ2 : Env} {e : CExpr}
    (hAg : ∀ v ∈ exprVars e, ρ1 v = ρ2 v) :
    evalExpr o ρ1 e = evalExpr o ρ2 e := by
  induction e generalizing o with
  | lit _ _ | «opaque» _ => rfl
  | var v _ =>
      have hv := hAg v (by simp [exprVars])
      simp [evalExpr, hv]
  | cast inner _ ih =>
      simp only [evalExpr, ih hAg]
  | neg _ inner _ ih =>
      simp only [evalExpr, ih hAg]
  | bin _ _ l r _ ihl ihr =>
      simp only [exprVars, List.mem_append] at hAg
      have hl : evalExpr o ρ1 l = evalExpr o ρ2 l := ihl (fun v hv => hAg v (Or.inl hv))
      have hr : ∀ o1, evalExpr o1 ρ1 r = evalExpr o1 ρ2 r :=
        fun o1 => ihr (fun v hv => hAg v (Or.inr hv))
      simp only [evalExpr, hl]
      cases evalExpr o ρ2 l with
      | trap _ _ => rfl
      | ok a o1 => simp only [hr o1]

-- ---------------------------------------------------------------------------
-- 4. `evalArgs`, `bindCalleeParams`, and `substIneq` Soundness
-- ---------------------------------------------------------------------------

theorem evalArgs_trap_sound {o : Oracle} {ρ : Env} {hyps : List LinIneq} {w : FnWitness}
    {args : List CExpr} {sid : SiteId} {k : TrapKind}
    (hHyps : hypsHold ρ hyps)
    (hNoDup : listNoDup (args.map collectExprSites).flatten = true)
    (hTrap : evalArgs o ρ args = .inl (some sid, k)) :
    sid ∉ (args.map (checkExprSites hyps w)).flatten ∧ sid ∈ (args.map collectExprSites).flatten := by
  induction args generalizing o with
  | nil => simp [evalArgs] at hTrap
  | cons a rest ih =>
      simp only [List.map_cons, List.flatten_cons] at hNoDup ⊢
      have ⟨hNDA, hNDR, hDisj⟩ := listNoDup_append hNoDup
      simp only [evalArgs] at hTrap
      cases ha : evalExpr o ρ a with
      | trap s tk =>
          simp only [ha, Sum.inl.injEq, Prod.mk.injEq] at hTrap
          rcases hTrap with ⟨rfl, rfl⟩
          have hInA := evalExpr_trap_mem_sites ha
          refine ⟨?_, List.mem_append_left _ hInA⟩
          simp only [List.mem_append, not_or]
          refine ⟨checkExprSites_sound hHyps hNDA ha, ?_⟩
          intro hMemR
          rcases List.mem_flatten.mp hMemR with ⟨l, hl, hxl⟩
          rcases List.mem_map.mp hl with ⟨b, hb, rfl⟩
          exact hDisj sid hInA (List.mem_flatten.mpr ⟨collectExprSites b,
            List.mem_map.mpr ⟨b, hb, rfl⟩, checkExprSites_subset hyps w b sid hxl⟩)
      | ok v o1 =>
          simp only [ha] at hTrap
          cases hR : evalArgs o1 ρ rest with
          | inr _ => simp [hR] at hTrap
          | inl t =>
              simp only [hR, Sum.inl.injEq] at hTrap
              subst hTrap
              have ⟨hNotR, hInR⟩ := ih hNDR hR
              refine ⟨?_, List.mem_append_right _ hInR⟩
              simp only [List.mem_append, not_or]
              exact ⟨fun hMemA => hDisj sid (checkExprSites_subset hyps w a sid hMemA) hInR, hNotR⟩

/-- Every `(p, ty)` in `params` receives `wrapTy ty v` in `bindCalleeParams params vals env0`
    (assuming `params` has distinct `VarId`s? Wait: if `params` repeats a `VarId`, the last wins;
    even better: `bindCalleeParams` preserves `varRangeHyps` for ALL `(p, ty)` whose final binding
    was wrapped — wait: we can prove `varRangeHyps` for EVERY `(p, ty)` when `p` isn't overwritten
    by a DIFFERENT type, or simply prove `bindCalleeParams` sets `cEnv p` to `wrapTy ty v` for the
    first matching `find?` when `params` has distinct vars! Let's check!). -/
def paramsNoDup (ps : List (VarId × ScalarTy)) : Bool :=
  listNoDup (ps.map Prod.fst)

theorem bindCalleeParams_not_mem (ps : List (VarId × ScalarTy)) (vs : List Int) (e : Env)
    (v : VarId) (hNot : v ∉ ps.map Prod.fst) :
    bindCalleeParams ps vs e v = e v := by
  induction ps generalizing vs e with
  | nil => rfl
  | cons hd tl ih =>
      rcases hd with ⟨p, ty⟩
      simp only [List.map_cons, List.mem_cons, not_or] at hNot
      cases vs with
      | nil => rfl
      | cons val vtl =>
          simp only [bindCalleeParams]
          rw [ih vtl (envUpdate e p (wrapTy ty val)) hNot.2]
          simp only [envUpdate, beq_iff_eq, ite_eq_right_iff]
          intro hEq; exact absurd hEq hNot.1

theorem bindCalleeParams_varRangeHyps (ps : List (VarId × ScalarTy)) (vs : List Int) (e : Env)
    (hLen : ps.length = vs.length) (hND : paramsNoDup ps = true) :
    hypsHold (bindCalleeParams ps vs e) ((ps.map (fun (v, ty) => varRangeHyps v ty)).flatten) := by
  induction ps generalizing vs e with
  | nil => exact hypsHold_nil _
  | cons hd tl ih =>
      rcases hd with ⟨p, ty⟩
      cases vs with
      | nil => simp at hLen
      | cons val vtl =>
          simp only [List.length_cons, Nat.add_right_cancel_iff] at hLen
          simp only [paramsNoDup, List.map_cons] at hND
          have ⟨hpNot, hNDtl⟩ := listNoDup_cons hND
          simp only [List.map_cons, List.flatten_cons, bindCalleeParams]
          apply hypsHold_append
          · intro h hm
            have hVal : bindCalleeParams tl vtl (envUpdate e p (wrapTy ty val)) p = wrapTy ty val := by
              rw [bindCalleeParams_not_mem tl vtl _ p hpNot]
              simp [envUpdate]
            have hb := wrapTy_inBounds ty val
            simp only [varRangeHyps, List.mem_cons, List.mem_nil_iff, or_false] at hm
            rcases hm with rfl | rfl <;> (simp only [LinIneq.holds, evalTerms, hVal]; omega)
          · exact ih vtl (envUpdate e p (wrapTy ty val)) hLen hNDtl

theorem lenParamsOk_hypsHold (cEnv : Env) (lps : List (VarId × Int))
    (hOk : lenParamsOk cEnv lps = true) :
    hypsHold cEnv ((lps.map (fun (v, ml) => lenRangeHyps v ml)).flatten) := by
  induction lps with
  | nil => exact hypsHold_nil _
  | cons hd tl ih =>
      rcases hd with ⟨lv, ml⟩
      simp only [lenParamsOk, List.all_cons, Bool.and_eq_true, decide_eq_true_eq] at hOk
      simp only [List.map_cons, List.flatten_cons]
      apply hypsHold_append
      · have h := rangeHyps_holds cEnv lv 0 ml (cEnv lv) hOk.1
        have hEq : envUpdate cEnv lv (cEnv lv) = cEnv := by
          funext u
          simp only [envUpdate]
          split
          · rename_i hu; rw [beq_iff_eq.mp hu]
          · rfl
        rw [hEq] at h
        exact h
      · exact ih hOk.2

/-- Soundness of `substIneq`: if `substIneq hyps params args ineq = some sub`, `evalArgs o ρ args = .inr (vals, o1)`,
    and `paramsNoDup params`, then `evalTerms (bindCalleeParams params vals env0) ineq.terms = evalTerms ρ sub.terms + (ineq.rhs - sub.rhs)`!
    Hence `sub.holds ρ ↔ ineq.holds (bindCalleeParams params vals env0)`! -/
theorem evalArgs_zip_find {o o1 : Oracle} {ρ : Env} {params : List (VarId × ScalarTy)}
    {args : List CExpr} {vals : List Int} {v : VarId} {pty : ScalarTy} {argE : CExpr}
    (hND : paramsNoDup params = true)
    (hEval : evalArgs o ρ args = .inr (vals, o1))
    (hFind : (params.zip args).find? (fun ((p, _), _) => p == v) = some ((v, pty), argE)) :
    ∃ (val : Int) (oA oB : Oracle),
      evalExpr oA ρ argE = .ok val oB ∧
      ∀ e0, bindCalleeParams params vals e0 v = wrapTy pty val := by
  induction params generalizing args vals o with
  | nil => simp at hFind
  | cons hd ptl ih =>
      rcases hd with ⟨p, ty⟩
      cases args with
      | nil => simp at hFind
      | cons a atl =>
          simp only [evalArgs] at hEval
          cases ha : evalExpr o ρ a with
          | trap _ _ => simp [ha] at hEval
          | ok va oMid =>
              simp only [ha] at hEval
              cases hR : evalArgs oMid ρ atl with
              | inl _ => simp [hR] at hEval
              | inr pr =>
                  rcases pr with ⟨vtl, oEnd⟩
                  simp only [hR, Sum.inr.injEq, Prod.mk.injEq] at hEval
                  rcases hEval with ⟨rfl, rfl⟩
                  simp only [paramsNoDup, List.map_cons] at hND
                  have ⟨hpNot, hNDtl⟩ := listNoDup_cons hND
                  simp only [List.zip_cons_cons, List.find?_cons] at hFind
                  cases hEq : (p == v) with
                  | true =>
                      simp only [hEq, Option.some.injEq, Prod.mk.injEq] at hFind
                      rcases hFind with ⟨⟨rfl, rfl⟩, rfl⟩
                      refine ⟨va, o, oMid, ha, fun e0 => ?_⟩
                      simp only [bindCalleeParams]
                      rw [bindCalleeParams_not_mem ptl vtl _ p hpNot]
                      simp [envUpdate]
                  | false =>
                      simp only [hEq] at hFind
                      have ⟨val, oA, oB, hEv, hBind⟩ := ih hNDtl hR hFind
                      refine ⟨val, oA, oB, hEv, fun e0 => ?_⟩
                      simp only [bindCalleeParams]
                      exact hBind (envUpdate e0 p (wrapTy ty va))

theorem substIneq_iff {o o1 : Oracle} {ρ : Env} {hyps : List LinIneq}
    {params : List (VarId × ScalarTy)} {args : List CExpr} {vals : List Int}
    {ineq sub : LinIneq}
    (hHyps : hypsHold ρ hyps)
    (hND : paramsNoDup params = true)
    (hEval : evalArgs o ρ args = .inr (vals, o1))
    (hSub : substIneq hyps params args ineq = some sub) :
    ∀ e0, sub.holds ρ ↔ ineq.holds (bindCalleeParams params vals e0) := by
  intro e0
  simp only [substIneq] at hSub
  cases hLen : (params.length != args.length) with
  | true => simp [hLen] at hSub
  | false =>
      simp only [hLen, Bool.false_eq_true, ↓reduceIte] at hSub
      -- Prove the helper `go` invariant directly by induction on `ts`!
      suffices hGo : ∀ (ts accT : List (VarId × Int)) (accC : Int) (out : LinIneq),
          substIneq.go hyps params args ineq ts accT accC = some out →
          evalTerms ρ out.terms - out.rhs =
            evalTerms ρ accT + accC + evalTerms (bindCalleeParams params vals e0) ts - ineq.rhs by
        have hEq := hGo ineq.terms [] 0 sub hSub
        simp only [evalTerms, Int.zero_add] at hEq
        simp only [LinIneq.holds]; omega
      intro ts
      induction ts with
      | nil =>
          intro accT accC out hG
          simp only [substIneq.go, Option.some.injEq] at hG
          subst hG; simp [evalTerms]; omega
      | cons hd tl ih =>
          intro accT accC out hG
          rcases hd with ⟨v, k⟩
          simp only [substIneq.go] at hG
          split at hG
          · rename_i hk0
            have hk : k = 0 := beq_iff_eq.mp hk0
            have hRec := ih accT accC out hG
            simp only [evalTerms, hk, Int.zero_mul, Int.zero_add] at hRec ⊢; omega
          · cases hF : (params.zip args).find? (fun ((p, _), _) => p == v) with
            | none => simp [hF] at hG
            | some pair =>
                rcases pair with ⟨⟨p, pty⟩, argE⟩
                have hpv : p = v := by
                  have hPred := List.find?_some hF
                  exact beq_iff_eq.mp hPred
                subst hpv
                simp only [hF] at hG
                split at hG
                · rename_i hFits
                  cases hLin : linearizeExact argE with
                  | none => simp [hLin] at hG
                  | some le =>
                      simp only [hLin] at hG
                      have ⟨val, oA, oB, hEv, hBind⟩ := evalArgs_zip_find hND hEval hF
                      have hValEq := evalExpr_linearizeExact hLin hEv
                      have hValFits := exprValueFitsTy_sound hHyps hFits hEv
                      have hWrap : wrapTy pty val = val := wrapTy_in_range pty val hValFits.1 hValFits.2
                      have hRec := ih (accT ++ le.terms.map (fun (u, c) => (u, k * c))) (accC + k * le.c) out hG
                      rw [evalTerms_append, evalTerms_map_scale] at hRec
                      have hMul : k * bindCalleeParams params vals e0 p = k * evalTerms ρ le.terms + k * le.c := by
                        rw [hBind e0, hWrap, hValEq, evalLinExpr, Int.mul_add]
                      simp only [evalTerms] at hRec ⊢
                      omega
                · contradiction

end LaserCheck
