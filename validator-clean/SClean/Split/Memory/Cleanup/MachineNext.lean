import SClean.Split.Memory.Cleanup.RowStep
import SClean.Split.Memory.Cleanup.OriginsStep

/-!
[inferred] Concrete memory, PC and pointer-origin components join after a
checked row. Reserved-register certificates preserve SP and the frame base;
no universal safety or value row is assumed.
-- @ref LLP 0002.003#34-producers — rebuild the memory cursor's machine invariant after actual execution.
-/
namespace SClean.Split.Memory.Cleanup
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Interpretation Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

namespace Cursor
variable {run : Run} {source target : FragmentV1Machine.State}

theorem sourceReserved (cursor : Cursor run source target) : ReservedInstruction cursor.instruction := by
  rw [←cursor.sourceShape]
  exact ReservedRows.source cursor.index cursor.indexBound

theorem targetFrame (cursor : Cursor run source target) :
    (optionalState cursor.next target).machine.sp = target.machine.sp ∧
      (optionalState cursor.next target).machine.x 6 = target.machine.x 6 := by
  cases actual : cursor.next with
  | none => exact ⟨rfl,rfl⟩
  | some candidate =>
    have member : candidate ∈ cursor.next.toList := by rw [actual]; simp
    obtain ⟨retained,targetEq⟩ := cursor.retained_candidate candidate member
    have checked := ReservedRows.target (Position.point cursor.index)
      (position_target_bound cursor.index cursor.indexBound retained) target.machine
    rw [targetEq] at checked
    exact ⟨checked.1,checked.2.1⟩

theorem origins_step (head tail : List Instr) (cursor : Cursor run (Replay.stateAt run head) target)
    (split : run.instructions = head++cursor.instruction::tail) (result : Symbolic.Pair)
    (checked : Symbolic.step cursor.index cursor.row.out cursor.instruction cursor.next (Tables.interpret cursor.before) = some result)
    (successor : Nat × Nat) (member : successor ∈ (Demand.Row.successors cursor.row)) :
    OriginsAt run successor (Word.exec cursor.instruction (Replay.stateAt run head)).machine
      (optionalState cursor.next target).machine := by
  rw [optionalState_machine]
  exact Cleanup.origins_step run _ target cursor.block.context cursor.index cursor.machine cursor.row cursor.targetRow cursor.nextDemand
    cursor.instruction cursor.next (Tables.interpret cursor.before) result cursor.indexBound
    ⟨(cursor.certificate.source cursor.offset cursor.bound).1,(cursor.certificate.source cursor.offset cursor.bound).2.1⟩
    cursor.sourceShape cursor.targetShape (cursor.certificate.source cursor.offset cursor.bound).2.2
    (cursor.certificate.targetRow cursor.offset cursor.bound).2.2 cursor.forms cursor.sourcePure cursor.targetPure cursor.meaning
    (cursor.certificate.links cursor.offset cursor.bound).1 (cursor.certificate.links cursor.offset cursor.bound).2
    (Replay.prefix_scope run head _ tail split) checked successor member

theorem machine_next (head tail : List Instr) (cursor : Cursor run (Replay.stateAt run head) target)
    (split : run.instructions = head++cursor.instruction::tail) (result : Symbolic.Pair)
    (checked : Symbolic.step cursor.index cursor.row.out cursor.instruction cursor.next (Tables.interpret cursor.before) = some result)
    (successor : Nat × Nat) (member : successor ∈ (Demand.Row.successors cursor.row))
    (pcs : (Word.exec cursor.instruction (Replay.stateAt run head)).machine.pc = BitVec.ofNat 64 run.base+BitVec.ofNat 64 (4*successor.2) ∧
      (optionalState cursor.next target).machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*Position.point successor.2))
    (memory : MemoryAfter run (Word.exec cursor.instruction (Replay.stateAt run head)) (optionalState cursor.next target)) :
    MachinePair run successor.1 successor.2 (Word.exec cursor.instruction (Replay.stateAt run head)) (optionalState cursor.next target) := by
  have origins := cursor.origins_step head tail split result checked successor member
  have sourceFrame := cursor.sourceReserved (Replay.stateAt run head).machine
  have targetFrame := cursor.targetFrame
  refine ⟨?_,?_,pcs.1,pcs.2,sourceFrame.2.1.trans cursor.machine.sourceBase,
    targetFrame.2.trans cursor.machine.targetBase,
    sourceFrame.1.trans (cursor.machine.stack.trans targetFrame.1.symm),memory.1,memory.2,origins.1,origins.2.1,origins.2.2⟩
  · exact cursor.machine.sourceEntry
  · rw [optionalState_entry]
    exact cursor.machine.targetEntry

#print axioms machine_next
end Cursor
end SClean.Split.Memory.Cleanup
