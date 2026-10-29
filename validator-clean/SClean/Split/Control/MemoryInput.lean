import SClean.Split.Control.RowControl
import SClean.Split.Control.OperandShape
import SPromote.PrimitiveMemory

/-!
[inferred] Read/write permissions and classified footprints come from each
replica's actual residual source execution at the current source coordinate.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — retain actual source safety when dispatching indirect memory rows.
-/
namespace SClean.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem reg_nonframe (base : Fin 31) (nonframe : base.val ≠ 6) : Recipe.reg base ≠ (6 : Arm64.Reg) := by
  intro same
  have numeric := congrArg BitVec.toNat same
  rw [Recipe.reg_toNat] at numeric
  exact nonframe numeric

theorem memory_input (run : Run) (cursor : Cursor) (sources : Placement run → FragmentV1Machine.State)
    (target : FragmentV1Machine.State) (invariant : RowInvariant run cursor sources target)
    (load : Bool) (size : Arm64.Size) (register base : Fin 31) (offset : Addr) (nonframe : base.val ≠ 6)
    (source : Position.source cursor.index = .memory load size (Recipe.reg register) (Recipe.reg base) (.offset offset)) :
    (∀ placement, FragmentV1Machine.AccessAllowed (sources placement)
      ⟨load,(sources placement).machine.x base+offset,size.bytes⟩) ∧
    (∀ placement, SPromote.AccessClass.Classified run.a.frames (BitVec.ofNat 64 placement.val)
      SPromote.Context.proposal.taken ⟨load,(sources placement).machine.x base+offset,size.bytes⟩) := by
  have current := fun placement => certified_next run placement (sources placement) cursor.index cursor.bounds.2.2
    (invariant.heap.certified placement) (invariant.pcs.1 placement)
  constructor
  · intro placement
    have safe := (current placement).1
    rw [source] at safe
    apply safe
    rw [SPromote.MemoryResources.accesses]
    exact List.mem_singleton_self _
  · intro placement
    have scope := (current placement).2.1
    rw [source] at scope
    exact SPromote.PrimitiveMemory.classified run.a.frames (BitVec.ofNat 64 placement.val)
      SPromote.Context.proposal.taken (sources placement) load size register base offset nonframe scope

theorem memory_ordinary (cursor : Cursor) (load : Bool) (size : Arm64.Size) (register base : Fin 31)
    (offset : Addr) (nonframe : base.val ≠ 6)
    (source : Position.source cursor.index = .memory load size (Recipe.reg register) (Recipe.reg base) (.offset offset)) :
    register.val ≠ 30 := by
  have result := memory_data_register cursor.index cursor.bounds.2.2 load size (Recipe.reg register) (Recipe.reg base)
    offset (reg_nonframe base nonframe) source
  simpa only [Recipe.reg_toNat] using result

#print axioms memory_input
end SClean.Split.Control
