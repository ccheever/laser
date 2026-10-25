import Validator.Lower.FragmentV1.Simulation.Statements.Jumps.Source
import Validator.Lower.FragmentV1.Simulation.Statements.LoopBodyShape

/-!
[inferred] Extract the jump with its inherited exits from the actual while
builder, preserving fresh labels, node membership and exact item substreams.
-- @ref LLP 0002.003#34-producers — connect nearest source loops to emitted break and continue labels.
-/
namespace Validator.Lower.FragmentV1.Simulation.Statements.Jumps
open Showcase.FragmentV1 Certificate
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 3000000

def jumpTarget (exits : Exits) : Stmt → Label
  | .continueLoop => exits.continued
  | _ => exits.broken

theorem jump_shape {ctx : Context} {path : List Nat} {exits : Exits}
    {continuation : ControlPoint} {jump : Stmt} {fresh : Nat} {output : BuildState}
    (selected : JumpStatement jump)
    (run : (statement ctx path exits continuation jump).run {fresh} = .ok ((), output)) :
    output.nodes = [rootSymbolic ctx path exits jump fresh] ∧
      output.items.reverse = [.label (labelAt fresh), .branch false (jumpTarget exits jump),
        .label (labelAt (fresh+1))] := by
  have body := statement_body_run run
  cases selected <;> cases body <;> exact ⟨rfl, rfl⟩

attribute [local irreducible] Contains Tail expression statement

theorem OutsideAt.contains {route : List Nat} {jump whole : Stmt}
    (h : OutsideAt route jump whole) (ctx : Context) (path : List Nat) (exits : Exits)
    (continuation : ControlPoint) :
    Contains (statement ctx (path++route) exits .endFunction jump)
      (statement ctx path exits continuation whole) := by
  induction h generalizing path continuation
  case root stmt selected =>
    simp only [List.append_nil]
    have same : statement ctx path exits .endFunction stmt = statement ctx path exits continuation stmt := by
      cases selected <;> rw [statement_factor, statement_factor] <;> rfl
    rw [same]
    exact contains_self _ (tail_statement _ _ _ _ _)
  all_goals
    conv => rhs; rw [statement_factor]
    simp only [statementCore, bind_assoc, ← List.append_assoc]
    repeat' (first
      | apply_assumption
      | (refine contains_bind_left _ _ _ ?_ ?_
         · apply_assumption)
      | (refine contains_bind_right _ _ _ (fun value => ?_))
      | exact tail_pure _
      | exact tail_freshLabel
      | exact tail_pure _
      | (intro value)
      | exact tail_emit _
      | exact tail_addNode _ _ _ _ _ _
      | exact tail_expression _ _ _
      | exact tail_statement _ _ _ _ _
      | (refine tail_bind _ _ ?_ (fun value => ?_)))

theorem while_jump_shape {ctx : Context} {path : List Nat} {exits : Exits}
    {continuation : ControlPoint} {prep body jump : Stmt} {condition : Expr} {ann : LoopAnn}
    {fresh : Nat} {output : BuildState} {route : List Nat}
    (outside : OutsideAt route jump body)
    (run : (statement ctx path exits continuation (.while prep condition ann body)).run {fresh} = .ok ((), output)) :
    headSymbolic ctx path exits prep condition ann body fresh ∈ output.nodes ∧
    breakSymbolic ctx path exits ann fresh ∈ output.nodes ∧
    ∃ jumpFresh isolated before after,
      (statement ctx (path++[3]++route)
        {exits with broken := labelAt (fresh+5), continued := labelAt (fresh+2)}
        .endFunction jump).run {fresh := jumpFresh} = .ok ((), isolated) ∧
      output.items.reverse = before ++ isolated.items.reverse ++ after ∧
      ∀ node ∈ isolated.nodes, node ∈ output.nodes := by
  have header := (while_roots run).2.1
  obtain ⟨_, _, _, _, _, _, _, broken, _⟩ := while_body_shape run
  let headed : BuildState := {
    items := [.label (labelAt (fresh+2)), .label (labelAt fresh)]
    nodes := [headSymbolic ctx path exits prep condition ann body fresh,
      rootSymbolic ctx path exits (.while prep condition ann body) fresh]
    fresh := fresh+7 }
  let inner : Exits := {exits with broken := labelAt (fresh+5), continued := labelAt (fresh+2)}
  have hr := statement_body_run run
  simp only [statementCore, bind_assoc] at hr
  change (whileTail ctx path exits prep condition ann body (labelAt (fresh+2)) (labelAt (fresh+3))
    (labelAt (fresh+4)) (labelAt (fresh+5)) (labelAt (fresh+6)) (labelAt (fresh+1))).run headed =
      .ok ((), output) at hr
  have contained : Contains (statement ctx (path++[3]) inner (.loopNext prep condition ann body) body)
      (whileTail ctx path exits prep condition ann body (labelAt (fresh+2)) (labelAt (fresh+3))
        (labelAt (fresh+4)) (labelAt (fresh+5)) (labelAt (fresh+6)) (labelAt (fresh+1))) := by
    unfold whileTail
    repeat' (first
      | exact contains_self _ (tail_statement _ _ _ _ _)
      | (refine contains_bind_left _ _ _ ?_ ?_
         · exact contains_self _ (tail_statement _ _ _ _ _))
      | (refine contains_bind_right _ _ _ (fun value => ?_))
      | exact tail_pure _
      | (intro value)
      | exact tail_emit _
      | exact tail_addNode _ _ _ _ _ _
      | (refine tail_bind _ _ ?_ (fun value => ?_)))
  have selected := contains_trans (outside.contains ctx (path++[3]) inner (.loopNext prep condition ann body)) contained
  unfold Contains at selected
  obtain ⟨jumpFresh, value, isolated, before, after, jumpRun, items, nodes⟩ := selected headed () output hr
  cases value
  exact ⟨header, broken, jumpFresh, isolated, before, after, jumpRun, items, nodes⟩

#print axioms jump_shape
#print axioms OutsideAt.contains
#print axioms while_jump_shape
end Validator.Lower.FragmentV1.Simulation.Statements.Jumps
