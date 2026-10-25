import Validator.Lower.FragmentV1.Simulation.Frames.Split
import Validator.Lower.FragmentV1.Simulation.Frames.Push
import Validator.Lower.FragmentV1.Simulation.Frames.Link
import Validator.Lower.FragmentV1.Simulation.Frames.ValueArgument
import Validator.Lower.FragmentV1.Simulation.Frames.InoutArgument
import Validator.Lower.FragmentV1.Simulation.Frames.BufferArgument

/-!
[inferred] Independent call-entry work unit; see ../SPLIT.md for local premises.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — establish the callee relation after real encoded setup.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames
open Showcase.FragmentV1

theorem call_entry (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (expressions : ExpressionCorrect p candidate image) :
    CallEntryCorrect p image := by
  sorry

end Validator.Lower.FragmentV1.Simulation.Frames
