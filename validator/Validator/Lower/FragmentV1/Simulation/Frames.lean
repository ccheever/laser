import Validator.Lower.FragmentV1.Simulation.Contracts
import Validator.Lower.FragmentV1.CallComposition
import Validator.Lower.FragmentV1.DAGValidation
import Validator.Lower.FragmentV1.ZeroInit
import Validator.Lower.FragmentV1.Simulation.Frames.SourceFrame
import Validator.Lower.FragmentV1.Simulation.Frames.Spill
import Validator.Lower.FragmentV1.Simulation.Frames.CellUpdate
import Validator.Lower.FragmentV1.Simulation.Frames.Link
import Validator.Lower.FragmentV1.Simulation.Frames.VoidReturn
import Validator.Lower.FragmentV1.Simulation.Frames.Push
import Validator.Lower.FragmentV1.Simulation.Frames.EgressSlice
import Validator.Lower.FragmentV1.Simulation.Frames.SplitAssembly
import Validator.Lower.FragmentV1.Simulation.Frames.CallEntry.Step
import Validator.Lower.FragmentV1.Simulation.Frames.ExplicitReturn.Step
import Validator.Lower.FragmentV1.Simulation.Frames.ImplicitReturn.Step
import Validator.Lower.FragmentV1.Simulation.Frames.ReturnResume.Step

/-!
[inferred] Lane C: spill, argument forwarding, BL and callee prologue; nested
return, reload and result copies. Preserve canonical homes, ancestor aliases,
source frame shapes and suspended continuations. No callee summary is assumed:
the finite-run induction traverses callee steps individually. Validation's DAG
is available to exclude a second active instance of a static function frame.
[inferred] The helper modules prove source preservation and individual encoded
setup, alias-update, copy and return ingredients. The assembly is proved from
four independent work units; Frames/SPLIT.md records their remaining obligations.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — preserve aliases and frames across calls and returns.
-/
namespace Validator.Lower.FragmentV1.Simulation
open Showcase.FragmentV1

theorem frame_steps (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static p candidate image) (expressions : ExpressionCorrect p candidate image) :
    FrameSteps p image := by
  exact Frames.frame_steps_of_cases p image
    (Frames.call_entry p candidate image h expressions)
    (Frames.explicit_return p candidate image h expressions)
    (Frames.implicit_return p candidate image h)
    (Frames.return_resume p candidate image h)

#print axioms frame_steps

end Validator.Lower.FragmentV1.Simulation
