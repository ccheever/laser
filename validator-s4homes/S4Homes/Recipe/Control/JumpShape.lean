import S4Homes.Recipe.Control.LoopConditionShape
import Validator.Lower.FragmentV1.Simulation.Statements.Jumps.Source
import S4Homes.R3.Control.JumpShape
import S4Homes.Recipe.Transport
import S4Homes.Recipe.Resolution
import S4Homes.Recipe.Functions

/-!
[observed] Syntax transport of the matching proved nozeroWide R3 module.
Option-independent primitives and execution lemmas are imported unchanged.
-- @ref LLP 0002.003#118-s4-the-route — transport proved control rows to atomic operand recipes.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.Control
open Showcase.FragmentV1 FragmentV1Alloc
open Encode (Item Label)
open R3
open R3.Control
open Simulation.Statements
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 3000000
open Simulation.Statements.Jumps

def jumpTarget (exits : Exits) : Stmt → Label
  | .continueLoop => exits.continued
  | _ => exits.broken

theorem jump_shape {ctx : S4Homes.Context} {path : List Nat} {exits : Exits}
    {continuation : ControlPoint} {jump : Stmt} {fresh : Nat} {output : BuildState}
    (selected : R3.JumpStatement jump)
    (run : (S4Homes.recipeStatement ctx path exits continuation jump).run {fresh} = .ok ((), output)) :
    output.nodes = [rootSymbolic ctx path exits jump fresh] ∧
      output.items.reverse = [.label (labelAt fresh), .branch false (jumpTarget exits jump),
        .label (labelAt (fresh+1))] := by
  have body := statement_body_run run
  cases selected <;> cases body <;> exact ⟨rfl, rfl⟩

attribute [local irreducible] R3.Control.Contains R3.Control.Tail S4Homes.recipeExpression S4Homes.recipeStatement

theorem OutsideAt.contains {route : List Nat} {jump whole : Stmt}
    (h : OutsideAt route jump whole) (ctx : S4Homes.Context) (path : List Nat) (exits : Exits)
    (continuation : ControlPoint) :
    R3.Control.Contains (S4Homes.recipeStatement ctx (path++route) exits .endFunction jump)
      (S4Homes.recipeStatement ctx path exits continuation whole) := by
  induction h generalizing path continuation
  case root stmt selected =>
    simp only [List.append_nil]
    have same : S4Homes.recipeStatement ctx path exits .endFunction stmt = S4Homes.recipeStatement ctx path exits continuation stmt := by
      cases selected <;> rw [statement_factor, statement_factor] <;> rfl
    rw [same]
    exact R3.Control.contains_self _ (tail_statement _ _ _ _ _)
  all_goals
    conv => rhs; rw [statement_factor]
    simp only [statementCore, bind_assoc, ← List.append_assoc]
    repeat' (first
      | apply_assumption
      | (refine R3.Control.contains_bind_left _ _ _ ?_ ?_
         · apply_assumption)
      | (refine R3.Control.contains_bind_right _ _ _ (fun value => ?_))
      | exact R3.Control.tail_pure _
      | exact R3.Control.tail_freshLabel
      | exact R3.Control.tail_pure _
      | (intro value)
      | exact R3.Control.tail_emit _
      | exact R3.Control.tail_addNode _ _ _ _ _ _
      | exact tail_expression _ _ _
      | exact tail_statement _ _ _ _ _
      | (refine R3.Control.tail_bind _ _ ?_ (fun value => ?_)))

theorem while_jump_shape {ctx : S4Homes.Context} {path : List Nat} {exits : Exits}
    {continuation : ControlPoint} {prep body jump : Stmt} {condition : Expr} {ann : LoopAnn}
    {fresh : Nat} {output : BuildState} {route : List Nat}
    (outside : OutsideAt route jump body)
    (run : (S4Homes.recipeStatement ctx path exits continuation (.while prep condition ann body)).run {fresh} = .ok ((), output)) :
    headSymbolic ctx path exits prep condition ann body fresh ∈ output.nodes ∧
    breakSymbolic ctx path exits ann fresh ∈ output.nodes ∧
    ∃ jumpFresh isolated before after,
      (S4Homes.recipeStatement ctx (path++[3]++route)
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
  have contained : R3.Control.Contains (S4Homes.recipeStatement ctx (path++[3]) inner (.loopNext prep condition ann body) body)
      (whileTail ctx path exits prep condition ann body (labelAt (fresh+2)) (labelAt (fresh+3))
        (labelAt (fresh+4)) (labelAt (fresh+5)) (labelAt (fresh+6)) (labelAt (fresh+1))) := by
    unfold whileTail
    repeat' (first
      | exact R3.Control.contains_self _ (tail_statement _ _ _ _ _)
      | (refine R3.Control.contains_bind_left _ _ _ ?_ ?_
         · exact R3.Control.contains_self _ (tail_statement _ _ _ _ _))
      | (refine R3.Control.contains_bind_right _ _ _ (fun value => ?_))
      | exact R3.Control.tail_pure _
      | (intro value)
      | exact R3.Control.tail_emit _
      | exact R3.Control.tail_addNode _ _ _ _ _ _
      | (refine R3.Control.tail_bind _ _ ?_ (fun value => ?_)))
  have selected := R3.Control.contains_trans (Control.OutsideAt.contains outside ctx (path++[3]) inner (.loopNext prep condition ann body)) contained
  unfold R3.Control.Contains at selected
  obtain ⟨jumpFresh, value, isolated, before, after, jumpRun, items, nodes⟩ := selected headed () output hr
  cases value
  exact ⟨header, broken, jumpFresh, isolated, before, after, jumpRun, items, nodes⟩

#print axioms jump_shape
#print axioms OutsideAt.contains
#print axioms while_jump_shape
end Validator.Lower.FragmentV1.S4Homes.Recipe.Control
