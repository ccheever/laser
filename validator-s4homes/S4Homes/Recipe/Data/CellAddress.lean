import S4Homes.Recipe.Transport
import S4Homes.Recipe.Data.Ownership

/-!
[observed] Syntax port of `S4Homes/R3/Data/CellAddress.lean` to the atomic recipe builder.

[inferred] Resolve borrowed cells to their direct ancestor homes. The witness
is extracted from BindingRel, not supplied as a recipeStatement execution summary.
Unique ownership makes equal cells share one address and separates different
cells by eight bytes, which is the frame needed for aliased result writes.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — normalize forwarded aliases to unique physical owner slots.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.Data
open R3
open Showcase.FragmentV1 Validator.Lower.FragmentV1.Recipe Simulation.Frames
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem cell_address_unique (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Recipe.Static atomicWide p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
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
    (static : Recipe.Static atomicWide p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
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

end Validator.Lower.FragmentV1.S4Homes.Recipe.Data
