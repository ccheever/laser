import Validator.Lower.FragmentV1.Simulation.Frames.Ownership

/-!
[inferred] Resolve borrowed cells to their direct ancestor homes. The witness
is extracted from BindingRel, not supplied as a statement execution summary.
Unique ownership makes equal cells share one address and separates different
cells by eight bytes, which is the frame needed for aliased result writes.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — normalize forwarded aliases to unique physical owner slots.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames
open Showcase.FragmentV1
set_option backward.isDefEq.respectTransparency false

structure CellAddress (image : Image) (a : EntryInput) (ir : Config) (cell : Nat) (ty : Ty) (addr : Addr) where
  frame : Frame
  active : frame ∈ ir.frame :: ir.callers.map (·.frame)
  layout : FunctionFrame
  member : layout ∈ image.allocation.frames
  function : layout.function = frame.function
  binding : Binding
  bound : binding ∈ frame.bindings
  sameCell : binding.cell = cell
  home : Home
  homeMember : home ∈ layout.homes
  name : home.name = binding.decl.name
  scalarType : home.ty = ty
  direct : home.indirect = false
  address : addr = homeAddress a layout home

theorem alias_cell_address (image : Image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (frame : Frame) (layout : FunctionFrame) (binding : Binding) (home : Home)
    (indirect : home.indirect = true)
    (aliases : home.indirect = true → SlotInitialized s (homeAddress a layout home) ∧
      ∃ caller ∈ olderCallers ir frame, ∃ ancestor ∈ image.allocation.frames,
        ancestor.function = caller.frame.function ∧ ∃ ah ∈ ancestor.homes,
          ah.indirect = false ∧ ah.register = none ∧ ah.ty = home.ty ∧
          (if home.indirect then s.machine.mem.readLE (homeAddress a layout home) 8 else homeAddress a layout home) = homeAddress a ancestor ah ∧
          ∃ b ∈ caller.frame.bindings, b.decl.name = ah.name ∧ b.cell = binding.cell) :
    Nonempty (CellAddress image a ir binding.cell home.ty (s.machine.mem.readLE (homeAddress a layout home) 8)) := by
  obtain ⟨_, caller, older, ancestor, ha, function, ah, hm, direct, memory, ty, address, b, hb, name, cell⟩ := aliases indirect
  have active : caller.frame ∈ ir.frame :: ir.callers.map (·.frame) :=
    List.mem_cons_of_mem _ (List.mem_map.mpr ⟨caller, olderCallers_mem ir frame caller older, rfl⟩)
  exact ⟨⟨caller.frame, active, ancestor, ha, function, b, hb, cell, ah, hm, name.symm, ty, direct,
    by simpa only [indirect, ite_true] using address⟩⟩

theorem binding_cell_address (image : Image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (frame : Frame) (active : frame ∈ ir.frame :: ir.callers.map (·.frame))
    (layout : FunctionFrame) (member : layout ∈ image.allocation.frames) (function : layout.function = frame.function)
    (binding : Binding) (bound : binding ∈ frame.bindings) (home : Home) (hm : home ∈ layout.homes)
    (name : home.name = binding.decl.name)
    (aliases : home.indirect = true → SlotInitialized s (homeAddress a layout home) ∧
      ∃ caller ∈ olderCallers ir frame, ∃ ancestor ∈ image.allocation.frames,
        ancestor.function = caller.frame.function ∧ ∃ ah ∈ ancestor.homes,
          ah.indirect = false ∧ ah.register = none ∧ ah.ty = home.ty ∧
          (if home.indirect then s.machine.mem.readLE (homeAddress a layout home) 8 else homeAddress a layout home) = homeAddress a ancestor ah ∧
          ∃ b ∈ caller.frame.bindings, b.decl.name = ah.name ∧ b.cell = binding.cell) :
    Nonempty (CellAddress image a ir binding.cell home.ty (resultTarget a s layout home)) := by
  cases indirect : home.indirect with
  | false =>
    exact ⟨⟨frame, active, layout, member, function, binding, bound, rfl, home, hm, name, rfl, indirect,
      by simp only [resultTarget, indirect, Bool.false_eq_true, ite_false]⟩⟩
  | true =>
    simpa only [resultTarget, indirect, ite_true] using alias_cell_address image a ir s frame layout binding home indirect aliases

theorem cell_address_unique (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (related : StateRel p image a ir s) (cell : Nat) (leftTy rightTy : Ty) (left right : Addr)
    (lhs : CellAddress image a ir cell leftTy left) (rhs : CellAddress image a ir cell rightTy right) :
    left = right ∧ leftTy = rightTy := by
  obtain ⟨layouts, homes⟩ := direct_owner_home_unique p candidate image static a ir s related
    lhs.frame rhs.frame lhs.active rhs.active lhs.layout rhs.layout lhs.member rhs.member lhs.function rhs.function
    lhs.binding rhs.binding lhs.bound rhs.bound lhs.home rhs.home lhs.homeMember rhs.homeMember lhs.name rhs.name
    lhs.direct rhs.direct (lhs.sameCell.trans rhs.sameCell.symm)
  have address : homeAddress a lhs.layout lhs.home = homeAddress a rhs.layout rhs.home := by rw [layouts, homes]
  exact ⟨lhs.address.trans (address.trans rhs.address.symm),
    lhs.scalarType.symm.trans ((congrArg Home.ty homes).trans rhs.scalarType)⟩

theorem cell_address_separate (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (related : StateRel p image a ir s) (leftCell rightCell : Nat) (different : leftCell ≠ rightCell)
    (leftTy rightTy : Ty) (left right : Addr)
    (lhs : CellAddress image a ir leftCell leftTy left) (rhs : CellAddress image a ir rightCell rightTy right) :
    ∀ i, i < 8 → ∀ j, j < 8 → left + BitVec.ofNat 64 i ≠ right + BitVec.ofNat 64 j := by
  have differentOwners : lhs.binding.cell ≠ rhs.binding.cell := by
    simpa only [lhs.sameCell, rhs.sameCell] using different
  have separate := direct_cells_separate p candidate image static a ir s related
    lhs.frame rhs.frame lhs.active rhs.active lhs.layout rhs.layout lhs.member rhs.member lhs.function rhs.function
    lhs.binding rhs.binding lhs.bound rhs.bound lhs.home rhs.home lhs.homeMember rhs.homeMember lhs.name rhs.name differentOwners
  simpa only [SlotSeparate, lhs.address, rhs.address, homeAddress] using separate

#print axioms alias_cell_address
#print axioms cell_address_unique
#print axioms cell_address_separate

end Validator.Lower.FragmentV1.Simulation.Frames
