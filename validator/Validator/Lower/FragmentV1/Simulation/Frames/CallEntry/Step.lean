import Validator.Lower.FragmentV1.Simulation.Frames.CallEntry.Complete

/-!
[inferred] Independent call-entry work unit; see ../SPLIT.md for local premises.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — establish the callee relation after real encoded setup.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames
open Showcase.FragmentV1

theorem call_entry (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (expressions : ExpressionCorrect p candidate image) :
    CallEntryCorrect p image := by
  exact CallEntry.correct p candidate image static

#print axioms call_entry

end Validator.Lower.FragmentV1.Simulation.Frames
