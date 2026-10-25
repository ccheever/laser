import Validator.Lower.FragmentV1.Simulation.Frames.Split
import Validator.Lower.FragmentV1.Simulation.Frames.EgressSlice
import Validator.Lower.FragmentV1.Simulation.Frames.ImplicitReturn.Ready
import Validator.Lower.FragmentV1.Simulation.Frames.ImplicitReturn.Egress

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
  obtain ⟨node, nodeMember, nodeFunction, _nodePath, nodeSource, nodePC⟩ :=
    empty_current_end p image a ir s related todo
  obtain ⟨fn, lookup, _⟩ := related.frameShape.1
  have name := (lookup_function lookup).2
  obtain ⟨layout, member, function, before, after, instructions, offset⟩ :=
    ImplicitReturn.static_end_egress p candidate image static fn
      (by simpa only [name] using lookup) (by simpa only [name] using nonentry)
      node nodeMember (nodeFunction.trans name.symm) nodeSource
  have pc : s.machine.pc = a.imageBase + BitVec.ofNat 64 (4 * before.length) := by
    rw [nodePC, offset]
  exact implicit_return_of_slice p candidate image static a ir next s related void returned
    layout member (function.trans name) before after instructions pc

#print axioms implicit_return

end Validator.Lower.FragmentV1.Simulation.Frames
