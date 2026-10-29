import SClean.Split.Memory.Cleanup.RowFacts
import SClean.Split.Memory.Cleanup.ActualReads
import SClean.Split.Memory.Cleanup.MemoryStep
import SClean.Split.Memory.Cleanup.ControlTransitions

/-!
[inferred] One cleanup row consumes its actual source prefix and checked
table state. Loads receive independently justified reads; stores preserve all
visible bytes and ghosts, including untouched output tails.
-- @ref LLP 0002.003#34-producers — join local live interpretation and visible-memory preservation.
-/
namespace SClean.Split.Memory.Cleanup
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Interpretation Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

namespace Cursor
variable {run : Run} {source target : FragmentV1Machine.State}

theorem values_step (head tail : List Instr) (cursor : Cursor run (Replay.stateAt run head) target)
    (split : run.instructions = head++cursor.instruction::tail) (result : Symbolic.Pair)
    (checked : Symbolic.step cursor.index cursor.row.out cursor.instruction cursor.next (Tables.interpret cursor.before) = some result) :
    Meaning run.a.frames (sourcePool run.base) (targetPool run.a) cursor.row.out cursor.targetRow.out result
      (Word.exec cursor.instruction (Replay.stateAt run head)).machine (optionalState cursor.next target).machine := by
  rw [optionalState_machine]
  apply symbolic_row cursor.row cursor.targetRow cursor.nextDemand cursor.instruction cursor.next (Tables.interpret cursor.before) result cursor.index
    (BitVec.ofNat 64 run.base) run.a.imageBase run.a.frames (Replay.stateAt run head).machine target.machine
    cursor.machine.sourceBase cursor.machine.targetBase run.entry.frameNoWrap cursor.machine.sourcePC cursor.machine.targetPC
    (prefix_stable cursor.block cursor.offset cursor.before (Nat.le_of_lt cursor.bound) cursor.tableRun) cursor.meaning
    (cursor.certificate.source cursor.offset cursor.bound).2.2 (cursor.certificate.targetRow cursor.offset cursor.bound).2.2
    (cursor.certificate.data cursor.offset cursor.bound).1 (cursor.certificate.data cursor.offset cursor.bound).2
    cursor.sourceLinks cursor.targetLinks cursor.sourcePure cursor.targetPure cursor.forms ?_ checked
  intro size rt rn offset nonframe sourceEq nextEq demanded
  have form := cursor.forms
  rw [sourceEq] at form
  have notBase : Recipe.reg rn ≠ (6 : Reg) := by
    intro same
    exact nonframe (by simpa only [Recipe.reg_toNat,show (6 : Reg).toNat = 6 from rfl] using congrArg BitVec.toNat same)
  have physical : rt.val < 31 ∧ rn.val < 31 ∧ rt.val ≠ 30 ∧ size ≠ .q := by
    simpa only [formCheck,if_neg notBase,Recipe.reg_toNat,decide_eq_true_eq] using form
  exact actual_read run head tail target cursor split size rt rn offset nonframe physical.2.2.1 sourceEq nextEq demanded

theorem memory_step (head tail : List Instr) (cursor : Cursor run (Replay.stateAt run head) target)
    (split : run.instructions = head++cursor.instruction::tail) (result : Symbolic.Pair)
    (checked : Symbolic.step cursor.index cursor.row.out cursor.instruction cursor.next (Tables.interpret cursor.before) = some result) :
    MemoryAfter run (Word.exec cursor.instruction (Replay.stateAt run head)) (optionalState cursor.next target) :=
  Cleanup.memory_step run _ target cursor.block.context cursor.index cursor.machine cursor.row cursor.targetRow cursor.nextDemand
    cursor.instruction cursor.next (Tables.interpret cursor.before) result cursor.indexBound cursor.sourceShape cursor.targetShape
    (cursor.certificate.source cursor.offset cursor.bound).2.2 (cursor.certificate.targetRow cursor.offset cursor.bound).2.2
    cursor.forms cursor.meaning (Replay.prefix_safe run head _ tail split) checked

theorem control_step (cursor : Cursor run source target) (result : Symbolic.Pair)
    (checked : Symbolic.step cursor.index cursor.row.out cursor.instruction cursor.next (Tables.interpret cursor.before) = some result) :
    GraphStep (BitVec.ofNat 64 run.base) run.a.imageBase cursor.row
        (Word.exec cursor.instruction source).machine (optionalState cursor.next target).machine ∨
      RootStep (run.target.machine.x 30) cursor.row cursor.instruction
        (Word.exec cursor.instruction source).machine (optionalState cursor.next target).machine := by
  rw [optionalState_machine]
  have metadata := metadata_row cursor.block cursor.certificate.metadata cursor.offset cursor.bound
  exact local_control (BitVec.ofNat 64 run.base) run.a.imageBase run.a.frames (run.target.machine.x 30)
    cursor.row cursor.targetRow cursor.nextDemand cursor.index cursor.block.context cursor.instruction cursor.next (Tables.interpret cursor.before) result
    source.machine target.machine
    ⟨(cursor.certificate.source cursor.offset cursor.bound).1,(cursor.certificate.source cursor.offset cursor.bound).2.1⟩
    (cursor.certificate.source cursor.offset cursor.bound).2.2 (cursor.certificate.targetRow cursor.offset cursor.bound).2.2 cursor.meaning
    cursor.indexBound cursor.machine.sourcePC cursor.machine.targetPC cursor.sourceShape cursor.targetShape metadata.1 metadata.2.1 metadata.2.2 cursor.forms
    (cursor.certificate.links cursor.offset cursor.bound).1 cursor.machine.reachable cursor.machine.sourceOrigins cursor.machine.targetOrigins checked

#print axioms values_step
#print axioms memory_step
#print axioms control_step
end Cursor
end SClean.Split.Memory.Cleanup
