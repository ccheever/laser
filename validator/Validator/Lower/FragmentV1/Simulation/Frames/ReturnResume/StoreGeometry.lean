import Validator.Lower.FragmentV1.Simulation.Frames.ReturnResume.CopyMemory
import Validator.Lower.FragmentV1.Simulation.Frames.PrivateStore

/-!
[inferred] A direct owner home is separated from every other home and from
descriptor, result, temporary and saved-link slots, including across frames.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — protect caller metadata and uncopied results while assigning one cell.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames.ReturnResume
open Showcase.FragmentV1 Recipe
set_option backward.isDefEq.respectTransparency false

def nonHomeSlots (layout : FunctionFrame) : List Nat :=
  layout.descriptors.flatMap (fun d => [d.baseOffset, d.lengthOffset]) ++
    layout.results ++ layout.temporaries ++ [layout.savedLink]

theorem nonHome_is_slot (layout : FunctionFrame) (offset : Nat) (member : offset ∈ nonHomeSlots layout) :
    offset ∈ layout.slots := by
  have grouped : layout.slots = layout.homes.map (·.offset) ++ nonHomeSlots layout := by
    simp only [FunctionFrame.slots, nonHomeSlots, List.append_assoc]
  rw [grouped]
  exact List.mem_append_right _ member

theorem home_nonHome_ne (p : Program) (allocation : AllocationCandidate)
    (valid : AllocationValid p allocation) (layout : FunctionFrame) (member : layout ∈ allocation.frames)
    (home : Home) (homeMember : home ∈ layout.homes) (offset : Nat) (slot : offset ∈ nonHomeSlots layout) :
    home.offset ≠ offset := by
  have unique : layout.slots.Nodup := (valid.2.2.1 layout member).2.2.2.2.2.2.1.imp (by
    intro a b separate equal
    subst b
    rcases separate with before | after <;> omega)
  have grouped : layout.slots = layout.homes.map (·.offset) ++ nonHomeSlots layout := by
    simp only [FunctionFrame.slots, nonHomeSlots, List.append_assoc]
  rw [grouped] at unique
  exact (List.nodup_append.mp unique).2.2 home.offset (List.mem_map.mpr ⟨home, homeMember, rfl⟩) offset slot

def SlotsExcept (allocation : AllocationCandidate) (a : EntryInput)
    (owner : FunctionFrame) (home : Home) (s t : FragmentV1Machine.State) : Prop :=
  ∀ layout ∈ allocation.frames, ∀ offset ∈ layout.slots,
    (layout ≠ owner ∨ offset ≠ home.offset) →
      SlotSame s t (a.frames + BitVec.ofNat 64 (layout.offset + offset))

theorem slotsExcept_of_storeFrame (p : Program) (allocation : AllocationCandidate)
    (valid : AllocationValid p allocation) (a : EntryInput) (s t : FragmentV1Machine.State)
    (owner : FunctionFrame) (ownerMember : owner ∈ allocation.frames)
    (home : Home) (homeMember : home ∈ owner.homes)
    (noWrap : a.frames.toNat + p.entry.frameBytes ≤ 2^64)
    (frame : StoreFrame s t (homeAddress a owner home)) : SlotsExcept allocation a owner home s t := by
  intro layout member offset slot different
  apply slotSame_of_storeFrame s t _ _ frame
  by_cases same : layout = owner
  · subst layout
    exact allocation_local_slot_separate p allocation valid a.frames noWrap owner ownerMember
      offset home.offset slot (home_is_slot owner home homeMember)
      (different.resolve_left (by simp))
  · exact allocation_slot_separate p allocation valid a.frames noWrap layout owner member ownerMember same
      offset home.offset slot (home_is_slot owner home homeMember)

theorem nonHome_slotSame (p : Program) (allocation : AllocationCandidate) (valid : AllocationValid p allocation)
    (a : EntryInput) (owner : FunctionFrame) (ownerMember : owner ∈ allocation.frames)
    (home : Home) (homeMember : home ∈ owner.homes) (s t : FragmentV1Machine.State)
    (same : SlotsExcept allocation a owner home s t)
    (layout : FunctionFrame) (member : layout ∈ allocation.frames)
    (offset : Nat) (slot : offset ∈ nonHomeSlots layout) :
    SlotSame s t (a.frames + BitVec.ofNat 64 (layout.offset + offset)) := by
  apply same layout member offset (nonHome_is_slot layout offset slot)
  by_cases equal : layout = owner
  · subst layout
    exact Or.inr (Ne.symm (home_nonHome_ne p allocation valid owner ownerMember home homeMember offset slot))
  · exact Or.inl equal

theorem result_slotSame (p : Program) (allocation : AllocationCandidate) (valid : AllocationValid p allocation)
    (a : EntryInput) (owner : FunctionFrame) (ownerMember : owner ∈ allocation.frames)
    (home : Home) (homeMember : home ∈ owner.homes) (s t : FragmentV1Machine.State)
    (same : SlotsExcept allocation a owner home s t)
    (callee : FunctionFrame) (member : callee ∈ allocation.frames) (offset : Nat) (slot : offset ∈ callee.results) :
    SlotSame s t (a.frames + BitVec.ofNat 64 (callee.offset + offset)) := by
  apply nonHome_slotSame p allocation valid a owner ownerMember home homeMember s t same callee member offset
  simp only [nonHomeSlots, List.mem_append]
  exact Or.inl (Or.inl (Or.inr slot))

theorem storeFrame_public (p : Program) (image : Image) (a : EntryInput) (ir : Config)
    (s t : FragmentV1Machine.State) (related : StateRel p image a ir s)
    (allocation : AllocationValid p image.allocation) (owner : FunctionFrame)
    (member : owner ∈ image.allocation.frames) (home : Home) (homeMember : home ∈ owner.homes)
    (frame : StoreFrame s t (homeAddress a owner home)) :
    ∀ region ∈ entryRegions p a, region.role ≠ .frames → ∀ addr, region.Contains addr →
      t.machine.mem addr = s.machine.mem addr ∧ t.initialized addr = s.initialized addr := by
  intro region regionMember role addr inside
  apply frame addr
  intro j hj
  exact public_private_ne p a s.entry.machine.mem related.entryContract related.artifactEntry.frameNoWrap
    (owner.offset + home.offset)
    (allocation_slot_bound p image.allocation allocation owner member home.offset (home_is_slot owner home homeMember))
    region regionMember role addr inside j hj

theorem storeFrame_host (p : Program) (allocation : AllocationCandidate) (valid : AllocationValid p allocation)
    (a : EntryInput) (owner : FunctionFrame) (member : owner ∈ allocation.frames)
    (home : Home) (homeMember : home ∈ owner.homes) (s t : FragmentV1Machine.State)
    (noWrap : a.frames.toNat + p.entry.frameBytes ≤ 2^64)
    (frame : StoreFrame s t (homeAddress a owner home)) :
    ∀ j, j < 10 → SlotSame s t (a.frames + BitVec.ofNat 64 (8*j)) := by
  intro j hj
  apply slotSame_of_storeFrame s t _ _ frame
  have bound := allocation_slot_bound p allocation valid owner member home.offset (home_is_slot owner home homeMember)
  have lower : 80 ≤ owner.offset := (valid.2.2.1 owner member).1
  exact slot_separate a.frames p.entry.frameBytes (8*j) (owner.offset + home.offset) noWrap
    (by omega) bound (Or.inl (by omega))

#print axioms slotsExcept_of_storeFrame
end Validator.Lower.FragmentV1.Simulation.Frames.ReturnResume
