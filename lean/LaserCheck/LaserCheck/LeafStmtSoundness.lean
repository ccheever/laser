-- Laser v2 Edge-2 Leaf Statement Soundness (`assign`, `checkRange`, `sliceTail`, `sliceTake`, `fixedLen`, `havoc`, `evalOnly`, `ret`, `break`, `cont`).
-- Zero `sorry`, zero `native_decide`, zero `@[extern]`/`@[implemented_by]`, standard 3 Lean axioms!
--
-- @ref LLP 0019.000#11-step-50--oracle-indexed-big-step-soundness-over-checkir--co-evolved-checkerproducer — LeafStmtSoundness.lean

import LaserCheck.StmtHelpers

namespace LaserCheck

theorem checkRange_eval_sound {fns : List FnIr} {callees : List (FnIr × List Nat)}
    {approvedModSites : List SiteId} {fn : FnIr} {w : FnWitness}
    {breakCut contCut : Option CutId} {contShift : Option (VarId × ScalarTy × Int)}
    {fuel' : Nat} {o : Oracle} {ρ : Env} {hyps : List LinIneq} {ensAlive : List Nat} {tagBase : Nat}
    {s0 : SiteId} {idx : CExpr} {width : Int} {lenVar : VarId} {incl : Bool}
    (hHyps : hypsHold ρ hyps)
    (hNDS : listNoDup (collectStmtSites (.checkRange s0 idx width lenVar incl)) = true)
    (hBound1 : SitesBound (collectStmtSites (.checkRange s0 idx width lenVar incl)) approvedModSites
      (checkOneStmt callees fn w breakCut contCut contShift hyps (.checkRange s0 idx width lenVar incl) ensAlive tagBase).sites) :
    StmtSafe fn w breakCut contCut contShift approvedModSites
      (checkOneStmt callees fn w breakCut contCut contShift hyps (.checkRange s0 idx width lenVar incl) ensAlive tagBase)
      (evalOneStmt fns (evalStmts fns fuel') o ρ (.checkRange s0 idx width lenVar incl)) := by
  simp only [collectStmtSites] at hNDS
  have ⟨hs0Not, hNDIdx⟩ := listNoDup_cons hNDS
  simp only [evalOneStmt]
  cases hE : evalExpr o ρ idx with
  | trap sOpt tk =>
      cases sOpt with
      | none => trivial
      | some sid =>
          have hInIdx := evalExpr_trap_mem_sites hE
          have hNe : sid ≠ s0 := fun hEq => hs0Not (hEq ▸ hInIdx)
          have hNotIdx := checkExprSites_sound (w := w) hHyps hNDIdx hE
          have hNotR1 : sid ∉ (checkOneStmt callees fn w breakCut contCut contShift hyps (.checkRange s0 idx width lenVar incl) ensAlive tagBase).sites := by
            intro hM; simp only [checkOneStmt] at hM
            split at hM
            · rcases List.mem_cons.mp hM with hEq | hSub
              · exact hNe hEq
              · exact hNotIdx hSub
            · exact hNotIdx hM
          exact trap_not_mod hBound1 (List.mem_cons_of_mem _ hInIdx) hNotR1
  | ok iv o1 =>
      dsimp only
      by_cases hOk : rangeOk iv width (ρ lenVar) incl = true
      · simp only [hOk, ↓reduceIte, StmtSafe, checkOneStmt]
        apply hypsHold_append hHyps
        cases hLin : linearizeExact idx with
        | none => exact hypsHold_nil _
        | some ie =>
            have hiv := evalExpr_linearizeExact hLin hE
            intro h hm
            simp only [List.mem_cons, List.mem_nil_iff, or_false] at hm
            cases incl with
            | true =>
                simp only [rangeOk, ↓reduceIte, decide_eq_true_eq, Bool.and_eq_true] at hOk
                rcases hm with rfl | rfl
                · rw [mkLe_holds_iff]; simp only [evalLinExpr, evalTerms] at hiv ⊢; omega
                · simp only [↓reduceIte]; rw [mkLe_holds_iff]; simp only [evalLinExpr, evalTerms] at hiv ⊢; omega
            | false =>
                simp only [rangeOk, Bool.false_eq_true, ↓reduceIte, decide_eq_true_eq, Bool.and_eq_true] at hOk
                rcases hm with rfl | rfl
                · rw [mkLe_holds_iff]; simp only [evalLinExpr, evalTerms] at hiv ⊢; omega
                · simp only [Bool.false_eq_true, ↓reduceIte]; rw [mkLe_holds_iff]
                  simp only [LinExpr.add, evalLinExpr, evalTerms_append, evalTerms] at hiv ⊢; omega
      · simp only [hOk, StmtSafe]
        have hNotR1 : s0 ∉ (checkOneStmt callees fn w breakCut contCut contShift hyps (.checkRange s0 idx width lenVar incl) ensAlive tagBase).sites := by
          intro hM; simp only [checkOneStmt] at hM
          split at hM
          · rename_i hCertOk; exact hOk (checkRangeObl_sound hHyps hCertOk hE)
          · exact hs0Not (checkExprSites_subset hyps w idx s0 hM)
        exact trap_not_mod hBound1 (List.mem_cons_self ..) hNotR1

theorem sliceTail_eval_sound {fns : List FnIr} {callees : List (FnIr × List Nat)}
    {approvedModSites : List SiteId} {fn : FnIr} {w : FnWitness}
    {breakCut contCut : Option CutId} {contShift : Option (VarId × ScalarTy × Int)}
    {fuel' : Nat} {o : Oracle} {ρ : Env} {hyps : List LinIneq} {ensAlive : List Nat} {tagBase : Nat}
    {s0 : SiteId} {dstLen srcLen : VarId} {off : CExpr}
    (hHyps : hypsHold ρ hyps)
    (hNDS : listNoDup (collectStmtSites (.sliceTail s0 dstLen srcLen off)) = true)
    (hBound1 : SitesBound (collectStmtSites (.sliceTail s0 dstLen srcLen off)) approvedModSites
      (checkOneStmt callees fn w breakCut contCut contShift hyps (.sliceTail s0 dstLen srcLen off) ensAlive tagBase).sites) :
    StmtSafe fn w breakCut contCut contShift approvedModSites
      (checkOneStmt callees fn w breakCut contCut contShift hyps (.sliceTail s0 dstLen srcLen off) ensAlive tagBase)
      (evalOneStmt fns (evalStmts fns fuel') o ρ (.sliceTail s0 dstLen srcLen off)) := by
  simp only [collectStmtSites] at hNDS
  have ⟨hs0Not, hNDOff⟩ := listNoDup_cons hNDS
  simp only [evalOneStmt]
  cases hE : evalExpr o ρ off with
  | trap sOpt tk =>
      cases sOpt with
      | none => trivial
      | some sid =>
          have hInOff := evalExpr_trap_mem_sites hE
          have hNe : sid ≠ s0 := fun hEq => hs0Not (hEq ▸ hInOff)
          have hNotOff := checkExprSites_sound (w := w) hHyps hNDOff hE
          have hNotR1 : sid ∉ (checkOneStmt callees fn w breakCut contCut contShift hyps (.sliceTail s0 dstLen srcLen off) ensAlive tagBase).sites := by
            intro hM; simp only [checkOneStmt] at hM
            split at hM
            · rcases List.mem_cons.mp hM with hEq | hSub
              · exact hNe hEq
              · exact hNotOff hSub
            · exact hNotOff hM
          exact trap_not_mod hBound1 (List.mem_cons_of_mem _ hInOff) hNotR1
  | ok ov o1 =>
      dsimp only
      by_cases hOk : rangeOk ov 0 (ρ srcLen) true = true
      · simp only [hOk, ↓reduceIte, StmtSafe, checkOneStmt]
        simp only [rangeOk, ↓reduceIte, decide_eq_true_eq, Bool.and_eq_true] at hOk
        have hBase : hypsHold (envUpdate ρ dstLen (wrapTy .u32 (ρ srcLen - ov)))
            (dropVar dstLen hyps ++ lenRangeHyps dstLen 4294967295) :=
          hypsHold_append (dropVar_preserved ρ dstLen _ hyps hHyps)
            (varRangeHyps_holds ρ dstLen .u32 (ρ srcLen - ov))
        by_cases hGuard : ((dstLen == srcLen) || !exprValueFitsTy hyps .u32 (.var srcLen .u32)) = true
        · simp only [hGuard, ↓reduceIte]; exact hBase
        · simp only [hGuard]
          simp only [Bool.or_eq_true, Bool.not_eq_true', not_or] at hGuard
          have hNe : dstLen ≠ srcLen := fun hEq => hGuard.1 (beq_iff_eq.mpr hEq)
          have hSrcB : exprValueFitsTy hyps .u32 (.var srcLen .u32) = true := by
            cases hF : exprValueFitsTy hyps .u32 (.var srcLen .u32)
            · exact absurd hF hGuard.2
            · rfl
          have hSrcRange := exprValueFitsTy_sound hHyps hSrcB (show evalExpr o ρ (.var srcLen .u32) = .ok (ρ srcLen) o from rfl)
          simp only [ScalarTy.minVal, ScalarTy.maxVal] at hSrcRange
          have hWrapEq : wrapTy .u32 (ρ srcLen - ov) = ρ srcLen - ov :=
            wrapTy_in_range .u32 (ρ srcLen - ov) (by simp [ScalarTy.minVal]; omega) (by simp [ScalarTy.maxVal]; omega)
          cases hLin : linearizeExact off with
          | none =>
              apply hypsHold_append hBase
              intro h hm; simp only [List.mem_singleton] at hm; subst hm
              simp only [LinIneq.holds, evalTerms, envUpdate, beq_self_eq_true, ↓reduceIte,
                beq_false_of_ne (Ne.symm hNe), Bool.false_eq_true, hWrapEq]; omega
          | some oe =>
              by_cases hNoDst : (exprVars off).contains dstLen = true
              · simp only [hNoDst, ↓reduceIte]; exact hBase
              · simp only [hNoDst]
                have hNoMem : dstLen ∉ exprVars off :=
                  fun hm => hNoDst (List.contains_iff_mem.mpr hm)
                have hOeNoDst := exprVars_not_mem_linearize hLin hNoMem
                have hOeEq := evalExpr_linearizeExact hLin hE
                apply hypsHold_append hBase
                intro h hm; simp only [List.mem_cons, List.mem_nil_iff, or_false] at hm
                have hOeUnch : evalTerms (envUpdate ρ dstLen (wrapTy .u32 (ρ srcLen - ov))) oe.terms = evalTerms ρ oe.terms :=
                  evalTerms_envUpdate_not_mem' ρ dstLen _ oe.terms hOeNoDst
                rcases hm with rfl | rfl <;> (
                  rw [mkLe_holds_iff]
                  simp only [LinExpr.sub, LinExpr.add, LinExpr.neg, evalLinExpr, evalTerms_append,
                    evalTerms_map_neg, evalTerms, envUpdate, beq_self_eq_true, ↓reduceIte,
                    beq_false_of_ne (Ne.symm hNe), Bool.false_eq_true, hOeUnch] at hOeEq ⊢
                  rw [hWrapEq]; omega)
      · simp only [hOk, StmtSafe]
        have hNotR1 : s0 ∉ (checkOneStmt callees fn w breakCut contCut contShift hyps (.sliceTail s0 dstLen srcLen off) ensAlive tagBase).sites := by
          intro hM; simp only [checkOneStmt] at hM
          split at hM
          · rename_i hCertOk; exact hOk (checkRangeObl_sound hHyps hCertOk hE)
          · exact hs0Not (checkExprSites_subset hyps w off s0 hM)
        exact trap_not_mod hBound1 (List.mem_cons_self ..) hNotR1

theorem sliceTake_eval_sound {fns : List FnIr} {callees : List (FnIr × List Nat)}
    {approvedModSites : List SiteId} {fn : FnIr} {w : FnWitness}
    {breakCut contCut : Option CutId} {contShift : Option (VarId × ScalarTy × Int)}
    {fuel' : Nat} {o : Oracle} {ρ : Env} {hyps : List LinIneq} {ensAlive : List Nat} {tagBase : Nat}
    {s0 : SiteId} {dstLen srcLen : VarId} {lenE : CExpr}
    (hHyps : hypsHold ρ hyps)
    (hNDS : listNoDup (collectStmtSites (.sliceTake s0 dstLen srcLen lenE)) = true)
    (hBound1 : SitesBound (collectStmtSites (.sliceTake s0 dstLen srcLen lenE)) approvedModSites
      (checkOneStmt callees fn w breakCut contCut contShift hyps (.sliceTake s0 dstLen srcLen lenE) ensAlive tagBase).sites) :
    StmtSafe fn w breakCut contCut contShift approvedModSites
      (checkOneStmt callees fn w breakCut contCut contShift hyps (.sliceTake s0 dstLen srcLen lenE) ensAlive tagBase)
      (evalOneStmt fns (evalStmts fns fuel') o ρ (.sliceTake s0 dstLen srcLen lenE)) := by
  simp only [collectStmtSites] at hNDS
  have ⟨hs0Not, hNDLen⟩ := listNoDup_cons hNDS
  simp only [evalOneStmt]
  cases hE : evalExpr o ρ lenE with
  | trap sOpt tk =>
      cases sOpt with
      | none => trivial
      | some sid =>
          have hInL := evalExpr_trap_mem_sites hE
          have hNe : sid ≠ s0 := fun hEq => hs0Not (hEq ▸ hInL)
          have hNotL := checkExprSites_sound (w := w) hHyps hNDLen hE
          have hNotR1 : sid ∉ (checkOneStmt callees fn w breakCut contCut contShift hyps (.sliceTake s0 dstLen srcLen lenE) ensAlive tagBase).sites := by
            intro hM; simp only [checkOneStmt] at hM
            split at hM
            · rcases List.mem_cons.mp hM with hEq | hSub
              · exact hNe hEq
              · exact hNotL hSub
            · exact hNotL hM
          exact trap_not_mod hBound1 (List.mem_cons_of_mem _ hInL) hNotR1
  | ok lv o1 =>
      dsimp only
      by_cases hOk : rangeOk lv 0 (ρ srcLen) true = true
      · simp only [hOk, ↓reduceIte, StmtSafe, checkOneStmt]
        simp only [rangeOk, ↓reduceIte, decide_eq_true_eq, Bool.and_eq_true] at hOk
        have hBase : hypsHold (envUpdate ρ dstLen (wrapTy .u32 lv))
            (dropVar dstLen hyps ++ lenRangeHyps dstLen 4294967295) :=
          hypsHold_append (dropVar_preserved ρ dstLen _ hyps hHyps)
            (varRangeHyps_holds ρ dstLen .u32 lv)
        by_cases hGuard : ((dstLen == srcLen) || !exprValueFitsTy hyps .u32 (.var srcLen .u32) || (exprVars lenE).contains dstLen) = true
        · simp only [hGuard, ↓reduceIte]; exact hBase
        · simp only [hGuard]
          simp only [Bool.or_eq_true, Bool.not_eq_true', not_or] at hGuard
          have hNe : dstLen ≠ srcLen := fun hEq => hGuard.1.1 (beq_iff_eq.mpr hEq)
          have hSrcB : exprValueFitsTy hyps .u32 (.var srcLen .u32) = true := by
            cases hF : exprValueFitsTy hyps .u32 (.var srcLen .u32)
            · exact absurd hF hGuard.1.2
            · rfl
          have hNoMem : dstLen ∉ exprVars lenE :=
            fun hm => hGuard.2 (List.contains_iff_mem.mpr hm)
          have hSrcRange := exprValueFitsTy_sound hHyps hSrcB (show evalExpr o ρ (.var srcLen .u32) = .ok (ρ srcLen) o from rfl)
          simp only [ScalarTy.minVal, ScalarTy.maxVal] at hSrcRange
          have hWrapEq : wrapTy .u32 lv = lv :=
            wrapTy_in_range .u32 lv (by simp [ScalarTy.minVal]; omega) (by simp [ScalarTy.maxVal]; omega)
          cases hLin : linearizeExact lenE with
          | none =>
              apply hypsHold_append hBase
              intro h hm; simp only [List.mem_singleton] at hm; subst hm
              simp only [LinIneq.holds, evalTerms, envUpdate, beq_self_eq_true, ↓reduceIte,
                beq_false_of_ne (Ne.symm hNe), Bool.false_eq_true, hWrapEq]; omega
          | some le =>
              have hLeNoDst := exprVars_not_mem_linearize hLin hNoMem
              have hLeEq := evalExpr_linearizeExact hLin hE
              apply hypsHold_append hBase
              intro h hm; simp only [List.mem_cons, List.mem_nil_iff, or_false] at hm
              have hLeUnch : evalTerms (envUpdate ρ dstLen (wrapTy .u32 lv)) le.terms = evalTerms ρ le.terms :=
                evalTerms_envUpdate_not_mem' ρ dstLen _ le.terms hLeNoDst
              rcases hm with rfl | rfl <;> (
                rw [mkLe_holds_iff]
                simp only [evalLinExpr, evalTerms, envUpdate, beq_self_eq_true, ↓reduceIte,
                  hLeUnch] at hLeEq ⊢
                rw [hWrapEq]; omega)
      · simp only [hOk, StmtSafe]
        have hNotR1 : s0 ∉ (checkOneStmt callees fn w breakCut contCut contShift hyps (.sliceTake s0 dstLen srcLen lenE) ensAlive tagBase).sites := by
          intro hM; simp only [checkOneStmt] at hM
          split at hM
          · rename_i hCertOk; exact hOk (checkRangeObl_sound hHyps hCertOk hE)
          · exact hs0Not (checkExprSites_subset hyps w lenE s0 hM)
        exact trap_not_mod hBound1 (List.mem_cons_self ..) hNotR1

theorem ret_eval_sound {fns : List FnIr} {callees : List (FnIr × List Nat)}
    {approvedModSites : List SiteId} {fn : FnIr} {w : FnWitness}
    {breakCut contCut : Option CutId} {contShift : Option (VarId × ScalarTy × Int)}
    {fuel' : Nat} {o : Oracle} {ρ : Env} {hyps : List LinIneq} {ensAlive : List Nat} {tagBase : Nat}
    {valOpt : Option CExpr}
    (hHyps : hypsHold ρ hyps)
    (hNDS : listNoDup (collectStmtSites (.ret valOpt)) = true)
    (hBound1 : SitesBound (collectStmtSites (.ret valOpt)) approvedModSites
      (checkOneStmt callees fn w breakCut contCut contShift hyps (.ret valOpt) ensAlive tagBase).sites) :
    StmtSafe fn w breakCut contCut contShift approvedModSites
      (checkOneStmt callees fn w breakCut contCut contShift hyps (.ret valOpt) ensAlive tagBase)
      (evalOneStmt fns (evalStmts fns fuel') o ρ (.ret valOpt)) := by
  simp only [evalOneStmt]
  cases valOpt with
  | none =>
      simp only [StmtSafe, checkOneStmt]
      by_cases hRetSome : fn.retTy.isSome = true
      · simp only [hRetSome, Option.isNone_none, Bool.and_self, ↓reduceIte]
        exact ⟨fun _ _ => trivial, fun _ h => by cases h⟩
      · have hRetF : fn.retTy.isSome = false := by
          cases h : fn.retTy.isSome
          · rfl
          · exact absurd h hRetSome
        simp only [hRetF, Option.isNone_none, Bool.false_and, Bool.false_eq_true, ↓reduceIte]
        refine ⟨fun h => absurd h (by decide), fun ei hEi => ?_⟩
        simp only [List.mem_filter] at hEi
        cases hG : fn.ensures[ei]? with
        | none => simp [ensuresHolds, hG]
        | some goal =>
            simp only [hG] at hEi
            cases hW : w.ensCerts.find? (fun p => p.1 == ei) with
            | none => simp [hW] at hEi
            | some wp =>
                rcases wp with ⟨_, cs⟩
                cases cs with
                | nil => simp [hW] at hEi
                | cons pf r1c =>
                    cases r1c with
                    | cons _ _ => simp [hW] at hEi
                    | nil =>
                        simp only [hW] at hEi
                        simp only [ensuresHolds, hG]
                        cases hRv : fn.resultVar with
                        | none =>
                            simp only [hRv] at hEi
                            exact checkCert_sound ρ hyps goal pf hHyps hEi.2
                        | some rvId =>
                            cases hRt : fn.retTy with
                            | none =>
                                simp only [hRv, hRt] at hEi
                                exact checkCert_sound ρ hyps goal pf hHyps hEi.2
                            | some rty =>
                                simp only [hRv, hRt] at hEi
                                exact checkCert_sound ρ hyps goal pf hHyps hEi.2
  | some ve =>
      dsimp only
      cases hE : evalExpr o ρ ve with
      | trap sOpt tk =>
          cases sOpt with
          | none => trivial
          | some sid =>
              exact trap_not_mod hBound1 (evalExpr_trap_mem_sites hE)
                (checkExprSites_sound hHyps hNDS hE)
      | ok rv o1 =>
          simp only [StmtSafe, checkOneStmt, Option.isNone_some, Bool.and_false, Bool.false_eq_true, ↓reduceIte]
          refine ⟨fun _ h => ?_, fun ei hEi => ?_⟩
          · cases h
          simp only [List.mem_filter] at hEi
          cases hG : fn.ensures[ei]? with
          | none => simp [ensuresHolds, hG]
          | some goal =>
              simp only [hG] at hEi
              cases hW : w.ensCerts.find? (fun p => p.1 == ei) with
              | none => simp [hW] at hEi
              | some wp =>
                  rcases wp with ⟨_, cs⟩
                  cases cs with
                  | nil => simp [hW] at hEi
                  | cons pf r1c =>
                      cases r1c with
                      | cons _ _ => simp [hW] at hEi
                      | nil =>
                          simp only [hW] at hEi
                          simp only [ensuresHolds, hG]
                          cases hRv : fn.resultVar with
                          | none =>
                              simp only [hRv] at hEi
                              exact checkCert_sound ρ hyps goal pf hHyps hEi.2
                          | some rvId =>
                              cases hRt : fn.retTy with
                              | none =>
                                  simp only [hRv, hRt] at hEi
                                  exact checkCert_sound ρ hyps goal pf hHyps hEi.2
                              | some rty =>
                                  simp only [hRv, hRt] at hEi
                                  have hRetH := applyAssignHyps_sound (w := w) (dst := rvId) (ty := rty) (tag := tagBase + 50) hHyps hE
                                  exact checkCert_sound (envUpdate ρ rvId (wrapTy rty rv)) _ goal pf hRetH hEi.2

end LaserCheck
