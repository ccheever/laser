import Validator.Lower.FragmentV1.Simulation.Contracts
import Validator.Lower.FragmentV1.CallComposition
import Validator.Lower.FragmentV1.DAGValidation
import Validator.Lower.FragmentV1.ZeroInit

/-!
[inferred] Lane C: spill, argument forwarding, BL and callee prologue; nested
return, reload and result copies. Preserve canonical homes, ancestor aliases,
source frame shapes and suspended continuations. No callee summary is assumed:
the finite-run induction traverses callee steps individually. Validation's DAG
is available to exclude a second active instance of a static function frame.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — preserve aliases and frames across calls and returns.
-/
namespace Validator.Lower.FragmentV1.Simulation
open Showcase.FragmentV1

theorem frame_steps (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static p candidate image) (expressions : ExpressionCorrect p candidate image) :
    FrameSteps p image := by
  sorry

end Validator.Lower.FragmentV1.Simulation
