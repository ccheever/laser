import SClean.CopyRows
import SClean.DemandSound
import SClean.LinksSound
import SPromote.ContextPrivate

/-!
[inferred] Reuse the promotion proof's generic demand analysis of bounded
private words. The new source rows have the same typed private-copy effects;
their carried/read memberships come from the new checked liveness relation.
-- @ref LLP 0002.003#34-producers — derive private-copy semantic premises from checked source demand.
-/
namespace SClean.CopyDemand
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem adapter (row : Demand.Row) (load : Bool) (rt : Arm64.Reg) (offset : Addr) :
    Demand.effects row (.memory load .x rt 6 (.offset offset)) =
      SPromote.Context.demandEffects (LinksSound.row row) (.memory load .x rt 6 (.offset offset)) := by
  cases load <;> rfl

theorem load (row : Demand.Row) (destination : Fin 31) (slot : Fin 3238)
    (ordinary : destination.val ≠ 30)
    (valid : DemandSound.CheckedEffects row (.memory true .x (Recipe.reg destination) 6 (.offset (BitVec.ofNat 64 (8*slot.val))))) :
    (∀ q ∈ row.out, q ≠ destination.val → q ∈ row.live) ∧
      (destination.val ∈ row.out → 100000+8*slot.val ∈ row.live) := by
  have checked := valid.effect
  rw [adapter] at checked
  obtain ⟨definitions,needed⟩ := SPromote.ContextPrivate.load_effects (LinksSound.row row) destination slot ordinary checked (by have := slot.isLt; omega)
  constructor
  · intro q member untouched
    rcases valid.carry q member with defined | carried
    · change q ∈ (LinksSound.row row).definitions at defined
      rw [definitions] at defined
      exact False.elim (untouched (List.mem_singleton.mp defined))
    · exact carried
  · intro demanded
    exact valid.uses _ (needed demanded)

theorem store (row : Demand.Row) (input : Fin 31) (slot : Fin 3238)
    (ordinary : input.val ≠ 30)
    (valid : DemandSound.CheckedEffects row (.memory false .x (Recipe.reg input) 6 (.offset (BitVec.ofNat 64 (8*slot.val))))) :
    (∀ q ∈ row.out, q ≠ 100000+8*slot.val → q ∈ row.live) ∧
      (100000+8*slot.val ∈ row.out → input.val ∈ row.live) := by
  have checked := valid.effect
  rw [adapter] at checked
  obtain ⟨definitions,needed⟩ := SPromote.ContextPrivate.store_effects (LinksSound.row row) input slot ordinary checked (by have := slot.isLt; omega)
  constructor
  · intro q member untouched
    rcases valid.carry q member with defined | carried
    · change q ∈ (LinksSound.row row).definitions at defined
      rw [definitions] at defined
      exact False.elim (untouched (List.mem_singleton.mp defined))
    · exact carried
  · intro demanded
    exact valid.uses _ (needed demanded)

theorem link (row : Demand.Row) (load : Bool) (slot : Fin 3238)
    (valid : DemandSound.CheckedEffects row (.memory load .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val)))))
    (data : row.out.all DataDemand.data = true) (linkSlot : 8*slot.val ∈ Links.proposal.links) :
    let destination := if load then 30 else 100000+8*slot.val
    let input := if load then 100000+8*slot.val else 30
    (∀ q ∈ row.out, q ≠ destination → q ∈ row.live) ∧ (destination ∈ row.out → input ∈ row.live) := by
  intro destination input
  have empty : row.definitions = [] := by
    have checked := valid.effect
    change some (SPromote.Static.Effects.mk [6] []) = some ⟨row.uses,row.definitions⟩ at checked
    exact (congrArg SPromote.Static.Effects.definitions (Option.some.inj checked)).symm
  have absent : destination ∉ row.out := by
    intro member
    have checked := List.all_eq_true.mp data destination member
    cases load with
    | true => exact DataDemand.no_lr 30 checked rfl
    | false =>
      have missing := DataDemand.no_link (100000+8*slot.val) checked (by omega)
      simp only [Nat.add_sub_cancel_left] at missing
      exact missing linkSlot
  exact ⟨fun q member _ => (valid.carry q member).resolve_left (by rw [empty]; simp),fun member => False.elim (absent member)⟩

#print axioms load
#print axioms store
end SClean.CopyDemand
