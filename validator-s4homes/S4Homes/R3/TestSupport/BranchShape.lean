import S4Homes.R3.TestSupport.BranchArmsShape

import S4Homes.R3.Contracts

/-!
[observed] Transport of S3 `Simulation/Statements/BranchShape.lean` to the
configured executable builder. Only the S4 syntax representation is changed.
-- @ref LLP 0002.003#118-s4-the-route — reuse the proved S3 control proof for configured recipes.
-/
namespace Validator.Lower.FragmentV1.S4Homes.R3.TestSupport
open Showcase.FragmentV1 FragmentV1Alloc
open Encode (Item Label)
open Simulation.Statements (bind_ok)
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 3000000

theorem ite_arm_shape {ctx : Context} {path : List Nat} {exits : Exits} {continuation : ControlPoint}
    {prep yes no : Stmt} {condition : Expr} {fresh : Nat} {output : BuildState}
    (h : (statement ctx path exits continuation (.ite prep condition yes no)).run {fresh} = .ok ((), output)) :
    ∃ exprFresh isolated before yesFresh noFresh yesRest beforeNo noRest,
      (expression ctx 0 condition).run {fresh := exprFresh} = .ok ((), isolated) ∧
      branchSymbolic ctx path exits condition yes no fresh ∈ output.nodes ∧
      rootSymbolic ctx (path++[2]) exits yes yesFresh ∈ output.nodes ∧
      rootSymbolic ctx (path++[3]) exits no noFresh ∈ output.nodes ∧
      output.items.reverse = before ++ .label (labelAt (fresh+2)) :: (isolated.items.reverse ++
        .compareBranch .x64 false 0 (labelAt (fresh+3)) :: .label (labelAt yesFresh) :: yesRest) ∧
      output.items.reverse = beforeNo ++ .label (labelAt (fresh+3)) :: .label (labelAt noFresh) :: noRest := by
  let prepared := {prefixState ctx path exits (.ite prep condition yes no) {fresh} with fresh := fresh+5}
  have hr := statement_body_run h
  simp only [statementCore, bind_assoc] at hr
  change (do
    statement ctx (path++[0]) exits (.branch condition yes no) prep
    iteTail ctx path exits continuation condition yes no
      (labelAt (fresh+2)) (labelAt (fresh+3)) (labelAt (fresh+4)) (labelAt (fresh+1))).run prepared =
      .ok ((), output) at hr
  rw [StateT.run_bind] at hr
  obtain ⟨pair, _, ht⟩ := (bind_ok _ _ _).mp hr
  rcases pair with ⟨value, middle⟩
  cases value
  let branched : BuildState := {middle with
    items := .label (labelAt (fresh+2)) :: middle.items
    nodes := branchSymbolic ctx path exits condition yes no fresh :: middle.nodes}
  change (do
    expression ctx 0 condition
    afterCondition ctx path exits continuation yes no (labelAt (fresh+3)) (labelAt (fresh+4)) (labelAt (fresh+1))).run branched =
      .ok ((), output) at ht
  rw [StateT.run_bind] at ht
  obtain ⟨pair, he, hl⟩ := (bind_ok _ _ _).mp ht
  rcases pair with ⟨value, exprEnd⟩
  cases value
  obtain ⟨isolated, isolatedRun, exprEndEq⟩ := isolate (tail_expression ctx 0 condition) he
  obtain ⟨last, _, outputEq⟩ := isolate
    (tail_afterCondition ctx path exits continuation yes no (labelAt (fresh+3)) (labelAt (fresh+4)) (labelAt (fresh+1))) hl
  obtain ⟨yesFresh, noFresh, yesRest, beforeNo, noRest, yesMember, noMember, yesItems, noItems⟩ := afterCondition_arms hl
  refine ⟨middle.fresh, isolated, middle.items.reverse, yesFresh, noFresh, yesRest, beforeNo, noRest,
    isolatedRun, ?_, yesMember, noMember, ?_, noItems⟩
  · simp [outputEq, appendTail, exprEndEq, branched]
  · simpa only [exprEndEq, appendTail, branched, List.reverse_append, List.reverse_cons,
      List.append_assoc, List.singleton_append, List.cons_append, List.nil_append] using yesItems

#print axioms ite_arm_shape
end Validator.Lower.FragmentV1.S4Homes.R3.TestSupport
