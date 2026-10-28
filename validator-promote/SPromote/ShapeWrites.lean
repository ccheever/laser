import SPromote.ShapeSound

/-!
[inferred] Full source summaries identify actual scalar load destinations.
-- @ref LLP 0002.003#118-s4-the-route — derive register exclusions from checked semantic write sets.
-/
namespace SPromote.ShapeWrites
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

theorem load (destination : Fin 31) (size : Arm64.Size) (base : Arm64.Reg) (address : Arm64.Address)
    (summary : Static.Effects)
    (shape : Static.effects (.memory true size (Recipe.reg destination) base address) = some summary) :
    destination.val ∈ summary.definitions := by
  change some (Static.normalize ⟨_,Static.destination (Recipe.reg destination)++[]⟩) = some summary at shape
  have same := Option.some.inj shape
  rw [←same]
  simp [Static.destination,Static.register,destination.isLt]

theorem adr (destination : Fin 31) (page : Bool) (offset : Addr) (summary : Static.Effects)
    (shape : Static.effects (.adr page (Recipe.reg destination) offset) = some summary) :
    destination.val ∈ summary.definitions := by
  change some (Static.normalize ⟨[],Static.destination (Recipe.reg destination)⟩) = some summary at shape
  rw [←Option.some.inj shape]
  simp [Static.destination,Static.register,destination.isLt]

#print axioms load
end SPromote.ShapeWrites
