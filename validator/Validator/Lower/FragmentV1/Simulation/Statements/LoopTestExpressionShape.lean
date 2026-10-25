import Validator.Lower.FragmentV1.Simulation.Statements.LoopHeadShape

/-!
[inferred] The loop test expression begins at the certified test node after
preparation. Its rank and invariant checks remain source-side timing facts.
-- @ref LLP 0002.003#34-producers — recover the exact loop-test expression slice.
-/
namespace Validator.Lower.FragmentV1.Simulation.Statements
open Showcase.FragmentV1 Certificate
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 3000000

def testSymbolic (ctx : Context) (path : List Nat) (exits : Exits)
    (prep : Stmt) (condition : Expr) (ann : LoopAnn) (body : Stmt) (fresh : Nat) : SymbolicNode :=
  ⟨ctx.fn.name, path++[2], .loopTest prep condition ann body, labelAt (fresh+3), labelAt (fresh+6),
    exits.returned, labelAt (fresh+5), labelAt (fresh+2)⟩

def afterLoopCondition (ctx : Context) (path : List Nat) (exits : Exits)
    (prep : Stmt) (condition : Expr) (ann : LoopAnn) (body : Stmt) (fresh : Nat) : Build Unit := do
  let inner := {exits with broken := labelAt (fresh+5), continued := labelAt (fresh+2)}
  emit (.compareBranch .x64 false 0 (labelAt (fresh+5)))
  mark (labelAt (fresh+6))
  statement ctx (path++[3]) inner (.loopNext prep condition ann body) body
  mark (labelAt (fresh+4))
  addNode ctx (path++[4]) (.loopNext prep condition ann body) (labelAt (fresh+4)) (labelAt (fresh+5)) inner
  emit (.branch false (labelAt (fresh+2)))
  mark (labelAt (fresh+5))
  addNode ctx (path++[5]) (.loopBreak ann) (labelAt (fresh+5)) (labelAt (fresh+5)) exits
  mark (labelAt (fresh+1))

theorem tail_afterLoopCondition (ctx : Context) (path : List Nat) (exits : Exits)
    (prep : Stmt) (condition : Expr) (ann : LoopAnn) (body : Stmt) (fresh : Nat) :
    Tail (afterLoopCondition ctx path exits prep condition ann body fresh) := by
  unfold afterLoopCondition
  repeat' (first
    | exact tail_emit _
    | exact tail_addNode _ _ _ _ _ _
    | exact tail_statement _ _ _ _ _
    | (refine tail_bind _ _ ?_ (fun value => ?_)))

theorem while_expression_shape {ctx : Context} {path : List Nat} {exits : Exits} {continuation : ControlPoint}
    {prep body : Stmt} {condition : Expr} {ann : LoopAnn} {fresh : Nat} {output : BuildState}
    (h : (statement ctx path exits continuation (.while prep condition ann body)).run {fresh} = .ok ((), output)) :
    testSymbolic ctx path exits prep condition ann body fresh ∈ output.nodes ∧
      ∃ exprFresh isolated before trailing,
        (expression ctx 0 condition).run {fresh := exprFresh} = .ok ((), isolated) ∧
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
    statement ctx (path++[1]) inner (.loopTest prep condition ann body) prep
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
  change (do expression ctx 0 condition; afterLoopCondition ctx path exits prep condition ann body fresh).run tested =
      .ok ((), output) at ht
  rw [StateT.run_bind] at ht
  obtain ⟨pair, he, hl⟩ := (bind_ok _ _ _).mp ht
  rcases pair with ⟨value, exprEnd⟩
  cases value
  obtain ⟨isolated, isolatedRun, exprEndEq⟩ := isolate (tail_expression ctx 0 condition) he
  obtain ⟨last, _, outputEq⟩ := isolate
    (tail_afterLoopCondition ctx path exits prep condition ann body fresh) hl
  refine ⟨?_, middle.fresh, isolated, middle.items.reverse, last.items.reverse, isolatedRun, ?_⟩
  · simp [outputEq, appendTail, exprEndEq, tested]
  · simp [outputEq, appendTail, exprEndEq, tested, List.reverse_append, List.append_assoc]

#print axioms while_expression_shape
end Validator.Lower.FragmentV1.Simulation.Statements
