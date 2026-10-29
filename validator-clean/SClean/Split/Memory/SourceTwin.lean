import SClean.Split.Memory.SourceCopy

/-!
[inferred] Two disjoint admitted source images suffice for every ordinary
read: a common address permitted in both must use a common caller region.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — derive caller provenance from two actual safe executions.
-/
namespace SClean.Split.Memory
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] SPromote.promotedImage SClean.cleanImage FragmentV1Machine.Overlay

theorem fresh_separating (run : Run) (extra : Region) (smallExtra : extra.bytes ≤ 2^57) :
    ∃ base, ReferenceEntry.Space run.a base run.target ∧
      (SPromote.ShiftedRegions.image (ReferenceEntry.input run.a base)).Disjoint extra := by
  let regions := Fresh.forbidden run.a (run.target.machine.x 30) ++ [extra]
  have length : regions.length = 9 := by
    simp only [regions,List.length_append,Fresh.count,List.length_singleton]
  have small : ∀ region ∈ regions, region.bytes ≤ 2^57 := by
    intro region member
    rcases List.mem_append.mp member with common | extraMember
    · exact Fresh.small run.a run.memory run.target run.contract run.entry _ region common
    · have same := List.mem_singleton.mp extraMember
      rw [same]
      exact smallExtra
  obtain ⟨index,bound,unused⟩ := missing_index
    (regions.map (fun region => (region.base.toNat+region.bytes)/2^58))
  have indexBound : index < 10 := by simpa only [List.length_map,length] using bound
  let base := index*2^58
  have separate : ∀ region ∈ regions,
      base+2^33 ≤ region.base.toNat ∨ region.base.toNat+region.bytes ≤ base := by
    intro region member
    have size := small region member
    have notIndex : (region.base.toNat+region.bytes)/2^58 ≠ index := by
      intro same
      exact unused (List.mem_map.mpr ⟨region,member,same⟩)
    dsimp only [base]
    omega
  have space : ReferenceEntry.Space run.a base run.target :=
    ⟨by dsimp only [base]; omega,by dsimp only [base]; omega,
      fun region member => separate region (List.mem_append_left _ member)⟩
  refine ⟨base,space,?_⟩
  have gap := separate extra (List.mem_append_right _ List.mem_cons_self)
  change (BitVec.ofNat 64 base).toNat+36252 ≤ extra.base.toNat ∨
    extra.base.toNat+extra.bytes ≤ (BitVec.ofNat 64 base).toNat
  rw [ReferenceEntry.base_value space]
  rcases gap with left | right
  · exact Or.inl (Nat.le_trans (Nat.add_le_add_left (by decide : 36252 ≤ 2^33) base) left)
  · exact Or.inr right

structure SourceTwin (run : Run) where
  copy : SourceCopy run
  images : (SPromote.ShiftedRegions.image (ReferenceEntry.input run.a copy.base)).Disjoint
    (SPromote.ShiftedRegions.image (ReferenceEntry.input run.a run.base))

theorem source_twin (run : Run) : Nonempty (SourceTwin run) := by
  obtain ⟨base,space,separate⟩ := fresh_separating run
    (SPromote.ShiftedRegions.image (ReferenceEntry.input run.a run.base)) (by change (36252 : Nat) ≤ 2^57; decide)
  have admitted := ReferenceContract.admitted run.a run.memory run.target
    run.contract run.machine run.entry space
  have machine := ReferenceEntry.machine run.a base run.memory run.target run.machine
  have entry := ReferenceEntry.artifact run.a base run.target space run.entry
  obtain ⟨ir,fuel,result,observation,instructions,started,ran,observed,located,safe,
    scope,returned,machineObserved,abi⟩ :=
    PromotionWitness.paired (ReferenceEntry.input run.a base)
      (ReferenceEntry.state run.a base run.target).machine.mem
      (ReferenceEntry.state run.a base run.target) admitted machine entry
  exact ⟨⟨⟨base,space,observation,instructions,located,safe,scope,returned,machineObserved,abi⟩,separate⟩⟩

#print axioms source_twin
end SClean.Split.Memory
