-- Laser v2 Edge-2 Statement-List Big-Step Soundness (`checkStmts_eval_sound`, `LLP 0019.000 §1.1`).
-- Zero `sorry`, zero `native_decide`, zero `@[extern]`/`@[implemented_by]`, standard 3 Lean axioms!
--
-- @ref LLP 0019.000#11-step-50--oracle-indexed-big-step-soundness-over-checkir--co-evolved-checkerproducer — StmtSoundness.lean

import LaserCheck.LeafStmtSoundness

namespace LaserCheck

theorem checkStmts_eval_sound
    (fns : List FnIr) (callees : List (FnIr × List Nat)) (approvedModSites : List SiteId)
    (fn : FnIr) (w : FnWitness)
    (hCallees : CalleeSound fns approvedModSites callees)
    (hCalleeWf : ∀ cf ce, (cf, ce) ∈ callees →
      paramsNoDup cf.params = true ∧
      (∀ lv ml, (lv, ml) ∈ cf.lenParams → (lv, .u32) ∈ cf.params)) :
    ∀ (fuel : Nat) (o : Oracle) (ρ : Env)
      (breakCut contCut : Option CutId) (contShift : Option (VarId × ScalarTy × Int))
      (hyps : List LinIneq) (stmts : List CStmt) (ensAlive : List Nat) (tagBase : Nat),
      hypsHold ρ hyps →
      listNoDup (collectStmtsSites stmts) = true →
      (∀ cid ∈ collectCalleeIds stmts, cid ∈ callees.map (fun (cf, _) => cf.id)) →
      (checkStmts callees fn w breakCut contCut contShift hyps stmts ensAlive tagBase).cutsOk = true →
      SitesBound (collectStmtsSites stmts) approvedModSites
        (checkStmts callees fn w breakCut contCut contShift hyps stmts ensAlive tagBase).sites →
      StmtSafe fn w breakCut contCut contShift approvedModSites
        (checkStmts callees fn w breakCut contCut contShift hyps stmts ensAlive tagBase)
        (evalStmts fns fuel o ρ stmts) := by
  intro fuel
  induction fuel using Nat.strongRecOn with
  | ind fuel ih =>
      cases fuel with
      | zero =>
          intro _ _ _ _ _ _ _ _ _ _ _ _ _ _
          simp only [evalStmts, StmtSafe]
      | succ fuel' =>
          intro o ρ breakCut contCut contShift hyps stmts ensAlive tagBase hHyps hND hAcy
          cases stmts with
          | nil =>
              intro _ _
              simp only [evalStmts, checkStmts, StmtSafe]
              exact hHyps
          | cons s rest =>
              simp only [collectStmtsSites] at hND
              have ⟨hNDS, hNDRest, hDisjSR⟩ := listNoDup_append hND
              have hAcyS : ∀ cid ∈ collectCalleeIdsStmt s, cid ∈ callees.map (fun (cf, _) => cf.id) :=
                fun cid h => hAcy cid (List.mem_append_left _ h)
              have hAcyRest : ∀ cid ∈ collectCalleeIds rest, cid ∈ callees.map (fun (cf, _) => cf.id) :=
                fun cid h => hAcy cid (List.mem_append_right _ h)
              intro hCuts hBound
              simp only [checkStmts, Bool.and_eq_true] at hCuts
              let r1 := checkOneStmt callees fn w breakCut contCut contShift hyps s ensAlive tagBase
              let r2 := checkStmts callees fn w breakCut contCut contShift r1.postHyps rest r1.ensOk (tagBase + 100)
              have hBound1 : SitesBound (collectStmtSites s) approvedModSites r1.sites := by
                intro sid hInS hInMod
                have hInAll : sid ∈ r1.sites ++ r2.sites :=
                  hBound sid (List.mem_append_left _ hInS) hInMod
                rcases List.mem_append.mp hInAll with h1 | h2
                · exact h1
                · exact absurd (checkStmts_sites_subset callees fn w breakCut contCut contShift _ rest _ _ sid h2)
                    (hDisjSR sid hInS)
              have hBound2 : SitesBound (collectStmtsSites rest) approvedModSites r2.sites := by
                intro sid hInR hInMod
                have hInAll : sid ∈ r1.sites ++ r2.sites :=
                  hBound sid (List.mem_append_right _ hInR) hInMod
                rcases List.mem_append.mp hInAll with h1 | h2
                · exact absurd hInR (hDisjSR sid (checkOneStmt_sites_subset callees fn w breakCut contCut contShift hyps s ensAlive tagBase sid h1))
                · exact h2
              have hOne : StmtSafe fn w breakCut contCut contShift approvedModSites r1
                  (evalOneStmt fns (evalStmts fns fuel') o ρ s) := by
                cases s with
                | assign dst ty rhs =>
                    simp only [evalOneStmt]
                    cases hE : evalExpr o ρ rhs with
                    | trap sOpt tk =>
                        cases sOpt with
                        | none => trivial
                        | some sid =>
                            exact trap_not_mod hBound1 (evalExpr_trap_mem_sites hE)
                              (checkExprSites_sound hHyps hNDS hE)
                    | ok v o1 =>
                        simp only [StmtSafe, r1, checkOneStmt]
                        exact applyAssignHyps_sound hHyps hE
                | checkRange s0 idx width lenVar incl =>
                    exact checkRange_eval_sound hHyps hNDS hBound1
                | sliceTail s0 dstLen srcLen off =>
                    exact sliceTail_eval_sound hHyps hNDS hBound1
                | sliceTake s0 dstLen srcLen lenE =>
                    exact sliceTake_eval_sound hHyps hNDS hBound1
                | fixedLen dstLen n =>
                    simp only [evalOneStmt, StmtSafe, r1, checkOneStmt]
                    apply hypsHold_append (dropVar_preserved ρ dstLen n hyps hHyps)
                    intro h hm
                    simp only [List.mem_cons, List.mem_nil_iff, or_false] at hm
                    rcases hm with rfl | rfl <;>
                      (simp only [LinIneq.holds, evalTerms, envUpdate, beq_self_eq_true, ↓reduceIte]; omega)
                | havoc vars =>
                    simp only [evalOneStmt, StmtSafe, r1, checkOneStmt]
                    exact applyHavocs_sound o ρ hyps vars hHyps
                | evalOnly e =>
                    simp only [evalOneStmt]
                    cases hE : evalExpr o ρ e with
                    | trap sOpt tk =>
                        cases sOpt with
                        | none => trivial
                        | some sid =>
                            exact trap_not_mod hBound1 (evalExpr_trap_mem_sites hE)
                              (checkExprSites_sound hHyps hNDS hE)
                    | ok _ _ => exact hHyps
                | ifElse cond tb eb jcut =>
                    simp only [collectStmtSites] at hNDS
                    have ⟨hNDCT, hNDE, hDisjCTE⟩ := listNoDup_append hNDS
                    have ⟨hNDC, hNDT, hDisjCT⟩ := listNoDup_append hNDCT
                    have hAcyT : ∀ cid ∈ collectCalleeIds tb, cid ∈ callees.map (fun (cf, _) => cf.id) :=
                      fun cid h => hAcyS cid (List.mem_append_left _ h)
                    have hAcyE : ∀ cid ∈ collectCalleeIds eb, cid ∈ callees.map (fun (cf, _) => cf.id) :=
                      fun cid h => hAcyS cid (List.mem_append_right _ h)
                    simp only [checkOneStmt, Bool.and_eq_true] at hCuts
                    rcases hCuts.1 with ⟨⟨⟨hCutsT, hCutsE⟩, hOkT⟩, hOkE⟩
                    let rT := checkStmts callees fn w breakCut contCut contShift (hyps ++ condHyps cond true) tb ensAlive (jcut * 100000 + 10000)
                    let rE := checkStmts callees fn w breakCut contCut contShift (hyps ++ condHyps cond false) eb rT.ensOk (jcut * 100000 + 50000)
                    have hBoundC : SitesBound (collectCondSites cond) approvedModSites (checkCondSites hyps w cond) := by
                      intro sid hInC hInMod
                      have hInAll : sid ∈ checkCondSites hyps w cond ++ rT.sites ++ rE.sites :=
                        hBound1 sid (List.mem_append_left _ (List.mem_append_left _ hInC)) hInMod
                      rcases List.mem_append.mp hInAll with h1 | h3
                      · rcases List.mem_append.mp h1 with hC | hT
                        · exact hC
                        · exact absurd (checkStmts_sites_subset callees fn w _ _ _ _ tb _ _ sid hT) (hDisjCT sid hInC)
                      · exact absurd (checkStmts_sites_subset callees fn w _ _ _ _ eb _ _ sid h3)
                          (hDisjCTE sid (List.mem_append_left _ hInC))
                    have hBoundT : SitesBound (collectStmtsSites tb) approvedModSites rT.sites := by
                      intro sid hInT hInMod
                      have hInAll : sid ∈ checkCondSites hyps w cond ++ rT.sites ++ rE.sites :=
                        hBound1 sid (List.mem_append_left _ (List.mem_append_right _ hInT)) hInMod
                      rcases List.mem_append.mp hInAll with h1 | h3
                      · rcases List.mem_append.mp h1 with hC | hT
                        · exact absurd hInT (hDisjCT sid (checkCondSites_subset hyps w cond sid hC))
                        · exact hT
                      · exact absurd (checkStmts_sites_subset callees fn w _ _ _ _ eb _ _ sid h3)
                          (hDisjCTE sid (List.mem_append_right _ hInT))
                    have hBoundE : SitesBound (collectStmtsSites eb) approvedModSites rE.sites := by
                      intro sid hInE hInMod
                      have hInAll : sid ∈ checkCondSites hyps w cond ++ rT.sites ++ rE.sites :=
                        hBound1 sid (List.mem_append_right _ hInE) hInMod
                      rcases List.mem_append.mp hInAll with h1 | h3
                      · rcases List.mem_append.mp h1 with hC | hT
                        · exact absurd hInE (hDisjCTE sid (List.mem_append_left _ (checkCondSites_subset hyps w cond sid hC)))
                        · exact absurd hInE (hDisjCTE sid (List.mem_append_right _ (checkStmts_sites_subset callees fn w _ _ _ _ tb _ _ sid hT)))
                      · exact h3
                    simp only [evalOneStmt]
                    cases hC : evalCond o ρ cond with
                    | trap sOpt tk =>
                        cases sOpt with
                        | none => trivial
                        | some sid =>
                            exact trap_not_mod hBoundC (evalCond_trap_mem_sites hC)
                              (checkCondSites_sound hHyps hNDC hC)
                    | ok b o1 =>
                        cases b with
                        | true =>
                            dsimp only
                            have hResT := ih fuel' (Nat.lt_succ_self fuel') o1 ρ breakCut contCut contShift
                              (hyps ++ condHyps cond true) tb ensAlive (jcut * 100000 + 10000)
                              (hypsHold_append hHyps (condHyps_sound hC)) hNDT hAcyT hCutsT hBoundT
                            cases hET : evalStmts fns fuel' o1 ρ tb with
                            | next _ ρ' =>
                                rw [hET] at hResT; simp only [StmtSafe, r1, checkOneStmt] at hResT ⊢
                                exact checkAllGoals_sound hResT hOkT
                            | ret rv _ ρ' =>
                                rw [hET] at hResT; simp only [StmtSafe, r1, checkOneStmt] at hResT ⊢
                                refine ⟨fun hRt hNone => ?_, fun ei hEi =>
                                  hResT.2 ei (checkStmts_ensOk_subset callees fn w breakCut contCut contShift _ eb _ _ ei hEi)⟩
                                have hNil := hResT.1 hRt hNone
                                cases hList : rE.ensOk with
                                | nil => rfl
                                | cons e0 _ =>
                                    have hm := checkStmts_ensOk_subset callees fn w breakCut contCut contShift _ eb _ _ e0 (hList ▸ List.mem_cons_self ..)
                                    rw [hNil] at hm; cases hm
                            | brk _ _ | cont _ _ => rw [hET] at hResT; exact hResT
                            | trap sOpt _ => rw [hET] at hResT; cases sOpt <;> exact hResT
                        | false =>
                            dsimp only
                            have hResE := ih fuel' (Nat.lt_succ_self fuel') o1 ρ breakCut contCut contShift
                              (hyps ++ condHyps cond false) eb rT.ensOk (jcut * 100000 + 50000)
                              (hypsHold_append hHyps (condHyps_sound hC)) hNDE hAcyE hCutsE hBoundE
                            cases hEE : evalStmts fns fuel' o1 ρ eb with
                            | next _ ρ' =>
                                rw [hEE] at hResE; simp only [StmtSafe, r1, checkOneStmt] at hResE ⊢
                                exact checkAllGoals_sound hResE hOkE
                            | ret _ _ _ | brk _ _ | cont _ _ => rw [hEE] at hResE; exact hResE
                            | trap sOpt _ => rw [hEE] at hResE; cases sOpt <;> exact hResE
                | forCounted iv ivTy startE endE hc body ec =>
                    simp only [collectStmtSites] at hNDS
                    have ⟨hNDSE, hNDBody, hDisjSEB⟩ := listNoDup_append hNDS
                    have ⟨hNDStart, hNDEnd, hDisjSE⟩ := listNoDup_append hNDSE
                    simp only [checkOneStmt, Bool.and_eq_true] at hCuts
                    rcases hCuts.1 with ⟨⟨⟨⟨⟨hNoWriteAll, hEndFitsAll⟩, hEntryOk⟩, hCutsB⟩, hBackOk⟩, hExitOk⟩
                    simp only [Bool.not_eq_true'] at hNoWriteAll hEndFitsAll
                    rcases hNoWriteAll with ⟨hNoWrite, hIvNotInEnd⟩
                    rcases hEndFitsAll with ⟨hEndFits, hEndLinOpt⟩
                    cases hEndLin : linearizeExact endE with
                    | none => simp [hEndLin] at hEndLinOpt
                    | some endLe =>
                        let headInv := lookupCut w hc
                        let guardHyps := condHyps (.lt (.var iv ivTy) endE) true
                        let rB := checkStmts callees fn w (some ec) (some hc) (some (iv, ivTy, 1))
                          (headInv ++ guardHyps) body ensAlive (hc * 100000 + 10000)
                        have hBoundStart : SitesBound (collectExprSites startE) approvedModSites (checkExprSites hyps w startE) := by
                          intro sid hIn hM
                          have hAll : sid ∈ (checkExprSites hyps w startE ++ checkExprSites hyps w endE) ++ rB.sites :=
                            hBound1 sid (List.mem_append_left _ (List.mem_append_left _ hIn)) hM
                          rcases List.mem_append.mp hAll with h1 | h3
                          · rcases List.mem_append.mp h1 with hS | hE
                            · exact hS
                            · exact absurd (checkExprSites_subset hyps w endE sid hE) (hDisjSE sid hIn)
                          · exact absurd (checkStmts_sites_subset callees fn w _ _ _ _ body _ _ sid h3)
                              (hDisjSEB sid (List.mem_append_left _ hIn))
                        have hBoundEnd : SitesBound (collectExprSites endE) approvedModSites (checkExprSites hyps w endE) := by
                          intro sid hIn hM
                          have hAll : sid ∈ (checkExprSites hyps w startE ++ checkExprSites hyps w endE) ++ rB.sites :=
                            hBound1 sid (List.mem_append_left _ (List.mem_append_right _ hIn)) hM
                          rcases List.mem_append.mp hAll with h1 | h3
                          · rcases List.mem_append.mp h1 with hS | hE
                            · exact absurd hIn (hDisjSE sid (checkExprSites_subset hyps w startE sid hS))
                            · exact hE
                          · exact absurd (checkStmts_sites_subset callees fn w _ _ _ _ body _ _ sid h3)
                              (hDisjSEB sid (List.mem_append_right _ hIn))
                        have hBoundBody : SitesBound (collectStmtsSites body) approvedModSites rB.sites := by
                          intro sid hIn hM
                          have hAll : sid ∈ (checkExprSites hyps w startE ++ checkExprSites hyps w endE) ++ rB.sites :=
                            hBound1 sid (List.mem_append_right _ hIn) hM
                          rcases List.mem_append.mp hAll with h1 | h3
                          · rcases List.mem_append.mp h1 with hS | hE
                            · exact absurd hIn (hDisjSEB sid (List.mem_append_left _ (checkExprSites_subset hyps w startE sid hS)))
                            · exact absurd hIn (hDisjSEB sid (List.mem_append_right _ (checkExprSites_subset hyps w endE sid hE)))
                          · exact h3
                        have hIvNotW : iv ∉ stmtsWrites body := by
                          simp only [bodyDoesNotWrite, List.all_cons, Bool.and_eq_true, Bool.not_eq_true'] at hNoWrite
                          intro hm
                          have hC : (stmtsWrites body).contains iv = true := List.contains_iff_mem.mpr hm
                          rw [hC] at hNoWrite; exact absurd hNoWrite.1 (by decide)
                        have hEndVarsNotW : ∀ v ∈ exprVars endE, v ∉ stmtsWrites body := by
                          simp only [bodyDoesNotWrite, List.all_cons, Bool.and_eq_true, List.all_eq_true, Bool.not_eq_true'] at hNoWrite
                          intro v hv hm
                          have hF := hNoWrite.2 v hv
                          have hC : (stmtsWrites body).contains v = true := List.contains_iff_mem.mpr hm
                          rw [hC] at hF; exact absurd hF (by decide)
                        have hIvNotEndMem : iv ∉ exprVars endE := by
                          intro hm
                          have hC : (exprVars endE).contains iv = true := List.contains_iff_mem.mpr hm
                          rw [hC] at hIvNotInEnd; exact absurd hIvNotInEnd (by decide)
                        have hLoop : ∀ (k : Nat), k ≤ fuel' →
                            ∀ (oL : Oracle) (ρL : Env) (svCur ev : Int),
                              (∀ oTmp, evalExpr oTmp ρL endE = .ok ev oTmp) →
                              ivTy.minVal ≤ ev ∧ ev ≤ ivTy.maxVal →
                              hypsHold (envUpdate ρL iv (wrapTy ivTy svCur)) headInv →
                              StmtSafe fn w breakCut contCut contShift approvedModSites r1
                                (if wrapTy ivTy svCur < ev then
                                  match evalStmts fns k oL (envUpdate ρL iv (wrapTy ivTy svCur)) body with
                                  | .next o3 e2 | .cont o3 e2 =>
                                      evalStmts fns k o3 e2 [.forCounted iv ivTy (.lit (wrapTy ivTy svCur + 1) ivTy) (.lit ev ivTy) hc body ec]
                                  | .brk o3 e2 => .next o3 e2
                                  | .ret rv o3 e2 => .ret rv o3 e2
                                  | .trap ts tk => .trap ts tk
                                else .next oL (envUpdate ρL iv (wrapTy ivTy svCur))) := by
                          intro k
                          induction k with
                          | zero =>
                              intro _ oL ρL svCur ev hEndVal _ hHead
                              by_cases hLt : wrapTy ivTy svCur < ev
                              · simp only [hLt, ↓reduceIte, evalStmts, StmtSafe]
                              · simp only [hLt, ↓reduceIte, StmtSafe, r1, checkOneStmt]
                                have hEvEnv : evalExpr oL (envUpdate ρL iv (wrapTy ivTy svCur)) endE = .ok ev oL := by
                                  rw [evalExpr_env_agree (ρ2 := ρL) (fun v hv => by
                                    simp only [envUpdate, beq_iff_eq, ite_eq_right_iff]
                                    intro hEq; exact absurd (hEq ▸ hv) hIvNotEndMem)]
                                  exact hEndVal oL
                                have hCondF : evalCond oL (envUpdate ρL iv (wrapTy ivTy svCur)) (.lt (.var iv ivTy) endE) = .ok false oL := by
                                  simp only [evalCond, evalExpr, envUpdate, beq_self_eq_true, ↓reduceIte, hEvEnv]
                                  simp [decide_eq_false hLt]
                                exact checkAllGoals_sound (hypsHold_append hHead (condHyps_sound hCondF)) hExitOk
                          | succ k' ihk =>
                              intro hkLe oL ρL svCur ev hEndVal hEvB hHead
                              let ρIter := envUpdate ρL iv (wrapTy ivTy svCur)
                              have hEvIter : evalExpr oL ρIter endE = .ok ev oL := by
                                rw [evalExpr_env_agree (ρ2 := ρL) (fun v hv => by
                                  simp only [ρIter, envUpdate, beq_iff_eq, ite_eq_right_iff]
                                  intro hEq; exact absurd (hEq ▸ hv) hIvNotEndMem)]
                                exact hEndVal oL
                              by_cases hLt : wrapTy ivTy svCur < ev
                              · simp only [hLt, ↓reduceIte]
                                have hCondT : evalCond oL ρIter (.lt (.var iv ivTy) endE) = .ok true oL := by
                                  simp only [evalCond, evalExpr, ρIter, envUpdate, beq_self_eq_true, ↓reduceIte, hEvIter]
                                  simp [decide_eq_true hLt]
                                have hResB := ih (k' + 1) (Nat.lt_succ_of_le hkLe) oL ρIter
                                  (some ec) (some hc) (some (iv, ivTy, 1))
                                  (headInv ++ guardHyps) body ensAlive (hc * 100000 + 10000)
                                  (hypsHold_append hHead (condHyps_sound hCondT)) hNDBody hAcyS hCutsB hBoundBody
                                have hPresIv := evalStmts_preserves_not_written fns (k' + 1) oL ρIter body iv hIvNotW
                                have hPresEnd : ∀ v ∈ exprVars endE,
                                    stmtPreservesVar v ρIter (evalStmts fns (k' + 1) oL ρIter body) :=
                                  fun v hv => evalStmts_preserves_not_written fns (k' + 1) oL ρIter body v (hEndVarsNotW v hv)
                                have hSwBounds := wrapTy_inBounds ivTy svCur
                                have hNextNoWrap : wrapTy ivTy (wrapTy ivTy svCur + 1) = wrapTy ivTy svCur + 1 :=
                                  wrapTy_in_range ivTy (wrapTy ivTy svCur + 1) (by omega) (by omega)
                                cases hEB : evalStmts fns (k' + 1) oL ρIter body with
                                | next o3 e2 =>
                                    rw [hEB] at hResB hPresIv
                                    simp only [stmtPreservesVar] at hPresIv
                                    have he2Iv : e2 iv = wrapTy ivTy svCur := by
                                      rw [hPresIv]; simp [ρIter, envUpdate]
                                    have hEndE2 : ∀ oTmp, evalExpr oTmp e2 endE = .ok ev oTmp := by
                                      intro oTmp
                                      rw [evalExpr_env_agree (ρ2 := ρIter) (fun v hv => by
                                        have hp := hPresEnd v hv; rw [hEB] at hp; exact hp)]
                                      exact evalExpr_linearize_oracle_indep hEndLin hEvIter
                                    have hBackHyps : hypsHold (envUpdate e2 iv (wrapTy ivTy (wrapTy ivTy svCur + 1)))
                                        (rB.postHyps.map (shiftVarInIneq iv 1) ++ varRangeHyps iv ivTy) := by
                                      apply hypsHold_append
                                      · intro h hm
                                        rcases List.mem_map.mp hm with ⟨old, hOld, rfl⟩
                                        rw [hNextNoWrap, ← he2Iv]
                                        exact shiftVarInIneq_sound e2 iv 1 old (hResB old hOld)
                                      · exact varRangeHyps_holds e2 iv ivTy (wrapTy ivTy svCur + 1)
                                    have hNextHead : hypsHold (envUpdate e2 iv (wrapTy ivTy (wrapTy ivTy svCur + 1))) headInv :=
                                      checkAllGoals_sound hBackHyps hBackOk
                                    simp only [evalStmts, evalOneStmt, evalExpr]
                                    have hSub := ihk (Nat.le_of_succ_le hkLe) o3 e2 (wrapTy ivTy svCur + 1) ev hEndE2 hEvB hNextHead
                                    cases hSubOut : (if wrapTy ivTy (wrapTy ivTy svCur + 1) < ev then
                                      match evalStmts fns k' o3 (envUpdate e2 iv (wrapTy ivTy (wrapTy ivTy svCur + 1))) body with
                                      | .next o4 e3 | .cont o4 e3 =>
                                          evalStmts fns k' o4 e3 [.forCounted iv ivTy (.lit (wrapTy ivTy (wrapTy ivTy svCur + 1) + 1) ivTy) (.lit ev ivTy) hc body ec]
                                      | .brk o4 e3 => .next o4 e3
                                      | .ret rv o4 e3 => .ret rv o4 e3
                                      | .trap ts tk => .trap ts tk
                                    else .next o3 (envUpdate e2 iv (wrapTy ivTy (wrapTy ivTy svCur + 1)))) with
                                    | next o4 e3 =>
                                        rw [hSubOut] at hSub
                                        cases k' with
                                        | zero => simp only [evalStmts, StmtSafe]
                                        | succ _ => simp only [evalStmts]; exact hSub
                                    | ret _ _ _ | brk _ _ | cont _ _ | trap _ _ =>
                                        rw [hSubOut] at hSub; exact hSub
                                | cont o3 e2 =>
                                    rw [hEB] at hResB hPresIv
                                    simp only [stmtPreservesVar] at hPresIv
                                    have he2Iv : e2 iv = wrapTy ivTy svCur := by
                                      rw [hPresIv]; simp [ρIter, envUpdate]
                                    have hEndE2 : ∀ oTmp, evalExpr oTmp e2 endE = .ok ev oTmp := by
                                      intro oTmp
                                      rw [evalExpr_env_agree (ρ2 := ρIter) (fun v hv => by
                                        have hp := hPresEnd v hv; rw [hEB] at hp; exact hp)]
                                      exact evalExpr_linearize_oracle_indep hEndLin hEvIter
                                    have hNextHead : hypsHold (envUpdate e2 iv (wrapTy ivTy (wrapTy ivTy svCur + 1))) headInv := by
                                      have hCont := hResB hc rfl
                                      simp only [contHolds, he2Iv] at hCont
                                      rw [hNextNoWrap]
                                      exact hCont ⟨by omega, by omega⟩
                                    simp only [evalStmts, evalOneStmt, evalExpr]
                                    have hSub := ihk (Nat.le_of_succ_le hkLe) o3 e2 (wrapTy ivTy svCur + 1) ev hEndE2 hEvB hNextHead
                                    cases hSubOut : (if wrapTy ivTy (wrapTy ivTy svCur + 1) < ev then
                                      match evalStmts fns k' o3 (envUpdate e2 iv (wrapTy ivTy (wrapTy ivTy svCur + 1))) body with
                                      | .next o4 e3 | .cont o4 e3 =>
                                          evalStmts fns k' o4 e3 [.forCounted iv ivTy (.lit (wrapTy ivTy (wrapTy ivTy svCur + 1) + 1) ivTy) (.lit ev ivTy) hc body ec]
                                      | .brk o4 e3 => .next o4 e3
                                      | .ret rv o4 e3 => .ret rv o4 e3
                                      | .trap ts tk => .trap ts tk
                                    else .next o3 (envUpdate e2 iv (wrapTy ivTy (wrapTy ivTy svCur + 1)))) with
                                    | next o4 e3 =>
                                        rw [hSubOut] at hSub
                                        cases k' with
                                        | zero => simp only [evalStmts, StmtSafe]
                                        | succ _ => simp only [evalStmts]; exact hSub
                                    | ret _ _ _ | brk _ _ | cont _ _ | trap _ _ =>
                                        rw [hSubOut] at hSub; exact hSub
                                | brk o3 e2 =>
                                    rw [hEB] at hResB
                                    simp only [StmtSafe, r1, checkOneStmt] at hResB ⊢
                                    exact hResB ec rfl
                                | ret rv o3 e2 => rw [hEB] at hResB; exact hResB
                                | trap sOpt tk => rw [hEB] at hResB; cases sOpt <;> exact hResB
                              · simp only [hLt, ↓reduceIte, StmtSafe, r1, checkOneStmt]
                                have hCondF : evalCond oL ρIter (.lt (.var iv ivTy) endE) = .ok false oL := by
                                  simp only [evalCond, evalExpr, ρIter, envUpdate, beq_self_eq_true, ↓reduceIte, hEvIter]
                                  simp [decide_eq_false hLt]
                                exact checkAllGoals_sound (hypsHold_append hHead (condHyps_sound hCondF)) hExitOk
                        simp only [evalOneStmt]
                        cases hS : evalExpr o ρ startE with
                        | trap sOpt tk =>
                            cases sOpt with
                            | none => trivial
                            | some sid =>
                                exact trap_not_mod hBoundStart (evalExpr_trap_mem_sites hS)
                                  (checkExprSites_sound hHyps hNDStart hS)
                        | ok sv o1 =>
                            dsimp only
                            cases hE : evalExpr o1 ρ endE with
                            | trap sOpt tk =>
                                cases sOpt with
                                | none => trivial
                                | some sid =>
                                    exact trap_not_mod hBoundEnd (evalExpr_trap_mem_sites hE)
                                      (checkExprSites_sound hHyps hNDEnd hE)
                            | ok ev o2 =>
                                dsimp only
                                have hNoAdv := evalExpr_linearize_no_advance hEndLin hE
                                subst hNoAdv
                                have hEndAll : ∀ oTmp, evalExpr oTmp ρ endE = .ok ev oTmp :=
                                  fun oTmp => evalExpr_linearize_oracle_indep hEndLin hE
                                have hEvB := exprValueFitsTy_sound hHyps hEndFits hE
                                have hEntryHyps := applyAssignHyps_sound (w := w) (dst := iv) (ty := ivTy) (tag := tagBase) hHyps hS
                                have hEntryHead := checkAllGoals_sound hEntryHyps hEntryOk
                                exact hLoop fuel' (Nat.le_refl fuel') o2 ρ sv ev hEndAll hEvB hEntryHead
                | whileLoop cond hc body ec =>
                    simp only [collectStmtSites] at hNDS
                    have ⟨hNDC, hNDB, hDisjCB⟩ := listNoDup_append hNDS
                    simp only [checkOneStmt, Bool.and_eq_true] at hCuts
                    rcases hCuts.1 with ⟨⟨⟨hEntryOk, hCutsB⟩, hBackOk⟩, hExitOk⟩
                    let headInv := lookupCut w hc
                    let rB := checkStmts callees fn w (some ec) (some hc) none
                      (headInv ++ condHyps cond true) body ensAlive (hc * 100000 + 10000)
                    have hBoundC : SitesBound (collectCondSites cond) approvedModSites (checkCondSites headInv w cond) := by
                      intro sid hInC hM
                      have hAll : sid ∈ checkCondSites headInv w cond ++ rB.sites :=
                        hBound1 sid (List.mem_append_left _ hInC) hM
                      rcases List.mem_append.mp hAll with hC | hB
                      · exact hC
                      · exact absurd (checkStmts_sites_subset callees fn w _ _ _ _ body _ _ sid hB) (hDisjCB sid hInC)
                    have hBoundB : SitesBound (collectStmtsSites body) approvedModSites rB.sites := by
                      intro sid hInB hM
                      have hAll : sid ∈ checkCondSites headInv w cond ++ rB.sites :=
                        hBound1 sid (List.mem_append_right _ hInB) hM
                      rcases List.mem_append.mp hAll with hC | hB
                      · exact absurd hInB (hDisjCB sid (checkCondSites_subset headInv w cond sid hC))
                      · exact hB
                    have hWLoop : ∀ (k : Nat), k ≤ fuel' →
                        ∀ (oL : Oracle) (ρL : Env),
                          hypsHold ρL headInv →
                          StmtSafe fn w breakCut contCut contShift approvedModSites r1
                            (evalOneStmt fns (evalStmts fns k) oL ρL (.whileLoop cond hc body ec)) := by
                      intro k
                      induction k with
                      | zero =>
                          intro _ oL ρL hHead
                          simp only [evalOneStmt]
                          cases hC : evalCond oL ρL cond with
                          | trap sOpt tk =>
                              cases sOpt with
                              | none => trivial
                              | some sid =>
                                  exact trap_not_mod hBoundC (evalCond_trap_mem_sites hC)
                                    (checkCondSites_sound hHead hNDC hC)
                          | ok b o1 =>
                              cases b with
                              | false =>
                                  simp only [StmtSafe, r1, checkOneStmt]
                                  exact checkAllGoals_sound (hypsHold_append hHead (condHyps_sound hC)) hExitOk
                              | true => simp only [evalStmts, StmtSafe]
                      | succ k' ihk =>
                          intro hkLe oL ρL hHead
                          simp only [evalOneStmt]
                          cases hC : evalCond oL ρL cond with
                          | trap sOpt tk =>
                              cases sOpt with
                              | none => trivial
                              | some sid =>
                                  exact trap_not_mod hBoundC (evalCond_trap_mem_sites hC)
                                    (checkCondSites_sound hHead hNDC hC)
                          | ok b o1 =>
                              cases b with
                              | false =>
                                  simp only [StmtSafe, r1, checkOneStmt]
                                  exact checkAllGoals_sound (hypsHold_append hHead (condHyps_sound hC)) hExitOk
                              | true =>
                                  dsimp only
                                  have hResB := ih (k' + 1) (Nat.lt_succ_of_le hkLe) o1 ρL
                                    (some ec) (some hc) none
                                    (headInv ++ condHyps cond true) body ensAlive (hc * 100000 + 10000)
                                    (hypsHold_append hHead (condHyps_sound hC)) hNDB hAcyS hCutsB hBoundB
                                  cases hEB : evalStmts fns (k' + 1) o1 ρL body with
                                  | next o2 e2 =>
                                      rw [hEB] at hResB
                                      have hNextHead : hypsHold e2 headInv := checkAllGoals_sound hResB hBackOk
                                      simp only [evalStmts]
                                      have hSub := ihk (Nat.le_of_succ_le hkLe) o2 e2 hNextHead
                                      cases hSubOut : evalOneStmt fns (evalStmts fns k') o2 e2 (.whileLoop cond hc body ec) with
                                      | next o4 e3 =>
                                          rw [hSubOut] at hSub
                                          cases k' with
                                          | zero => simp only [evalStmts, StmtSafe]
                                          | succ _ => simp only [evalStmts]; exact hSub
                                      | ret _ _ _ | brk _ _ | cont _ _ | trap _ _ =>
                                          rw [hSubOut] at hSub; exact hSub
                                  | cont o2 e2 =>
                                      rw [hEB] at hResB
                                      have hNextHead : hypsHold e2 headInv := hResB hc rfl
                                      simp only [evalStmts]
                                      have hSub := ihk (Nat.le_of_succ_le hkLe) o2 e2 hNextHead
                                      cases hSubOut : evalOneStmt fns (evalStmts fns k') o2 e2 (.whileLoop cond hc body ec) with
                                      | next o4 e3 =>
                                          rw [hSubOut] at hSub
                                          cases k' with
                                          | zero => simp only [evalStmts, StmtSafe]
                                          | succ _ => simp only [evalStmts]; exact hSub
                                      | ret _ _ _ | brk _ _ | cont _ _ | trap _ _ =>
                                          rw [hSubOut] at hSub; exact hSub
                                  | brk o2 e2 =>
                                      rw [hEB] at hResB; simp only [StmtSafe, r1, checkOneStmt] at hResB ⊢
                                      exact hResB ec rfl
                                  | ret _ _ _ => rw [hEB] at hResB; exact hResB
                                  | trap sOpt _ => rw [hEB] at hResB; cases sOpt <;> exact hResB
                    exact hWLoop fuel' (Nat.le_refl fuel') o ρ (checkAllGoals_sound hHyps hEntryOk)
                | call s0 cid args dst havocs pcut =>
                    simp only [collectStmtSites] at hNDS
                    have ⟨hs0Not, hNDArgs⟩ := listNoDup_cons hNDS
                    simp only [checkOneStmt] at hCuts
                    have hCutOk := hCuts.1
                    have hArgNotS0 : s0 ∉ (args.map (checkExprSites hyps w)).flatten := by
                      intro hm
                      rcases List.mem_flatten.mp hm with ⟨l, hl, hxl⟩
                      rcases List.mem_map.mp hl with ⟨a, ha, rfl⟩
                      exact hs0Not (List.mem_flatten.mpr ⟨collectExprSites a, List.mem_map.mpr ⟨a, ha, rfl⟩,
                        checkExprSites_subset hyps w a s0 hxl⟩)
                    simp only [evalOneStmt]
                    cases hA : evalArgs o ρ args with
                    | inl pair =>
                        rcases pair with ⟨sOpt, tk⟩
                        cases sOpt with
                        | none => trivial
                        | some sid =>
                            have ⟨hNotArgs, hInArgs⟩ := evalArgs_trap_sound (w := w) hHyps hNDArgs hA
                            have hNe : sid ≠ s0 := fun hEq => hs0Not (hEq ▸ hInArgs)
                            have hNotR1 : sid ∉ r1.sites := by
                              intro hm; simp only [r1, checkOneStmt] at hm
                              have hIte : ∀ (b : Bool) (x : SiteId) (l : List SiteId),
                                  sid ∈ (if b = true then x :: l else l) → sid = x ∨ sid ∈ l := by
                                intro b x l h; cases b <;> simp only [↓reduceIte, Bool.false_eq_true] at h
                                · exact Or.inr h
                                · exact List.mem_cons.mp h
                              rcases hIte _ s0 _ hm with hEq | hIn
                              · exact hNe hEq
                              · exact hNotArgs hIn
                            exact trap_not_mod hBound1 (List.mem_cons_of_mem _ hInArgs) hNotR1
                    | inr pair =>
                        rcases pair with ⟨vals, o1⟩
                        dsimp only
                        have hCidInCallees : cid ∈ callees.map (fun (cf, _) => cf.id) :=
                          hAcyS cid (by simp [collectCalleeIdsStmt])
                        cases hCFind : callees.find? (fun (cf, _) => cf.id == cid) with
                        | none =>
                            rcases List.mem_map.mp hCidInCallees with ⟨⟨cf0, ce0⟩, hm0, heq0⟩
                            have hNot := List.find?_eq_none.mp hCFind (cf0, ce0) hm0
                            simp [heq0] at hNot
                        | some cpair =>
                            rcases cpair with ⟨cf, certEns⟩
                            have hInCallees : (cf, certEns) ∈ callees := List.mem_of_find?_eq_some hCFind
                            have hCidEq : cf.id = cid := beq_iff_eq.mp (by simpa using List.find?_some hCFind)
                            have ⟨hFnsFind, hCalleeBody⟩ := hCallees cf certEns hInCallees
                            have ⟨hNDParams, hLpsInP⟩ := hCalleeWf cf certEns hInCallees
                            rw [hCidEq] at hFnsFind
                            rw [hFnsFind]
                            dsimp only
                            have hEvalArgsLen : vals.length = args.length := evalArgs_length hA
                            by_cases hLenNe : (cf.params.length != vals.length) = true
                            · simp only [hLenNe, ↓reduceIte, StmtSafe]
                              have hLenNeArgs : (cf.params.length != args.length) = true := by rw [← hEvalArgsLen]; exact hLenNe
                              have hS0NotR1 : s0 ∉ r1.sites := by
                                simp only [r1, checkOneStmt, hCFind, hLenNeArgs, ↓reduceIte, Bool.false_eq_true]
                                exact hArgNotS0
                              exact trap_not_mod hBound1 (List.mem_cons_self ..) hS0NotR1
                            · have hLenNeF : (cf.params.length != vals.length) = false := by
                                cases h : (cf.params.length != vals.length)
                                · rfl
                                · exact absurd h hLenNe
                              simp only [hLenNeF, Bool.false_eq_true, ↓reduceIte]
                              have hLenEqVals : cf.params.length = vals.length := bne_eq_false_iff_eq.mp hLenNeF
                              have hLenEqArgs : cf.params.length = args.length := hLenEqVals.trans hEvalArgsLen
                              have hLenF : (cf.params.length != args.length) = false := bne_eq_false_iff_eq.mpr hLenEqArgs
                              let cEnv := bindCalleeParams cf.params vals (fun _ => 0)
                              by_cases hPreBad : (!(lenParamsOk cEnv cf.lenParams &&
                                  cf.requires.all (fun r => decide (evalTerms cEnv r.terms ≤ r.rhs)))) = true
                              · have hS0NotR1 : s0 ∉ r1.sites := by
                                  intro hM
                                  simp only [r1, checkOneStmt, hCFind, hLenF, Bool.false_eq_true, ↓reduceIte] at hM
                                  cases hLP : calleeLenParamGoals hyps cf.params args cf.lenParams with
                                  | none =>
                                      simp only [hLP, Bool.false_and, Bool.false_eq_true, ↓reduceIte] at hM
                                      exact hArgNotS0 hM
                                  | some lgs =>
                                      cases hRQ : substAllReqs hyps cf.params args cf.requires with
                                      | none =>
                                          simp only [hLP, hRQ, Bool.false_and, Bool.false_eq_true, ↓reduceIte] at hM
                                          exact hArgNotS0 hM
                                      | some rs =>
                                          simp only [hLP, hRQ] at hM
                                          split at hM
                                          · rename_i hROkAll
                                            simp only [Bool.and_eq_true] at hROkAll
                                            have hGoalsHold := checkAllGoals_sound hHyps hROkAll.1
                                            have hLpOk := calleeLenParamGoals_sound hHyps hNDParams hA hLenEqVals hLP
                                              (fun h hm => hGoalsHold h (List.mem_append_left _ hm)) hLpsInP
                                            have hReqOk := substAllReqs_sound hHyps hNDParams hA hRQ
                                              (fun h hm => hGoalsHold h (List.mem_append_right _ hm))
                                            have hBoth : (lenParamsOk cEnv cf.lenParams &&
                                                cf.requires.all (fun r => decide (evalTerms cEnv r.terms ≤ r.rhs))) = true := by
                                              simp only [cEnv, hLpOk, hReqOk, Bool.and_self]
                                            rw [hBoth] at hPreBad; exact absurd hPreBad (by decide)
                                          · exact hArgNotS0 hM
                                simp only [cEnv] at hPreBad
                                simp only [hPreBad, ↓reduceIte, StmtSafe]
                                exact trap_not_mod hBound1 (List.mem_cons_self ..) hS0NotR1
                              · have hPreBadF : (!(lenParamsOk cEnv cf.lenParams &&
                                    cf.requires.all (fun r => decide (evalTerms cEnv r.terms ≤ r.rhs)))) = false := by
                                  cases h : (!(lenParamsOk cEnv cf.lenParams &&
                                      cf.requires.all (fun r => decide (evalTerms cEnv r.terms ≤ r.rhs))))
                                  · rfl
                                  · exact absurd h hPreBad
                                have hPreBadF' : (!(lenParamsOk (bindCalleeParams cf.params vals (fun _ => 0)) cf.lenParams &&
                                    cf.requires.all (fun r => decide (evalTerms (bindCalleeParams cf.params vals (fun _ => 0)) r.terms ≤ r.rhs)))) = false := hPreBadF
                                simp only [hPreBadF', Bool.false_eq_true, ↓reduceIte]
                                have hPreOk : lenParamsOk cEnv cf.lenParams = true ∧
                                    cf.requires.all (fun r => decide (evalTerms cEnv r.terms ≤ r.rhs)) = true := by
                                  cases hL : lenParamsOk cEnv cf.lenParams <;>
                                  cases hR : cf.requires.all (fun r => decide (evalTerms cEnv r.terms ≤ r.rhs)) <;>
                                    simp [hL, hR] at hPreBadF ⊢
                                rcases hPreOk with ⟨hLpOk, hReqOk⟩
                                have hEntryCf : hypsHold cEnv (fnEntryHyps cf) := by
                                  simp only [fnEntryHyps]
                                  apply hypsHold_append
                                  · exact hypsHold_append (bindCalleeParams_varRangeHyps cf.params vals _ hLenEqVals hNDParams)
                                      (lenParamsOk_hypsHold cEnv cf.lenParams hLpOk)
                                  · intro h hm
                                    have hAll : decide (evalTerms cEnv h.terms ≤ h.rhs) = true := List.all_eq_true.mp hReqOk h hm
                                    exact of_decide_eq_true (p := evalTerms cEnv h.terms ≤ h.rhs) hAll
                                have hCfRes := hCalleeBody fuel' o1 cEnv hEntryCf
                                have hCutOk' : checkAllGoals (callPostHyps hyps args dst havocs cf certEns)
                                    (lookupCut w pcut) (lookupCutCerts w pcut 0) = true := by
                                  simp only [hCFind, hLenF, Bool.false_eq_true, ↓reduceIte] at hCutOk
                                  exact hCutOk
                                cases hBOut : evalStmts fns fuel' o1 cEnv cf.body with
                                | trap sOpt tk =>
                                    rw [hBOut] at hCfRes
                                    cases sOpt with
                                    | none => trivial
                                    | some sid => exact hCfRes
                                | brk _ _ | cont _ _ => trivial
                                | next o2 _ =>
                                    rw [hBOut] at hCfRes
                                    have hCutUse := checkAllGoals_sound (callPostHyps_next_sound (o2 := o2) hHyps hCfRes) hCutOk'
                                    simp only [StmtSafe, r1, checkOneStmt]
                                    cases hDst : dst with
                                    | none => simpa [callNextEnv, hDst] using hCutUse
                                    | some d =>
                                        cases hRt : cf.retTy with
                                        | none => simpa [callNextEnv, hDst, hRt] using hCutUse
                                        | some rty => simpa [callNextEnv, hDst, hRt] using hCutUse
                                | ret rvOpt o2 ρRet =>
                                    rw [hBOut] at hCfRes
                                    rcases hCfRes with ⟨hNoneNil, hEnsAll⟩
                                    have hCutUse := checkAllGoals_sound (callPostHyps_ret_sound (o2 := o2) hHyps hA hNoneNil hEnsAll) hCutOk'
                                    simp only [StmtSafe, r1, checkOneStmt]
                                    cases hDst : dst with
                                    | none => cases rvOpt <;> cases hRt : cf.retTy <;> simpa [callRetEnv, hDst, hRt] using hCutUse
                                    | some d =>
                                        cases rvOpt with
                                        | none => cases hRt : cf.retTy <;> simpa [callRetEnv, hDst, hRt] using hCutUse
                                        | some rv => cases hRt : cf.retTy <;> simpa [callRetEnv, hDst, hRt] using hCutUse
                | ret valOpt =>
                    exact ret_eval_sound hHyps hNDS hBound1
                | breakStmt =>
                    simp only [evalOneStmt, StmtSafe, checkOneStmt] at hCuts ⊢
                    intro bc hBc
                    rw [hBc] at hCuts
                    exact checkAllGoals_sound hHyps hCuts.1
                | contStmt =>
                    simp only [evalOneStmt, StmtSafe, checkOneStmt] at hCuts ⊢
                    intro cc hCc
                    rw [hCc] at hCuts
                    cases contShift with
                    | none => exact checkAllGoals_sound hHyps hCuts.1
                    | some cs =>
                        rcases cs with ⟨iv, ivTy, delta⟩
                        intro hInB
                        have hSh : hypsHold (envUpdate ρ iv (ρ iv + delta)) (hyps.map (shiftVarInIneq iv delta) ++ varRangeHyps iv ivTy) := by
                          apply hypsHold_append
                          · intro h hm
                            rcases List.mem_map.mp hm with ⟨old, hOld, rfl⟩
                            exact shiftVarInIneq_sound ρ iv delta old (hHyps old hOld)
                          · have hW := wrapTy_in_range ivTy (ρ iv + delta) hInB.1 hInB.2
                            rw [← hW]; exact varRangeHyps_holds ρ iv ivTy (ρ iv + delta)
                        exact checkAllGoals_sound hSh hCuts.1
              -- Combine `hOne` with `rest`!
              simp only [evalStmts]
              cases hStepEq : evalOneStmt fns (evalStmts fns fuel') o ρ s with
              | next o' ρ1 =>
                  rw [hStepEq] at hOne
                  dsimp only
                  have hRest := ih fuel' (Nat.lt_succ_self fuel') o' ρ1 breakCut contCut contShift
                    r1.postHyps rest r1.ensOk (tagBase + 100) hOne hNDRest hAcyRest hCuts.2 hBound2
                  cases hR : evalStmts fns fuel' o' ρ1 rest with
                  | next _ _ | brk _ _ | cont _ _ | ret _ _ _ | trap _ _ =>
                      rw [hR] at hRest; simpa only [StmtSafe, checkStmts] using hRest
              | trap sOpt tk =>
                  rw [hStepEq] at hOne
                  cases sOpt with
                  | none => trivial
                  | some sid => exact hOne
              | brk _ _ | cont _ _ =>
                  rw [hStepEq] at hOne; exact hOne
              | ret rv _ ρ' =>
                  rw [hStepEq] at hOne
                  simp only [StmtSafe, checkStmts] at hOne ⊢
                  refine ⟨fun hRt hNone => ?_, fun ei hEi =>
                    hOne.2 ei (checkStmts_ensOk_subset callees fn w breakCut contCut contShift _ rest _ _ ei hEi)⟩
                  have hNil := hOne.1 hRt hNone
                  cases hList : r2.ensOk with
                  | nil => rfl
                  | cons e0 _ =>
                      have hm := checkStmts_ensOk_subset callees fn w breakCut contCut contShift _ rest _ _ e0 (hList ▸ List.mem_cons_self ..)
                      rw [hNil] at hm; cases hm

end LaserCheck
