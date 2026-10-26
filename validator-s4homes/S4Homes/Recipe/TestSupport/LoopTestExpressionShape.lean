import S4Homes.Recipe.TestSupport.LoopHeadShape
import S4Homes.R3.Contracts
import S4Homes.R3.TestSupport.LoopTestExpressionShape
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

def testSymbolic (ctx : Context) (path : List Nat) (exits : Exits)
    (prep : Stmt) (condition : Expr) (ann : LoopAnn) (body : Stmt) (fresh : Nat) : SymbolicNode :=
  ⟨ctx.fn.name, path++[2], .loopTest prep condition ann body, labelAt (fresh+3), labelAt (fresh+6),
    exits.returned, labelAt (fresh+5), labelAt (fresh+2)⟩

def afterLoopCondition (ctx : Context) (path : List Nat) (exits : Exits)
    (prep : Stmt) (condition : Expr) (ann : LoopAnn) (body : Stmt) (fresh : Nat) : Build Unit := do
  let inner := {exits with broken := labelAt (fresh+5), continued := labelAt (fresh+2)}
  emit (.compareBranch .x64 false 0 (labelAt (fresh+5)))
  mark (labelAt (fresh+6))
  recipeStatement ctx (path++[3]) inner (.loopNext prep condition ann body) body
  mark (labelAt (fresh+4))
  addNode ctx (path++[4]) (.loopNext prep condition ann body) (labelAt (fresh+4)) (labelAt (fresh+5)) inner
  emit (.branch false (labelAt (fresh+2)))
  mark (labelAt (fresh+5))
  addNode ctx (path++[5]) (.loopBreak ann) (labelAt (fresh+5)) (labelAt (fresh+5)) exits
  mark (labelAt (fresh+1))

theorem tail_afterLoopCondition (ctx : Context) (path : List Nat) (exits : Exits)
    (prep : Stmt) (condition : Expr) (ann : LoopAnn) (body : Stmt) (fresh : Nat) :
    R3.TestSupport.Tail (afterLoopCondition ctx path exits prep condition ann body fresh) := by
  unfold afterLoopCondition
  repeat' (first
    | exact R3.TestSupport.tail_emit _
    | exact R3.TestSupport.tail_addNode _ _ _ _ _ _
    | exact tail_statement _ _ _ _ _
    | (refine R3.TestSupport.tail_bind _ _ ?_ (fun value => ?_)))

theorem while_expression_shape {ctx : Context} {path : List Nat} {exits : Exits} {continuation : ControlPoint}
    {prep body : Stmt} {condition : Expr} {ann : LoopAnn} {fresh : Nat} {output : BuildState}
    (h : (recipeStatement ctx path exits continuation (.while prep condition ann body)).run {fresh} = .ok ((), output)) :
    testSymbolic ctx path exits prep condition ann body fresh ∈ output.nodes ∧
      ∃ exprFresh isolated before trailing,
        (recipeExpression ctx 0 condition).run {fresh := exprFresh} = .ok ((), isolated) ∧
        output.items.reverse = before ++ .label (labelAt (fresh+3)) :: (isolated.items.reverse ++ trailing) := by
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
  refine ⟨?_, middle.fresh, isolated, middle.items.reverse, last.items.reverse, isolatedRun, ?_⟩
  · simp [outputEq, R3.TestSupport.appendTail, exprEndEq, tested]
  · simp [outputEq, R3.TestSupport.appendTail, exprEndEq, tested, List.reverse_append, List.append_assoc]

#print axioms while_expression_shape
end Validator.Lower.FragmentV1.S4Homes.Recipe.TestSupport
