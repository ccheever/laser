import STune.Split.Memory.SourceTrace

/-!
[inferred] A front of the clean projection has an actual preceding-layer
cursor. Erased instructions are traversed in that preceding trace, so loops
and calls need no inverse assumption about the shrinking coordinate map.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — recover concrete front provenance from the closed cleanup proof.
-/
namespace STune.Split.Memory.Precedent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open SClean.Split.Memory.Cleanup
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem projected_prefix (instructions : List Arm64.Instr) (source : FragmentV1Machine.State)
    (head : List Arm64.Instr) (instruction : Arm64.Instr) (tail : List Arm64.Instr)
    (split : SClean.Split.project instructions source = head++instruction::tail) :
    ∃ before current after,
      instructions = before++current::after ∧ SClean.Split.project before source = head ∧
      SClean.Position.kept (SClean.Split.sourceIndex (Word.execute before source)) = true ∧
      SClean.Position.target (SClean.Position.point (SClean.Split.sourceIndex (Word.execute before source))) = instruction := by
  induction instructions generalizing source head with
  | nil =>
    have nonempty : head++instruction::tail ≠ [] := by simp
    exact False.elim (nonempty split.symm)
  | cons current rest ih =>
    cases retained : SClean.Position.kept (SClean.Split.sourceIndex source) with
    | false =>
      simp only [SClean.Split.project,retained,Bool.false_eq_true,↓reduceIte] at split
      obtain ⟨before,next,after,shape,projected,kept,target⟩ := ih (Word.exec current source) head split
      refine ⟨current::before,next,after,by simp only [List.cons_append,shape],?_,kept,target⟩
      simpa only [SClean.Split.project,retained,Bool.false_eq_true,↓reduceIte] using projected
    | true =>
      simp only [SClean.Split.project,retained,↓reduceIte] at split
      cases head with
      | nil =>
        have same := List.cons.inj split
        exact ⟨[],current,rest,rfl,rfl,retained,same.1⟩
      | cons first head =>
        simp only [List.cons_append,List.cons.injEq] at split
        obtain ⟨before,next,after,shape,projected,kept,target⟩ := ih (Word.exec current source) head split.2
        refine ⟨current::before,next,after,by simp only [List.cons_append,shape],?_,kept,target⟩
        simp only [SClean.Split.project,retained,↓reduceIte,split.1,projected]

theorem cursor_prefix (run : SClean.Split.Run) (front remaining : List Arm64.Instr)
    (split : run.instructions = front++remaining) (nonempty : remaining ≠ []) :
    Nonempty (Cursor run (SClean.Split.Memory.Replay.stateAt run front)
      (Word.execute (SClean.Split.project front (SClean.ReferenceEntry.state run.a run.base run.target)) run.target)) := by
  have advance (head todo suffix : List Arm64.Instr) (target : FragmentV1Machine.State)
      (all : run.instructions = head++todo++suffix) (last : suffix ≠ [])
      (cursor : Cursor run (SClean.Split.Memory.Replay.stateAt run head) target) :
      Nonempty (Cursor run (SClean.Split.Memory.Replay.stateAt run (head++todo))
        (Word.execute (SClean.Split.project todo (SClean.Split.Memory.Replay.stateAt run head)) target)) := by
    induction todo generalizing head target with
    | nil => simpa only [List.append_nil,SClean.Split.project,Word.execute] using (Nonempty.intro cursor)
    | cons instruction rest ih =>
      have here : run.instructions = head++instruction::(rest++suffix) := by simpa only [List.append_assoc,List.cons_append] using all
      have actual := cursor.source_instruction head instruction (rest++suffix) here
      subst instruction
      obtain ⟨result,after,checked,afterEq,ran⟩ := cursor.symbolic_step
      have nextHead : run.instructions = (head++[cursor.instruction])++(rest++suffix) := by
        simpa only [List.append_assoc,List.singleton_append] using here
      have control := cursor.control_step result checked
      have graph := control.resolve_right (by
        intro root
        have host : (SClean.Split.Memory.Replay.stateAt run (head++[cursor.instruction])).machine.pc = run.target.machine.x 30 := by
          rw [SClean.Split.Memory.Replay.stateAt_snoc]
          exact root.2.2.1
        have empty := prefix_at_host_ends run (head++[cursor.instruction]) (rest++suffix) nextHead host
        have lengths := congrArg List.length empty
        simp only [List.length_append,List.length_nil] at lengths
        exact last (List.eq_nil_of_length_eq_zero (by omega)))
      obtain ⟨nextCursor⟩ := cursor.advance head (rest++suffix) here result after checked afterEq ran graph
      have ready : Cursor run (SClean.Split.Memory.Replay.stateAt run (head++[cursor.instruction]))
          (optionalState cursor.next target) := by
        rw [SClean.Split.Memory.Replay.stateAt_snoc]
        exact nextCursor
      have nextAll : run.instructions = (head++[cursor.instruction])++rest++suffix := by
        simpa only [List.append_assoc] using nextHead
      obtain ⟨finished⟩ := ih (head++[cursor.instruction]) (optionalState cursor.next target) nextAll ready
      rw [cursor.project_cons head rest]
      have same : (head++[cursor.instruction])++rest = head++cursor.instruction::rest := by simp only [List.append_assoc,List.singleton_append]
      rw [same] at finished
      simpa only [SClean.Split.Memory.Replay.stateAt_snoc] using (Nonempty.intro finished)
  obtain ⟨initial⟩ := initial_cursor run
  simpa only [List.nil_append,SClean.Split.Memory.Replay.stateAt,Word.execute] using
    advance [] front remaining run.target split nonempty initial

theorem cursor_at_clean_prefix (run : SClean.Split.Run) (head : List Arm64.Instr)
    (instruction : Arm64.Instr) (tail : List Arm64.Instr)
    (split : run.cleaned = head++instruction::tail) :
    ∃ before current after,
      run.instructions = before++current::after ∧
      SClean.Split.project before (SClean.ReferenceEntry.state run.a run.base run.target) = head ∧
      SClean.Position.kept (SClean.Split.sourceIndex (SClean.Split.Memory.Replay.stateAt run before)) = true ∧
      SClean.Position.target (SClean.Position.point (SClean.Split.sourceIndex (SClean.Split.Memory.Replay.stateAt run before))) = instruction ∧
      Nonempty (Cursor run (SClean.Split.Memory.Replay.stateAt run before) (Word.execute head run.target)) := by
  obtain ⟨before,current,after,sourceSplit,projected,kept,target⟩ :=
    projected_prefix run.instructions (SClean.ReferenceEntry.state run.a run.base run.target) head instruction tail split
  have cursor := cursor_prefix run before (current::after) sourceSplit (by simp)
  rw [projected] at cursor
  exact ⟨before,current,after,sourceSplit,projected,kept,target,cursor⟩

#print axioms projected_prefix
#print axioms cursor_prefix
end STune.Split.Memory.Precedent
