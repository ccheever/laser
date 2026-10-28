import S6.LexSpans.RecoverySyntax

/-!
[inferred] Refusal zero selects the actual success subtree after the checked
IR preparation. The source conditional uses the same initialized u32 local.
-- @ref LLP 0002.003.001#8-the-s6-pilot — paired post-scan success selection.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1 Validator.Showcase.FragmentV1.Lexer
open S6.Surface S6.Pilot S6.ScanLine RootSplit RootSplit.Structural
open Hoare Hoare.Symbolic
set_option maxRecDepth 65536
set_option maxHeartbeats 18000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem recovery_success_source_joint (helpers : Joint.HelpersReady) (view : RootView a c scope state count)
    (stack : IndentStack a c a.scratch count paid) (ordered : state.base≤finish) (bound : finish≤a.n)
    (finishIR : Inputs c [("end@5725",u64 finish)]) (codeIR : Inputs c [("refusal@6753",u32 0)])
    (finishRead : machineRead scope.context scope.loans "end" = .ok (Val.nat .size finish))
    (codeRead : machineRead scope.context scope.loans "refusal" = .ok (Val.nat .u32 0))
    (credit : Credit a state.ntok (if state.nref=0 ∧ state.depth=0 then 1 else 0)) :
    ∃ t final, Checked lexerS3 a recovery c .normal [] t ∧ Effect lexSpansFn c t (rootWrites a) ∧
      RootView a t final (newlined state) count ∧ IndentStack a t a.scratch count paid ∧ KeepRest c t ∧
      ScanLine.Prefix fullLayouts fullProgram [recoveryStatementSource] scope .normal final ∧ RootRest scope final := by
  let d := {c with todo := .branch test failure success::c.todo}
  obtain ⟨m,hp,live,effect,agree,keeps⟩ := pure_checked a testPrep d keep (Split.live_todo view.ir.2.1 _) keep_params codeIR recovery_prep_exec
  have realTest : evalBool m.frame m.state test = .ok false := by
    unfold evalBool
    rw [Symbolic.eval_sound agree (Symbolic.noLengths_sound _ _) test _ recovery_prep_test]
    rfl
  let next := {m with todo := c.todo}
  have viewNext := ((view.with_todo (todo := d.todo)).scalar_ir hp effect keeps).with_todo (todo := c.todo)
  have stackNext := stack_after_attrs view.ir.1 (effect.weaken (fun _ no => no.elim)) stack
  have nextFinish : Inputs next [("end@5725",u64 finish)] := by
    intro nv member; cases List.mem_singleton.mp member
    exact (keeps "end@5725" (by simp [keep])).trans (finishIR ("end@5725",u64 finish) (by simp))
  obtain ⟨t,final,hb,branchEffect,after,afterStack,branchKeeps,sourceSuccess,roots⟩ := success_source_joint helpers viewNext stackNext
    ordered bound nextFinish finishRead credit
  have checked : Checked lexerS3 a recovery c .normal [] t := by
    rw [recovery_shape]
    exact checked_ite test hp realTest hb
  have sourceTest : ExprPath fullLayouts fullProgram recoveryConditionSource scope (.bool false) scope :=
    nat_ne (ExprPath.var codeRead) (ExprPath.num (k := .u32) (n := 0) (by decide)) (by decide) (by decide)
  have sourcePath : ScanLine.Prefix fullLayouts fullProgram [recoveryStatementSource] scope .normal final := by
    rw [recovery_statement_source_shape]
    exact ScanLine.Prefix.branch sourceTest (by simpa only [Bool.false_eq_true,↓reduceIte,List.append_nil] using sourceSuccess)
  exact ⟨t,final,checked,(effect.weaken (fun _ no => no.elim)).trans branchEffect,after,afterStack,keeps.rest.trans branchKeeps,sourcePath,roots⟩

#print axioms recovery_success_source_joint
end S6.LexSpans
