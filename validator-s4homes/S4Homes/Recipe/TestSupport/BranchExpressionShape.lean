import S4Homes.Recipe.TestSupport.EntryShapes
import S4Homes.R3.Contracts
import S4Homes.R3.TestSupport.BranchExpressionShape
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

def branchSymbolic (ctx : Context) (path : List Nat) (exits : Exits)
    (condition : Expr) (yes no : Stmt) (fresh : Nat) : SymbolicNode :=
  ⟨ctx.fn.name, path++[1], .branch condition yes no, labelAt (fresh+2), labelAt (fresh+3),
    exits.returned, exits.broken, exits.continued⟩

def afterCondition (ctx : Context) (path : List Nat) (exits : Exits) (continuation : ControlPoint)
    (yes no : Stmt) (noLabel joinLabel finish : Label) : Build Unit := do
  emit (.compareBranch .x64 false 0 noLabel)
  recipeStatement ctx (path++[2]) exits continuation yes
  emit (.branch false joinLabel)
  mark noLabel
  recipeStatement ctx (path++[3]) exits continuation no
  mark joinLabel
  mark finish

theorem tail_afterCondition (ctx : Context) (path : List Nat) (exits : Exits) (continuation : ControlPoint)
    (yes no : Stmt) (noLabel joinLabel finish : Label) :
    R3.TestSupport.Tail (afterCondition ctx path exits continuation yes no noLabel joinLabel finish) := by
  unfold afterCondition
  repeat' (first
    | exact R3.TestSupport.tail_emit _
    | exact tail_statement _ _ _ _ _
    | (refine R3.TestSupport.tail_bind _ _ ?_ (fun value => ?_)))

theorem ite_expression_shape {ctx : Context} {path : List Nat} {exits : Exits} {continuation : ControlPoint}
    {prep yes no : Stmt} {condition : Expr} {fresh : Nat} {output : BuildState}
    (h : (recipeStatement ctx path exits continuation (.ite prep condition yes no)).run {fresh} = .ok ((), output)) :
    branchSymbolic ctx path exits condition yes no fresh ∈ output.nodes ∧
      ∃ exprFresh isolated before trailing,
        (recipeExpression ctx 0 condition).run {fresh := exprFresh} = .ok ((), isolated) ∧
        output.items.reverse = before ++ .label (labelAt (fresh+2)) :: (isolated.items.reverse ++ trailing) := by
  let prepared := {prefixState ctx path exits (.ite prep condition yes no) {fresh} with fresh := fresh+5}
  have hr := statement_body_run h
  simp only [statementCore, bind_assoc] at hr
  change (do
    recipeStatement ctx (path++[0]) exits (.branch condition yes no) prep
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
    recipeExpression ctx 0 condition
    afterCondition ctx path exits continuation yes no (labelAt (fresh+3)) (labelAt (fresh+4)) (labelAt (fresh+1))).run branched =
      .ok ((), output) at ht
  rw [StateT.run_bind] at ht
  obtain ⟨pair, he, hl⟩ := (bind_ok _ _ _).mp ht
  rcases pair with ⟨value, exprEnd⟩
  cases value
  obtain ⟨isolated, isolatedRun, exprEndEq⟩ := R3.TestSupport.isolate (tail_expression ctx 0 condition) he
  obtain ⟨last, _, outputEq⟩ := R3.TestSupport.isolate
    (tail_afterCondition ctx path exits continuation yes no (labelAt (fresh+3)) (labelAt (fresh+4)) (labelAt (fresh+1))) hl
  refine ⟨?_, middle.fresh, isolated, middle.items.reverse, last.items.reverse, isolatedRun, ?_⟩
  · simp [outputEq, R3.TestSupport.appendTail, exprEndEq, branched]
  · simp [outputEq, R3.TestSupport.appendTail, exprEndEq, branched, List.reverse_append, List.append_assoc]

#print axioms ite_expression_shape
end Validator.Lower.FragmentV1.S4Homes.Recipe.TestSupport
