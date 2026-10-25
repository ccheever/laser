import Validator.Lower.FragmentV1.Simulation.Frames.Split
import Validator.Lower.FragmentV1.Simulation.Frames.EgressSlice
import Validator.Lower.FragmentV1.Simulation.Frames.ImplicitReturn.Ready

/-!
[inferred] Independent implicit-void-return preparation; no expression theorem is needed.
-- @ref LLP 0002.003#34-producers — connect the empty source continuation to the actual egress PC.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames
open Showcase.FragmentV1

theorem implicit_return (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) : ImplicitReturnCorrect p image := by
  intro a ir next s related todo void returned _safe
  obtain ⟨caller, rest, callers, _⟩ := returnValues_void ir next returned
  have nonentry := nested_not_entry p image a ir s related caller rest callers
  obtain ⟨node, nodeMember, nodeFunction, nodePath, nodeSource, nodePC⟩ :=
    empty_current_end p image a ir s related todo
  obtain ⟨layout, member, function, before, after, instructions, pc⟩ :
      ∃ layout ∈ image.allocation.frames, layout.function = ir.frame.function ∧
        ∃ before after, image.intentions = before ++ nestedReturn layout ++ after ∧
          s.machine.pc = a.imageBase + BitVec.ofNat 64 (4 * before.length) := by
    -- Use nonentry and the exact end node when extracting the egress, so its
    -- instruction slice and PC are established together, not chosen separately.
    sorry
  exact implicit_return_of_slice p candidate image static a ir next s related void returned
    layout member function before after instructions pc

end Validator.Lower.FragmentV1.Simulation.Frames
