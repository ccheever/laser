import S4Homes.Recipe.TestSupport.LoopTestExpressionShape
import S4Homes.Recipe.TestSupport.LoopNextShape
import S4Homes.R3.Contracts
import S4Homes.R3.TestSupport.LoopBodyShape
import S4Homes.Recipe.Transport
import S4Homes.Recipe.Resolution
import S4Homes.Recipe.Functions

/-!
[observed] Syntax transport of the matching proved nozeroWide R3 module.
Option-independent primitives and execution lemmas are imported unchanged.
-- @ref LLP 0002.003#118-s4-the-route — transport proved control rows to atomic operand recipes.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.TestSupport
open Showcase.FragmentV1 FragmentV1Alloc
open Encode (Item Label)
open R3
open R3.TestSupport
open Simulation.Statements (bind_ok)
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 3000000
open Simulation.Statements (bind_ok)

theorem while_body_shape {ctx : Context} {path : List Nat} {exits : Exits} {continuation : ControlPoint}
    {prep body : Stmt} {condition : Expr} {ann : LoopAnn} {fresh : Nat} {output : BuildState}
    (h : (recipeStatement ctx path exits continuation (.while prep condition ann body)).run {fresh} = .ok ((), output)) :
    ∃ exprFresh isolated before bodyFresh bodyRest,
      (recipeExpression ctx 0 condition).run {fresh := exprFresh} = .ok ((), isolated) ∧
      testSymbolic ctx path exits prep condition ann body fresh ∈ output.nodes ∧
      breakSymbolic ctx path exits ann fresh ∈ output.nodes ∧
      rootSymbolic ctx (path++[3])
        {exits with broken := labelAt (fresh+5), continued := labelAt (fresh+2)} body bodyFresh ∈ output.nodes ∧
      output.items.reverse = before ++ .label (labelAt (fresh+3)) :: (isolated.items.reverse ++
        .compareBranch .x64 false 0 (labelAt (fresh+5)) :: .label (labelAt (fresh+6)) ::
          .label (labelAt bodyFresh) :: bodyRest) := by
  let headed : BuildState := {
    items := [.label (labelAt (fresh+2)), .label (labelAt fresh)]
    nodes := [headSymbolic ctx path exits prep condition ann body fresh,
      rootSymbolic ctx path exits (.while prep condition ann body) fresh]
    fresh := fresh+7 }
  let inner : Exits := {exits with broken := labelAt (fresh+5), continued := labelAt (fresh+2)}
  have hr := statement_body_run h
  simp only [statementCore, bind_assoc] at hr
  change (do
    recipeStatement ctx (path++[1]) inner (.loopTest prep condition ann body) prep
    whileAfterPrep ctx path exits prep condition ann body (labelAt (fresh+2)) (labelAt (fresh+3))
      (labelAt (fresh+4)) (labelAt (fresh+5)) (labelAt (fresh+6)) (labelAt (fresh+1))).run headed =
      .ok ((), output) at hr
  rw [StateT.run_bind] at hr
  obtain ⟨pair, _, ht⟩ := (bind_ok _ _ _).mp hr
  rcases pair with ⟨value, middle⟩
  cases value
  let tested : BuildState := {middle with
    items := .label (labelAt (fresh+3)) :: middle.items
    nodes := testSymbolic ctx path exits prep condition ann body fresh :: middle.nodes}
  change (do recipeExpression ctx 0 condition; afterLoopCondition ctx path exits prep condition ann body fresh).run tested =
      .ok ((), output) at ht
  rw [StateT.run_bind] at ht
  obtain ⟨pair, he, hl⟩ := (bind_ok _ _ _).mp ht
  rcases pair with ⟨value, exprEnd⟩
  cases value
  obtain ⟨isolated, isolatedRun, exprEndEq⟩ := R3.TestSupport.isolate (tail_expression ctx 0 condition) he
  obtain ⟨last, _, outputEq⟩ := R3.TestSupport.isolate
    (tail_afterLoopCondition ctx path exits prep condition ann body fresh) hl
  let bodied : BuildState := {exprEnd with
    items := .label (labelAt (fresh+6)) :: .compareBranch .x64 false 0 (labelAt (fresh+5)) :: exprEnd.items}
  change (do recipeStatement ctx (path++[3]) inner (.loopNext prep condition ann body) body
             whileFinal ctx path exits prep condition ann body fresh).run bodied = .ok ((), output) at hl
  rw [StateT.run_bind] at hl
  obtain ⟨pair, bodyRun, finalRun⟩ := (bind_ok _ _ _).mp hl
  rcases pair with ⟨value, bodyEnd⟩
  cases value
  obtain ⟨bodyMember, bodyRest, bodyItems⟩ := statement_root bodyRun
  have finalEq : output = {bodyEnd with
      items := .label (labelAt (fresh+1)) :: .label (labelAt (fresh+5)) ::
        .branch false (labelAt (fresh+2)) :: .label (labelAt (fresh+4)) :: bodyEnd.items
      nodes := breakSymbolic ctx path exits ann fresh :: nextSymbolic ctx path exits prep condition ann body fresh :: bodyEnd.nodes} :=
    (congrArg Prod.snd (Except.ok.inj finalRun)).symm
  refine ⟨middle.fresh, isolated, middle.items.reverse, exprEnd.fresh,
    bodyRest++[.label (labelAt (fresh+4)), .branch false (labelAt (fresh+2)),
      .label (labelAt (fresh+5)), .label (labelAt (fresh+1))], isolatedRun, ?_, ?_, ?_, ?_⟩
  · simp [outputEq, R3.TestSupport.appendTail, exprEndEq, tested]
  · simp [finalEq]
  · have bodyMember' : rootSymbolic ctx (path++[3]) inner body exprEnd.fresh ∈ bodyEnd.nodes := bodyMember
    simpa only [inner] using (show rootSymbolic ctx (path++[3]) inner body exprEnd.fresh ∈ output.nodes from by simp [finalEq, bodyMember'])
  · simp [finalEq, bodyItems, bodied, exprEndEq, R3.TestSupport.appendTail, tested,
      List.reverse_append, List.append_assoc]

#print axioms while_body_shape
end Validator.Lower.FragmentV1.S4Homes.Recipe.TestSupport
