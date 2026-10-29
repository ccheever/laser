import STune.Split.Memory.Initial

/-!
[inferred] Induction follows the admitted clean instruction list and the
frozen zero/one-step projection, carrying full retained byte/ghost equality.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — derive output memory from the actual projected run.
-/
namespace STune.Split.Memory
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 Certificate
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem project_step (run : Run) (head : List Instr) (word : Instr) (rest : List Instr) (target : FragmentV1Machine.State)
    (index : Nat) (bound : index < 6027)
    (pc : (Trace.stateAt run head).machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*index)) :
    Word.execute (STune.project (word::rest) (Trace.stateAt run head)) target =
      Word.execute (STune.project rest (Word.exec word (Trace.stateAt run head)))
        (nextState (Certificate.selected index) target) := by
  rw [STune.project,Trace.index run head index bound pc]
  unfold Certificate.selected
  cases kept : Certificate.kept index <;> rfl

theorem execute_memory (all : AllChecked) (run : Run) (remaining head : List Instr) (target : FragmentV1Machine.State)
    (split : run.instructions = head++remaining) (cursor : Cursor run (Trace.stateAt run head) target) :
    Bytes.Related run.a (Word.execute remaining (Trace.stateAt run head))
      (Word.execute (STune.project remaining (Trace.stateAt run head)) target) := by
  induction remaining generalizing head target with
  | nil => exact cursor.machine.bytes
  | cons word rest ih =>
    have bound := cursor.bounds.2.2
    have actual := Trace.instruction run head word rest split _ bound cursor.machine.sourcePC
    subst word
    obtain ⟨after,result,one,advanced,forms,stable,leftForm,rightForms,symbolic,afterEq⟩ := cursor.symbolic
    have step := Semantic.data run head _ rest split _ bound target cursor.machine (ScalarReplay.interpret cursor.before) result
      forms stable symbolic cursor.meaning
    rw [project_step run head _ rest target _ bound cursor.machine.sourcePC]
    change Bytes.Related run.a (Word.execute rest (Word.exec _ (Trace.stateAt run head)))
      (Word.execute (STune.project rest (Word.exec _ (Trace.stateAt run head))) (nextState (Certificate.selected _) target))
    cases rest with
    | nil => exact step.1
    | cons next tail =>
      obtain ⟨nextIndex,nextBound,nextPC⟩ := Trace.next_code run head _ next tail split
      have control := Semantic.next run _ nextIndex bound nextBound _ target cursor.machine (ScalarReplay.interpret cursor.before) result
        forms leftForm rightForms symbolic cursor.meaning nextPC
      have newMeaning := Boundary.snapshot run.a.frames run.a.imageBase result _ _ step.2.2
      rw [←afterEq] at newMeaning
      obtain ⟨newCursor⟩ := cursor.advance all after advanced nextIndex nextBound nextPC control.1 control.2 step.1 step.2.1 newMeaning
      have nextSplit : run.instructions = (head++[Certificate.source (cursor.block.start+cursor.offset)])++next::tail := by
        simpa only [List.append_assoc,List.singleton_append] using split
      have ready : Cursor run (Trace.stateAt run (head++[Certificate.source (cursor.block.start+cursor.offset)]))
          (nextState (Certificate.selected (cursor.block.start+cursor.offset)) target) := by
        rw [Trace.snoc]
        exact newCursor
      have finished := ih (head++[Certificate.source (cursor.block.start+cursor.offset)]) _ nextSplit ready
      rw [Trace.snoc] at finished
      exact finished

theorem final_memory (all : AllChecked) (run : Run) : Bytes.Related run.a run.sourceFinal run.targetFinal := by
  obtain ⟨cursor⟩ := initial_cursor all run
  exact execute_memory all run run.instructions [] run.target rfl cursor

#print axioms final_memory
end STune.Split.Memory
