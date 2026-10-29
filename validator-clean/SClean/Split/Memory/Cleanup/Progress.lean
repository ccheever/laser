import SClean.Split.Memory.Cleanup.Internal
import SClean.Split.Memory.Cleanup.Enter
import SClean.Split.Memory.Cleanup.MachineNext

/-!
[inferred] A continuing graph edge either advances the current checked
symbolic prefix or starts a checked successor block. The restart compares
only the successor's demanded boundary values.
-- @ref LLP 0002.003#34-producers — compose actual memory cursors across the frozen block graph.
-/
namespace SClean.Split.Memory.Cleanup
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Interpretation Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

namespace Cursor
variable {run : Run} {target : FragmentV1Machine.State}

theorem advance (head tail : List Instr) (cursor : Cursor run (Replay.stateAt run head) target)
    (split : run.instructions = head++cursor.instruction::tail) (result : Symbolic.Pair) (after : Tables.State)
    (checked : Symbolic.step cursor.index cursor.row.out cursor.instruction cursor.next (Tables.interpret cursor.before) = some result)
    (afterEq : after = Tables.reify (Tables.keys cursor.block) result)
    (ran : tablePrefix cursor.block (cursor.offset+1) = some after)
    (graph : GraphStep (BitVec.ofNat 64 run.base) run.a.imageBase cursor.row
      (Word.exec cursor.instruction (Replay.stateAt run head)).machine (optionalState cursor.next target).machine) :
    Nonempty (Cursor run (Word.exec cursor.instruction (Replay.stateAt run head)) (optionalState cursor.next target)) := by
  obtain ⟨successor,member,pcs⟩ := graph
  have values := cursor.values_step head tail split result checked
  have meaning := cursor.reify_after result after afterEq values
  have memory := cursor.memory_step head tail split result checked
  have machine := cursor.machine_next head tail split result checked successor member pcs memory
  have demand := DemandSound.valid cursor.row cursor.instruction (cursor.certificate.source cursor.offset cursor.bound).2.2
  by_cases more : cursor.offset+1 < cursor.block.source.size
  · have unique := cursor.internal_successors more
    have successorEq : successor = (cursor.block.context,cursor.index+1) := by
      rw [unique] at member
      exact List.mem_singleton.mp member
    subst successor
    have position : cursor.block.start+(cursor.offset+1) = cursor.index+1 := by dsimp only [index]; omega
    have nextMeaning : Meaning run.a.frames (sourcePool run.base) (targetPool run.a)
        (Demand.rowAt cursor.block.context (cursor.block.start+(cursor.offset+1))).live
        (cursor.rows[cursor.offset+1]?.getD default).live (Tables.interpret after)
        (Word.exec cursor.instruction (Replay.stateAt run head)).machine (optionalState cursor.next target).machine := by
      apply meaning_restrict _ _ _ cursor.row.out cursor.targetRow.out _ _ _ _ _ meaning
      · intro q needed
        apply (demand.edges (cursor.block.context,cursor.index+1) member).2 q
        rw [←position]
        exact needed
      · intro q needed
        rw [cursor.targetOut]
        change q ∈ (if cursor.offset+1 < cursor.block.source.size then
          (cursor.rows[cursor.offset+1]?.getD default).live else cursor.block.out)
        rw [if_pos more]
        exact needed
    refine ⟨⟨cursor.number,cursor.block,cursor.rows,cursor.certificate,cursor.offset+1,more,after,ran,?_,nextMeaning⟩⟩
    rw [position]
    exact machine
  · have last : cursor.offset+1 = cursor.block.source.size := by have := cursor.bound; omega
    have starts := cursor.certificate.flow.edges successor (by
      rw [←cursor.final_index last]
      exact member)
    have equal := cursor.output_equal after last ran meaning
    apply enter run successor.1 successor.2 _ _ machine ?_ starts
    intro q needed _allowed
    apply equal q
    have carried := (demand.edges successor member).2 q needed
    rw [cursor.final_sourceOut last] at carried
    exact carried

#print axioms advance
end Cursor
end SClean.Split.Memory.Cleanup
