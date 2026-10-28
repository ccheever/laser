import SPromote.Advance
import SPromote.PrivateOrigins
import SPromote.CopyRegisters
import SPromote.Names

/-!
[inferred] A promoted private store writes its allocated register. Its source
backing write is omitted only outside the retained-byte domain; dead stored
values impose no equality while interference protects every live location.
-- @ref LLP 0002.003#118-s4-the-route — preserve the complete relation for removed private stores.
-/
namespace SPromote.PrivateStoreBoundary
open Validator Showcase.FragmentV1 Lower.FragmentV1 CopyMachine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

theorem execute (frame code host : Addr) (context index : Nat)
    (source target : FragmentV1Machine.State) (input allocated : Fin 31) (slot : Fin 3238)
    (position : Nat) (row : Context.Row) (raw : Static.Row)
    (rowAt : Context.rowAt context index = row) (rowContext : row.context = context)
    (valid : Checked.RowValid position row (.memory false .x (Recipe.reg input) 6
      (.offset (BitVec.ofNat 64 (8*slot.val)))))
    (ordinary : input.val ≠ 30)
    (slotPlan : Context.plan context (ScalarMachine.slotName slot) = allocated.val)
    (rawShape : Static.effects (.memory false .x (Recipe.reg input) 6
      (.offset (BitVec.ofNat 64 (8*slot.val)))) = some ⟨raw.uses,raw.definitions⟩)
    (constantEdge : Abstract.edgeCheck (Abstract.atIndex index) raw
      (.memory false .x (Recipe.reg input) 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) (index+1) = true)
    (linkEdge : Links.edgeCheck (Links.atRow context index) row
      (.memory false .x (Recipe.reg input) 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) = true)
    (names : (Links.atRow context index).known.all (fun pair => OriginShape.allowed pair.1) = true)
    (next : (context,index+1) ∈ row.successors)
    (point : Target.point (index+1) = Target.point index+1)
    (nowrap : frame.toNat+25904 ≤ 2^64)
    (related : Boundary.Related frame code host context index source target) :
    Boundary.Related frame code host context (index+1)
      (Word.exec (.memory false .x (Recipe.reg input) 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) source)
      (Word.execute [Recipe.move allocated input] target) := by
  let left : Copy 3238 := .store input slot
  let right : Copy 3238 := .move allocated input
  have color := Names.color_bounds allocated.val (Names.promoted_color context slot allocated slotPlan)
  have moved : Context.plan context (ScalarMachine.slotName slot) ≠ ScalarMachine.slotName slot := by
    rw [slotPlan]
    have bound := allocated.isLt
    simp only [ScalarMachine.slotName]
    omega
  have promoted : Static.plan (ScalarMachine.slotName slot) ≠ ScalarMachine.slotName slot := by
    rw [←Names.context_static context _ moved]
    exact moved
  have avoids6 : allocated ≠ 6 := fun same => color.2.1 (congrArg (fun register : Fin 31 => register.val) same)
  have avoids18 : allocated ≠ 18 := fun same => color.2.2.1 (congrArg (fun register : Fin 31 => register.val) same)
  have avoids29 : allocated ≠ 29 := fun same => color.2.2.2.1 (congrArg (fun register : Fin 31 => register.val) same)
  have wordBound : 8*slot.val < 2^64 := by have := slot.isLt; omega
  have placed := ContextPrivate.promoted_store position row frame source.machine target.machine input allocated slot
    valid ordinary wordBound related.sourceBase nowrap (by simpa only [rowContext] using slotPlan)
    (by simpa only [rowAt,rowContext] using related.live)
  have sourceFrame := CopyRegisters.state_frame source.machine left
  have targetFrame := CopyRegisters.state_frame target.machine right
  have sourceOrigin := PrivateOrigins.copy (Links.sourceValue (code+72) host) frame (Links.atRow context index)
    source.machine left related.sourceBase nowrap names (PrivateOrigins.promoted_slot_unprotected slot promoted) related.sourceLinks
  have targetOrigin := PrivateOrigins.copy (Links.targetValue code host) frame (Links.atRow context index)
    target.machine right related.targetBase nowrap names (PrivateOrigins.physical_unprotected allocated color.2.2.2.2) related.targetLinks
  apply Advance.execute frame code host context index (index+1) source target left.instruction [right.instruction]
    position row raw valid rowContext related rawShape (by trivial) constantEdge linkEdge next
  · change source.machine.pc+4 = _
    rw [related.sourcePC]
    simp [Nat.mul_add,BitVec.ofNat_add,BitVec.add_assoc]
  · change target.machine.pc+4 = _
    rw [related.targetPC,point]
    simp [Nat.mul_add,BitVec.ofNat_add,BitVec.add_assoc]
  · simpa only [rowContext,Word.execute,Word.exec,left,right,Copy.instruction] using placed
  · exact (copy_base source.machine left (by trivial)).trans related.sourceBase
  · exact (copy_base target.machine right avoids6).trans related.targetBase
  · exact sourceFrame.1.trans (related.stack.trans targetFrame.1.symm)
  · exact sourceFrame.2.1.trans (related.vectors.trans targetFrame.2.1.symm)
  · exact ⟨(CopyRegisters.register_frame source.machine left 18 (by trivial)).trans
        (related.reserved.1.trans (CopyRegisters.register_frame target.machine right 18 avoids18).symm),
      (CopyRegisters.register_frame source.machine left 29 (by trivial)).trans
        (related.reserved.2.trans (CopyRegisters.register_frame target.machine right 29 avoids29).symm)⟩
  · exact MemoryFrame.pair_frame (Boundary.DataByte frame code) source target _ _
      (fun address member => ⟨related.memory address member,related.initialized address member⟩)
      (MemoryFrame.copy_frame frame code source left related.sourceBase nowrap)
      (MemoryFrame.copy_frame frame code target right related.targetBase nowrap)
  · apply Initialization.target_write (Initialization.Retained frame) (Word.exec left.instruction source) target right.instruction
    exact Initialization.omitted_slot frame source target input slot related.sourceBase nowrap promoted
      (Initialization.retained_of_slots frame source target related.retainedInit)
  · intro location tag known
    dsimp only [left,Copy.instruction] at known
    rw [PrivateOrigins.ordinary_after _ _ false input _ ordinary] at known
    exact sourceOrigin location tag known
  · intro location tag known
    dsimp only [left,Copy.instruction] at known
    rw [PrivateOrigins.ordinary_after _ _ false input _ ordinary] at known
    exact targetOrigin location tag known

#print axioms execute
end SPromote.PrivateStoreBoundary
