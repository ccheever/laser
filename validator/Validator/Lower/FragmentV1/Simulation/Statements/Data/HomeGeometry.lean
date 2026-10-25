import Validator.Lower.FragmentV1.Simulation.Statements.Data.HomeWrite

/-!
[inferred] Checked slot separation protects pointer slots, descriptors, and
saved links when an assignment writes a direct owner home.
-- @ref LLP 0002.003#34-producers — derive the write frame from allocation geometry.
-/
namespace Validator.Lower.FragmentV1.Simulation.Statements.Data
open Showcase.FragmentV1 Recipe Simulation.Frames
set_option backward.isDefEq.respectTransparency false

def nonHomes (layout : FunctionFrame) : List Nat :=
  layout.descriptors.flatMap (fun d => [d.baseOffset, d.lengthOffset]) ++
    layout.results ++ layout.temporaries ++ [layout.savedLink]

theorem nonHome_slot (layout : FunctionFrame) (offset : Nat) (member : offset ∈ nonHomes layout) :
    offset ∈ layout.slots := by
  have equation : layout.slots = layout.homes.map (·.offset) ++ nonHomes layout := by
    simp only [FunctionFrame.slots, nonHomes, List.append_assoc]
  rw [equation]
  exact List.mem_append_right _ member

theorem home_nonHome_different (p : Program) (allocation : AllocationCandidate)
    (valid : AllocationValid p allocation) (layout : FunctionFrame) (member : layout ∈ allocation.frames)
    (home : Home) (hm : home ∈ layout.homes) (offset : Nat) (ho : offset ∈ nonHomes layout) :
    home.offset ≠ offset := by
  have slots := (valid.2.2.1 layout member).2.2.2.2.2.2.1
  have equation : layout.slots = layout.homes.map (·.offset) ++ nonHomes layout := by
    simp only [FunctionFrame.slots, nonHomes, List.append_assoc]
  rw [equation] at slots
  have separate := (List.pairwise_append.mp slots).2.2 home.offset (List.mem_map.mpr ⟨home, hm, rfl⟩) offset ho
  intro equal
  rw [equal] at separate
  omega

theorem owner_home_separate (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (related : StateRel p image a ir s) (cell : Nat) (ty : Ty) (addr : Addr)
    (owner : CellAddress image a ir cell ty addr)
    (layout : FunctionFrame) (member : layout ∈ image.allocation.frames)
    (home : Home) (hm : home ∈ layout.homes)
    (different : layout ≠ owner.layout ∨ home ≠ owner.home) :
    ∀ i, i < 8 → ∀ j, j < 8 → homeAddress a layout home + BitVec.ofNat 64 i ≠ addr + BitVec.ofNat 64 j := by
  rw [owner.address]
  change SlotSeparate a.frames (layout.offset+home.offset) (owner.layout.offset+owner.home.offset)
  by_cases sameLayout : layout = owner.layout
  · subst layout
    have differentHome : home ≠ owner.home := different.resolve_left (by simp)
    apply allocation_local_slot_separate p image.allocation static.allocation a.frames
      related.artifactEntry.frameNoWrap owner.layout member home.offset owner.home.offset
      (home_is_slot _ _ hm) (home_is_slot _ _ owner.homeMember)
    intro equal
    exact differentHome (home_offset_unique p image.allocation static.allocation owner.layout member
      home owner.home hm owner.homeMember equal)
  · exact allocation_slot_separate p image.allocation static.allocation a.frames
      related.artifactEntry.frameNoWrap layout owner.layout member owner.member sameLayout
      home.offset owner.home.offset (home_is_slot _ _ hm) (home_is_slot _ _ owner.homeMember)

theorem owner_nonHome_separate (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (related : StateRel p image a ir s) (cell : Nat) (ty : Ty) (addr : Addr)
    (owner : CellAddress image a ir cell ty addr)
    (layout : FunctionFrame) (member : layout ∈ image.allocation.frames)
    (offset : Nat) (slot : offset ∈ nonHomes layout) :
    ∀ i, i < 8 → ∀ j, j < 8 →
      a.frames + BitVec.ofNat 64 (layout.offset+offset) + BitVec.ofNat 64 i ≠ addr + BitVec.ofNat 64 j := by
  rw [owner.address]
  change SlotSeparate a.frames (layout.offset+offset) (owner.layout.offset+owner.home.offset)
  by_cases sameLayout : layout = owner.layout
  · subst layout
    exact allocation_local_slot_separate p image.allocation static.allocation a.frames
      related.artifactEntry.frameNoWrap owner.layout member offset owner.home.offset
      (nonHome_slot _ _ slot) (home_is_slot _ _ owner.homeMember)
      (home_nonHome_different p image.allocation static.allocation owner.layout member owner.home owner.homeMember offset slot).symm
  · exact allocation_slot_separate p image.allocation static.allocation a.frames
      related.artifactEntry.frameNoWrap layout owner.layout member owner.member sameLayout
      offset owner.home.offset (nonHome_slot _ _ slot) (home_is_slot _ _ owner.homeMember)

theorem cellShape_setCell (p : Program) (ir : Config) (cell : Nat) (value : Value)
    (shape : ControlContext.CellShape p ir) (bound : cell < ir.state.nextCell) :
    ControlContext.CellShape p (withCell ir cell value) := by
  refine ⟨shape.1, ?_, shape.2.2⟩
  intro other upper
  change ir.state.nextCell ≤ other at upper
  change (if other = cell then _ else _) = none
  rw [ite_eq_right (by omega)]
  exact shape.2.1 other upper

#print axioms owner_home_separate
#print axioms owner_nonHome_separate
#print axioms cellShape_setCell
end Validator.Lower.FragmentV1.Simulation.Statements.Data
