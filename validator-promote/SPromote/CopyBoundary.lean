import SPromote.Advance
import SPromote.CopyRegisters
import SPromote.ContextRetained

/-!
[inferred] Unchanged private copies share whole-state framing independently
of whether their payload is ordinary scalar data or a relocated saved link.
-- @ref LLP 0002.003#118-s4-the-route — compose retained memory operations through one full machine step.
-/
namespace SPromote.CopyBoundary
open Validator Showcase.FragmentV1 Lower.FragmentV1 CopyMachine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

theorem sequential (operation : Copy words) (state : Arm64.State) :
    (Arm64.exec operation.instruction state).pc = state.pc+4 := by
  cases operation <;> rfl

theorem stores (operation : Copy words) (frame : Addr) (source target : Arm64.State)
    (sourceBase : source.x 6 = frame) (targetBase : target.x 6 = frame) :
    Arm64.Conformance.stores operation.instruction source = Arm64.Conformance.stores operation.instruction target := by
  cases operation with
  | store input slot =>
    change [(source.readX 6+BitVec.ofNat 64 (8*slot.val),8)] = [(target.readX 6+BitVec.ofNat 64 (8*slot.val),8)]
    change [(source.x 6+BitVec.ofNat 64 (8*slot.val),8)] = [(target.x 6+BitVec.ofNat 64 (8*slot.val),8)]
    rw [sourceBase,targetBase]
  | load destination slot => rfl
  | move destination input => rfl

theorem execute (frame code host : Addr) (context index : Nat)
    (source target : FragmentV1Machine.State) (operation : Copy 3238)
    (position : Nat) (row : Context.Row) (raw : Static.Row)
    (rowContext : row.context = context)
    (valid : Checked.RowValid position row operation.instruction)
    (baseSafe : operation.baseSafe) (no18 : CopyRegisters.Avoids 18 operation) (no29 : CopyRegisters.Avoids 29 operation)
    (rawShape : Static.effects operation.instruction = some ⟨raw.uses,raw.definitions⟩)
    (constantEdge : Abstract.edgeCheck (Abstract.atIndex index) raw operation.instruction (index+1) = true)
    (linkEdge : Links.edgeCheck (Links.atRow context index) row operation.instruction = true)
    (next : (context,index+1) ∈ row.successors) (point : Target.point (index+1) = Target.point index+1)
    (nowrap : frame.toNat+25904 ≤ 2^64)
    (related : Boundary.Related frame code host context index source target)
    (placement : Placement.Related (Context.plan context) row.out
      (WordView.view 3238 frame (Word.exec operation.instruction source).machine)
      (WordView.view 3238 frame (Word.exec operation.instruction target).machine))
    (sourceOrigins : ∀ location tag, Links.after (Links.atRow context index) row operation.instruction location = some tag →
      Links.view frame (Word.exec operation.instruction source).machine location = Links.sourceValue (code+72) host tag)
    (targetOrigins : ∀ location tag, Links.after (Links.atRow context index) row operation.instruction location = some tag →
      Links.view frame (Word.exec operation.instruction target).machine location = Links.targetValue code host tag) :
    Boundary.Related frame code host context (index+1)
      (Word.exec operation.instruction source) (Word.exec operation.instruction target) := by
  have sourceFrame := CopyRegisters.state_frame source.machine operation
  have targetFrame := CopyRegisters.state_frame target.machine operation
  apply Advance.execute frame code host context index (index+1) source target operation.instruction [operation.instruction]
    position row raw valid rowContext related rawShape
    (by cases operation <;> trivial) constantEdge linkEdge next
  · change (Arm64.exec operation.instruction source.machine).pc = _
    rw [sequential,related.sourcePC]
    simp [Nat.mul_add,BitVec.ofNat_add,BitVec.add_assoc]
  · change (Arm64.exec operation.instruction target.machine).pc = _
    rw [sequential,related.targetPC,point]
    simp [Nat.mul_add,BitVec.ofNat_add,BitVec.add_assoc]
  · exact placement
  · exact (copy_base source.machine operation baseSafe).trans related.sourceBase
  · exact (copy_base target.machine operation baseSafe).trans related.targetBase
  · exact sourceFrame.1.trans (related.stack.trans targetFrame.1.symm)
  · exact sourceFrame.2.1.trans (related.vectors.trans targetFrame.2.1.symm)
  · exact ⟨(CopyRegisters.register_frame source.machine operation 18 no18).trans
      (related.reserved.1.trans (CopyRegisters.register_frame target.machine operation 18 no18).symm),
      (CopyRegisters.register_frame source.machine operation 29 no29).trans
      (related.reserved.2.trans (CopyRegisters.register_frame target.machine operation 29 no29).symm)⟩
  · exact MemoryFrame.pair_frame (Boundary.DataByte frame code) source target _ _
      (fun address member => ⟨related.memory address member,related.initialized address member⟩)
      (MemoryFrame.copy_frame frame code source operation related.sourceBase nowrap)
      (MemoryFrame.copy_frame frame code target operation related.targetBase nowrap)
  · exact Initialization.common_writes _ source target operation.instruction operation.instruction
      (stores operation frame source.machine target.machine related.sourceBase related.targetBase)
      (Initialization.retained_of_slots frame source target related.retainedInit)
  · exact sourceOrigins
  · exact targetOrigins

#print axioms execute
end SPromote.CopyBoundary
