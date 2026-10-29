import SClean.Split.Memory.Cleanup.Progress
import SClean.Split.Memory.Trace

/-!
[inferred] Induction follows the actual source instruction list and the
frozen zero/one-step projection. A host-return prefix cannot have another
located source instruction. The final conclusion observes all visible bytes
and ghosts, including untouched buffer tails.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — close the memory invariant over every admitted frozen Run.
-/
namespace SClean.Split.Memory.Cleanup
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Interpretation Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem prefix_at_host_ends (run : Run) (head tail : List Instr)
    (split : run.instructions = head++tail)
    (host : (Replay.stateAt run head).machine.pc = run.target.machine.x 30) : tail = [] := by
  cases tail with
  | nil => rfl
  | cons instruction rest =>
    have located := run.located
    rw [split,Word.located_append] at located
    obtain ⟨index,bound,_actual,pc⟩ := Source.source_instruction (Replay.stateAt run head) instruction located.2.1
    rw [Word.execute_entry] at pc
    change (Replay.stateAt run head).machine.pc = BitVec.ofNat 64 run.base+BitVec.ofNat 64 (4*index) at pc
    exact False.elim (Replay.host_not_code run index bound (host.symm.trans pc))

namespace Cursor
variable {run : Run} {target : FragmentV1Machine.State}

theorem source_instruction (head : List Instr) (instruction : Instr) (tail : List Instr)
    (cursor : Cursor run (Replay.stateAt run head) target)
    (split : run.instructions = head++instruction::tail) : instruction = cursor.instruction := by
  have located := run.located
  rw [split,Word.located_append] at located
  have actual := located_source (Replay.stateAt run head) instruction located.2.1
  have indexEq := Replay.prefix_index run head cursor.index cursor.indexBound cursor.machine.sourcePC
  rw [indexEq] at actual
  exact actual.2.trans cursor.sourceShape

theorem project_cons (head tail : List Instr) (cursor : Cursor run (Replay.stateAt run head) target) :
    Word.execute (project (cursor.instruction::tail) (Replay.stateAt run head)) target =
      Word.execute (project tail (Word.exec cursor.instruction (Replay.stateAt run head))) (optionalState cursor.next target) := by
  rw [project_cons_execute,Replay.prefix_index run head cursor.index cursor.indexBound cursor.machine.sourcePC]
  have shape : projectedAt cursor.index = cursor.next := by
    simpa only [projectedAt] using cursor.targetShape.symm
  rw [shape]
  cases cursor.next <;> rfl

end Cursor

theorem execute_memory (run : Run) (remaining : List Instr) (head : List Instr) (target : FragmentV1Machine.State)
    (split : run.instructions = head++remaining) (cursor : Cursor run (Replay.stateAt run head) target) :
    MachineMemory.EqualOn (MachineMemory.Visible run.a) (Word.execute remaining (Replay.stateAt run head))
      (Word.execute (project remaining (Replay.stateAt run head)) target) := by
  induction remaining generalizing head target with
  | nil => exact cursor.machine.memory
  | cons instruction rest ih =>
    have actual := cursor.source_instruction head instruction rest split
    subst instruction
    obtain ⟨result,after,checked,afterEq,ran⟩ := cursor.symbolic_step
    have memory := cursor.memory_step head rest split result checked
    rw [cursor.project_cons head rest]
    change MachineMemory.EqualOn (MachineMemory.Visible run.a)
      (Word.execute rest (Word.exec cursor.instruction (Replay.stateAt run head)))
      (Word.execute (project rest (Word.exec cursor.instruction (Replay.stateAt run head))) (optionalState cursor.next target))
    by_cases done : rest = []
    · subst rest
      exact memory.1
    · have nextSplit : run.instructions = (head++[cursor.instruction])++rest := by
        simpa only [List.append_assoc,List.singleton_append] using split
      have control := cursor.control_step result checked
      have graph := control.resolve_right (by
        intro root
        have host : (Replay.stateAt run (head++[cursor.instruction])).machine.pc = run.target.machine.x 30 := by
          rw [Replay.stateAt_snoc]
          exact root.2.2.1
        exact done (prefix_at_host_ends run (head++[cursor.instruction]) rest nextSplit host))
      obtain ⟨nextCursor⟩ := cursor.advance head rest split result after checked afterEq ran graph
      have ready : Cursor run (Replay.stateAt run (head++[cursor.instruction])) (optionalState cursor.next target) := by
        rw [Replay.stateAt_snoc]
        exact nextCursor
      have finished := ih (head++[cursor.instruction]) (optionalState cursor.next target) nextSplit ready
      rw [Replay.stateAt_snoc] at finished
      exact finished

theorem final_memory (run : Run) :
    MachineMemory.EqualOn (MachineMemory.Visible run.a) run.sourceFinal run.targetFinal := by
  obtain ⟨cursor⟩ := initial_cursor run
  exact execute_memory run run.instructions [] run.target rfl cursor

#print axioms execute_memory
#print axioms final_memory
end SClean.Split.Memory.Cleanup
