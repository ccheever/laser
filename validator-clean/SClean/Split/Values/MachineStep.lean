import SClean.Split.Values.MemoryStep
import SClean.Split.Values.OriginStep

/-!
[inferred] The local ingredients assemble the next machine invariant on a
selected source graph edge. This module does not state another lane's row.
-- @ref LLP 0002.003#34-producers — combine actual row facts for the values induction.
-/
namespace SClean.Split.Values
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Position.source Position.target Position.point Position.kept

theorem machine_step (run : Run) (source target : FragmentV1Machine.State) (context index : Nat)
    (pair : MachinePair run context index source target) (row : Demand.Row) (instruction : Arm64.Instr) (next : Option Arm64.Instr)
    (bound : index < 8985) (sourceShape : Position.source index = instruction)
    (targetShape : next = if Position.kept index then some (Position.target (Position.point index)) else none)
    (memory : MemoryAfter run (Word.exec instruction source) (optionalExec next target))
    (origins : NextOrigins run row (Arm64.exec instruction source.machine) (JointInterpretation.optional next target.machine))
    (successor : Nat × Nat) (member : successor ∈ row.successors)
    (sourcePC : (Arm64.exec instruction source.machine).pc = BitVec.ofNat 64 run.base+BitVec.ofNat 64 (4*successor.2))
    (targetPC : (JointInterpretation.optional next target.machine).pc = run.a.imageBase+BitVec.ofNat 64 (4*Position.point successor.2)) :
    MachinePair run successor.1 successor.2 (Word.exec instruction source) (optionalExec next target) := by
  have left := ReservedRows.source index bound source.machine
  rw [sourceShape] at left
  have right : (optionalExec next target).machine.sp = target.machine.sp ∧
      (optionalExec next target).machine.x 6 = target.machine.x 6 := by
    rw [targetShape]
    cases retained : Position.kept index with
    | false => exact ⟨rfl,rfl⟩
    | true =>
      have frame := ReservedRows.target (Position.point index) (position_target_bound index bound retained) target.machine
      exact ⟨frame.1,frame.2.1⟩
  have after := origins successor member
  refine ⟨pair.sourceEntry,?_,sourcePC,?_,left.2.1.trans pair.sourceBase,right.2.trans pair.targetBase,
    left.1.trans (pair.stack.trans right.1.symm),memory.1,memory.2,after.1,after.2.1,?_⟩
  · cases next <;> exact pair.targetEntry
  · simpa only [optional_machine] using targetPC
  · simpa only [optional_machine,rightOrigin] using after.2.2

#print axioms machine_step
end SClean.Split.Values
