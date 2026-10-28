import SPromote.Advance
import SPromote.PrivateOrigins
import SPromote.CopyRegisters

/-!
[inferred] A promoted private load is an actual register move. This complete
boundary step shares one proof across all offsets and colors; source memory
safety and target fetch placement are composed separately by the path driver.
-- @ref LLP 0002.003#118-s4-the-route — preserve the full machine relation for every removed private load.
-/
namespace SPromote.PrivateLoadBoundary
open Validator Showcase.FragmentV1 Lower.FragmentV1 CopyMachine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

theorem execute (frame code host : Addr) (context index : Nat)
    (source target : FragmentV1Machine.State) (destination allocated : Fin 31) (slot : Fin 3238)
    (position : Nat) (row : Context.Row) (raw : Static.Row)
    (rowAt : Context.rowAt context index = row) (rowContext : row.context = context)
    (valid : Checked.RowValid position row (.memory true .x (Recipe.reg destination) 6
      (.offset (BitVec.ofNat 64 (8*slot.val)))))
    (ordinary : destination.val ≠ 30) (noBase : destination ≠ 6)
    (noReserved18 : destination ≠ 18) (noReserved29 : destination ≠ 29)
    (slotPlan : Context.plan context (ScalarMachine.slotName slot) = allocated.val)
    (rawShape : Static.effects (.memory true .x (Recipe.reg destination) 6
      (.offset (BitVec.ofNat 64 (8*slot.val)))) = some ⟨raw.uses,raw.definitions⟩)
    (constantEdge : Abstract.edgeCheck (Abstract.atIndex index) raw
      (.memory true .x (Recipe.reg destination) 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) (index+1) = true)
    (linkEdge : Links.edgeCheck (Links.atRow context index) row
      (.memory true .x (Recipe.reg destination) 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) = true)
    (names : (Links.atRow context index).known.all (fun pair => OriginShape.allowed pair.1) = true)
    (next : (context,index+1) ∈ row.successors)
    (point : Target.point (index+1) = Target.point index+1)
    (nowrap : frame.toNat+25904 ≤ 2^64)
    (related : Boundary.Related frame code host context index source target) :
    Boundary.Related frame code host context (index+1)
      (Word.exec (.memory true .x (Recipe.reg destination) 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) source)
      (Word.execute [Recipe.move destination allocated] target) := by
  let left : Copy 3238 := .load destination slot
  let right : Copy 3238 := .move destination allocated
  have wordBound : 8*slot.val < 2^64 := by have := slot.isLt; omega
  have placed := ContextPrivate.promoted_load position row frame source.machine target.machine destination allocated slot
    valid ordinary wordBound related.sourceBase (by simpa only [rowContext] using slotPlan)
    (by simpa only [rowAt,rowContext] using related.live)
  have sourceFrame := CopyRegisters.state_frame source.machine left
  have targetFrame := CopyRegisters.state_frame target.machine right
  have sourceOrigin := PrivateOrigins.copy (Links.sourceValue (code+72) host) frame (Links.atRow context index)
    source.machine left related.sourceBase nowrap names (PrivateOrigins.physical_unprotected destination ordinary) related.sourceLinks
  have targetOrigin := PrivateOrigins.copy (Links.targetValue code host) frame (Links.atRow context index)
    target.machine right related.targetBase nowrap names (PrivateOrigins.physical_unprotected destination ordinary) related.targetLinks
  apply Advance.execute frame code host context index (index+1) source target left.instruction [right.instruction]
    position row raw valid rowContext related rawShape (by trivial) constantEdge linkEdge next
  · change source.machine.pc+4 = _
    rw [related.sourcePC]
    simp [Nat.mul_add,BitVec.ofNat_add,BitVec.add_assoc]
  · change target.machine.pc+4 = _
    rw [related.targetPC,point]
    simp [Nat.mul_add,BitVec.ofNat_add,BitVec.add_assoc]
  · simpa only [rowContext,Word.execute,Word.exec,left,right,Copy.instruction] using placed
  · exact (copy_base source.machine left noBase).trans related.sourceBase
  · exact (copy_base target.machine right noBase).trans related.targetBase
  · exact sourceFrame.1.trans (related.stack.trans targetFrame.1.symm)
  · exact sourceFrame.2.1.trans (related.vectors.trans targetFrame.2.1.symm)
  · exact ⟨(CopyRegisters.register_frame source.machine left 18 noReserved18).trans
        (related.reserved.1.trans (CopyRegisters.register_frame target.machine right 18 noReserved18).symm),
      (CopyRegisters.register_frame source.machine left 29 noReserved29).trans
        (related.reserved.2.trans (CopyRegisters.register_frame target.machine right 29 noReserved29).symm)⟩
  · exact MemoryFrame.pair_frame (Boundary.DataByte frame code) source target _ _
      (fun address member => ⟨related.memory address member,related.initialized address member⟩)
      (MemoryFrame.copy_frame frame code source left related.sourceBase nowrap)
      (MemoryFrame.copy_frame frame code target right related.targetBase nowrap)
  · exact Initialization.common_writes (Initialization.Retained frame) source target left.instruction right.instruction rfl
      (Initialization.retained_of_slots frame source target related.retainedInit)
  · intro location tag known
    dsimp only [left,Copy.instruction] at known
    rw [PrivateOrigins.ordinary_after _ _ true destination _ ordinary] at known
    exact sourceOrigin location tag known
  · intro location tag known
    dsimp only [left,Copy.instruction] at known
    rw [PrivateOrigins.ordinary_after _ _ true destination _ ordinary] at known
    exact targetOrigin location tag known

#print axioms execute
end SPromote.PrivateLoadBoundary
