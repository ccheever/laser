import Validator.Lower.FragmentV1.Simulation.Statements.Split
import Validator.Lower.FragmentV1.Simulation.Statements.StatementExtraction
import Validator.Lower.FragmentV1.Simulation.Statements.StatementShape
import Validator.Lower.FragmentV1.Simulation.Statements.ControlExecution
import Validator.Lower.FragmentV1.Simulation.Statements.Fallthrough.Source
import Validator.Lower.FragmentV1.Simulation.Statements.Fallthrough.Shape

/-!
[inferred] Independent erased-fallthrough proof lane. Source continuation
closure and the zero-word current boundary are proved; the located machine
path through enclosing joins to that continuation remains open.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — erase successful annotations while retaining the entire continuation.
-/
namespace Validator.Lower.FragmentV1.Simulation.Statements
open Showcase.FragmentV1

theorem fallthrough_steps (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static p candidate image) (expressions : ExpressionCorrect p candidate image) :
    FallthroughSteps p image := by
  intro a ir next s related nonFrame selected sourceStep safe
  obtain ⟨statement, rest, erased, todo⟩ := selected
  have same : {ir with todo := .stmt statement::rest} = ir := by
    cases ir
    simp_all
  have source : step p {ir with todo := .stmt statement::rest} = .next next := by
    simpa only [same] using sourceStep
  have successor := erased_source p ir next rest statement erased source
  rw [successor]
  obtain ⟨node, nodeInImage, nodeFunction, nodeSource, zero, pc⟩ :=
    Fallthrough.erased_current_zero h related erased rest todo
  obtain ⟨fn, lookup, current, currentMember, boundary, boundaryMember,
    boundaryFunction, boundaryPath, boundarySource, matching, boundaryPC⟩ := related.completeControl
  have head := current.head_matches ir.todo matching
  rw [todo] at head
  have point : current.source = .statement statement := point_eq_head _ _ _ head
  have tail : rest.map ControlContext.point = current.tail := by
    simp only [ControlContext.Node.matches, point, todo, List.map_cons, ControlContext.point] at matching
    exact (List.cons.inj matching).2
  obtain ⟨destination, destinationMember, destinationMatches⟩ :=
    Fallthrough.function_continuation fn current currentMember rest tail
  -- The destination's complete source tail is established. What remains is
  -- its certified entry label and the finite located join-branch path to it.
  sorry

#print axioms fallthrough_steps
end Validator.Lower.FragmentV1.Simulation.Statements
