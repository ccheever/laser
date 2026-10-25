import Validator.Lower.FragmentV1.Simulation.Statements.Split
import Validator.Lower.FragmentV1.Simulation.Statements.ControlSource
import Validator.Lower.FragmentV1.Simulation.Statements.LoopBodyShape
import Validator.Lower.FragmentV1.Simulation.Statements.TestExpressions
import Validator.Lower.FragmentV1.Simulation.Statements.BranchResolution
import Validator.Lower.FragmentV1.Simulation.Statements.LoopExit.Cases

/-!
[inferred] Independent false-test and break-completion proof lane. This does
not assume either the jump proof or the erased-fallthrough proof.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — preserve false-test exit and break-invariant timing.
-/
namespace Validator.Lower.FragmentV1.Simulation.Statements
open Showcase.FragmentV1

theorem loop_exit_steps (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static p candidate image) (expressions : ExpressionCorrect p candidate image) :
    LoopExitSteps p image := by
  intro a ir next s related _ selected stepped _
  cases selected with
  | falseTest prep condition ann body previous rest todo evaluated =>
    exact LoopExit.false_test_step h expressions related prep body condition ann previous rest todo evaluated stepped
  | breakDone ann rest todo =>
    exact LoopExit.break_done_step h related ann rest todo stepped

#print axioms loop_exit_steps
end Validator.Lower.FragmentV1.Simulation.Statements
