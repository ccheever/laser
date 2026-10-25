import Validator.Lower.FragmentV1.Simulation.Frames.Split
import Validator.Lower.FragmentV1.Simulation.Frames.Source

/-!
[inferred] Pure composition over the four contracts. This module imports no
unfinished implementation; its axiom report is independent of the work units.
-- @ref LLP 0002.003#34-producers — assemble actual finite encoded segments for each small source transition.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames
open Showcase.FragmentV1

theorem frame_steps_of_cases (p : Program) (image : Image)
    (entry : CallEntryCorrect p image) (explicit : ExplicitReturnCorrect p image)
    (implicit : ImplicitReturnCorrect p image) (resume : ReturnResumeCorrect p image) :
    FrameSteps p image := by
  intro a ir next s related transfer stepped safe
  cases sourceTransfer p ir next transfer stepped with
  | call destinations callee args site tail todo prepared =>
    exact entry a ir next s destinations callee args site tail related todo prepared safe
  | returned expressions values tail todo evaluated returned =>
    obtain ⟨t, front, ready⟩ := explicit a ir next s expressions values tail
      related todo evaluated returned safe
    obtain ⟨u, suffix, relatedNext⟩ := resume a ir next t ready safe
    exact ⟨u, front.trans suffix, relatedNext⟩
  | implicit todo void returned =>
    obtain ⟨t, front, ready⟩ := implicit a ir next s related todo void returned safe
    obtain ⟨u, suffix, relatedNext⟩ := resume a ir next t ready safe
    exact ⟨u, front.trans suffix, relatedNext⟩

#print axioms frame_steps_of_cases

end Validator.Lower.FragmentV1.Simulation.Frames
