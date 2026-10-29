import SClean.DemandSound
import SClean.PartialAssignment

/-!
[inferred] Pool ADR demand defines only its real physical destination, with
LR filtered from the scalar domain. Every other demanded output is carried.
-- @ref LLP 0002.003#34-producers — derive ADR carries from actual checked instruction effects.
-/
namespace SClean.AdrDemand
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem definitions (row : Demand.Row) (destination : Fin 31) (offset : Addr)
    (valid : DemandSound.CheckedEffects row (.adr false (Recipe.reg destination) offset)) :
    row.definitions = [destination.val].filter (· != 30) := by
  have effects := valid.effect
  change some (SPromote.Static.Effects.mk _ ((SPromote.Static.normalize ⟨[],SPromote.Static.destination (Recipe.reg destination)⟩).definitions.filter (· != 30))) =
    some (SPromote.Static.Effects.mk row.uses row.definitions) at effects
  have outputs := congrArg SPromote.Static.Effects.definitions (Option.some.inj effects)
  dsimp only at outputs
  simpa [SPromote.Static.normalize,SPromote.Static.destination,SPromote.Static.register,destination.isLt,SPromote.Static.ordered,SPromote.Static.insert] using outputs.symm

theorem carried (row : Demand.Row) (destination : Fin 31) (offset : Addr)
    (valid : DemandSound.CheckedEffects row (.adr false (Recipe.reg destination) offset)) :
    ∀ q ∈ row.out, q ≠ destination.val → q ∈ row.live := by
  intro q member different
  rcases valid.carry q member with defined | live
  · rw [definitions row destination offset valid] at defined
    exact False.elim (different (List.mem_singleton.mp ((List.mem_filter.mp defined).1)))
  · exact live

#print axioms carried
end SClean.AdrDemand
