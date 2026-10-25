import Validator.Lower.FragmentV1.Simulation.Statements.Split
import Validator.Lower.FragmentV1.Simulation.Statements.ControlSource
import Validator.Lower.FragmentV1.Simulation.Statements.Jumps.Execution

/-!
[inferred] Independent nearest-loop jump proof lane. Its break destination
is the pending loopBreak task, whose later completion belongs to LoopExit.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — preserve nearest break and continue without a loop-summary assumption.
-/
namespace Validator.Lower.FragmentV1.Simulation.Statements
open Showcase.FragmentV1

theorem jump_steps (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static p candidate image) (expressions : ExpressionCorrect p candidate image) :
    JumpSteps p image := by
  clear expressions
  intro a ir next s related _ selected stepped _
  obtain ⟨statement, rest, selected, todo⟩ := selected
  have choice : ∃ continue_ : Bool, statement = if continue_ then .continueLoop else .breakLoop := by
    cases selected
    · exact ⟨false, rfl⟩
    · exact ⟨true, rfl⟩
  obtain ⟨continue_, rfl⟩ := choice
  obtain ⟨destination, exited, successor⟩ := exit_source p ir next rest continue_
    (by simpa only [← todo] using stepped)
  rw [successor]
  exact Jumps.jump_entry h related continue_ rest destination todo exited

#print axioms jump_steps
end Validator.Lower.FragmentV1.Simulation.Statements
