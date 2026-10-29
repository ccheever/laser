import SShape.Split.Memory.SourceTrace
import STune.Split.Memory.Path
import STune.Split.Memory.FiniteFacts

/-! [inferred] Recover the preceding memory invariant at an actual tuned
prefix, rather than assuming that a certificate describes the source run.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — transport actual read provenance across the already proved tuned projection.
-/
namespace SShape.Split.Memory.Precedent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
open STune.Split.Memory
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem projected_prefix (instructions : List Instr) (source : FragmentV1Machine.State)
    (head : List Instr) (instruction : Instr) (tail : List Instr)
    (split : STune.project instructions source = head++instruction::tail) :
    ∃ before current after,
      instructions = before++current::after ∧ STune.project before source = head ∧
      STune.Certificate.kept (STune.sourceIndex (Word.execute before source)) = true ∧
      STune.Certificate.target (STune.Certificate.point (STune.sourceIndex (Word.execute before source))) = instruction := by
  induction instructions generalizing source head with
  | nil =>
    have nonempty : head++instruction::tail ≠ [] := by simp
    exact False.elim (nonempty split.symm)
  | cons current rest ih =>
    cases retained : STune.Certificate.kept (STune.sourceIndex source) with
    | false =>
      simp only [STune.project,retained,Bool.false_eq_true,↓reduceIte] at split
      obtain ⟨before,next,after,shape,projected,kept,target⟩ := ih (Word.exec current source) head split
      refine ⟨current::before,next,after,by simp only [List.cons_append,shape],?_,kept,target⟩
      simpa only [STune.project,retained,Bool.false_eq_true,↓reduceIte] using projected
    | true =>
      simp only [STune.project,retained,↓reduceIte] at split
      cases head with
      | nil =>
        have same := List.cons.inj split
        exact ⟨[],current,rest,rfl,rfl,retained,same.1⟩
      | cons first head =>
        simp only [List.cons_append,List.cons.injEq] at split
        obtain ⟨before,next,after,shape,projected,kept,target⟩ := ih (Word.exec current source) head split.2
        refine ⟨current::before,next,after,by simp only [List.cons_append,shape],?_,kept,target⟩
        simp only [STune.project,retained,↓reduceIte,split.1,projected]

theorem cursor_prefix (run : STune.Run) (front remaining : List Instr)
    (split : run.instructions = front++remaining) (nonempty : remaining ≠ []) :
    Nonempty (STune.Split.Memory.Cursor run (STune.Split.Memory.Trace.stateAt run front)
      (Word.execute (STune.project front (STune.Reference.state run.a run.target)) run.target)) := by
  have advance (head todo suffix : List Instr) (target : FragmentV1Machine.State)
      (all : run.instructions = head++todo++suffix) (last : suffix ≠ [])
      (cursor : STune.Split.Memory.Cursor run (STune.Split.Memory.Trace.stateAt run head) target) :
      Nonempty (STune.Split.Memory.Cursor run (STune.Split.Memory.Trace.stateAt run (head++todo))
        (Word.execute (STune.project todo (STune.Split.Memory.Trace.stateAt run head)) target)) := by
    induction todo generalizing head target with
    | nil => simpa only [List.append_nil,STune.project,Word.execute] using (Nonempty.intro cursor)
    | cons word rest ih =>
      have following : rest++suffix ≠ [] := by
        intro empty
        exact last (List.append_eq_nil_iff.mp empty).2
      obtain ⟨next,tail,eq⟩ := List.exists_cons_of_ne_nil following
      have here : run.instructions = head++word::next::tail := by
        simpa only [List.append_assoc,List.cons_append,eq] using all
      have bound := cursor.bounds.2.2
      have actual := STune.Split.Memory.Trace.instruction run head word (next::tail) here _ bound cursor.machine.sourcePC
      subst word
      obtain ⟨after,result,one,advanced,forms,stable,leftForm,rightForms,symbolic,afterEq⟩ := cursor.symbolic
      have data := STune.Split.Memory.Semantic.data run head _ (next::tail) here _ bound target cursor.machine
        (STune.Split.Memory.ScalarReplay.interpret cursor.before) result forms stable symbolic cursor.meaning
      obtain ⟨nextIndex,nextBound,nextPC⟩ := STune.Split.Memory.Trace.next_code run head _ next tail here
      have control := STune.Split.Memory.Semantic.next run _ nextIndex bound nextBound _ target cursor.machine
        (STune.Split.Memory.ScalarReplay.interpret cursor.before) result forms leftForm rightForms symbolic cursor.meaning nextPC
      have meaning := STune.Split.Memory.Boundary.snapshot run.a.frames run.a.imageBase result _ _ data.2.2
      rw [←afterEq] at meaning
      obtain ⟨newCursor⟩ := cursor.advance STune.Split.Memory.Metadata.checked after advanced nextIndex nextBound nextPC
        control.1 control.2 data.1 data.2.1 meaning
      have ready : STune.Split.Memory.Cursor run
          (STune.Split.Memory.Trace.stateAt run (head++[STune.Certificate.source (cursor.block.start+cursor.offset)]))
          (STune.Split.Memory.nextState (STune.Certificate.selected (cursor.block.start+cursor.offset)) target) := by
        rw [STune.Split.Memory.Trace.snoc]
        exact newCursor
      have nextAll : run.instructions = (head++[STune.Certificate.source (cursor.block.start+cursor.offset)])++rest++suffix := by
        simpa only [List.append_assoc,List.singleton_append,List.cons_append,List.nil_append,eq] using here
      obtain ⟨finished⟩ := ih (head++[STune.Certificate.source (cursor.block.start+cursor.offset)]) _ nextAll ready
      rw [STune.Split.Memory.project_step run head _ rest target _ bound cursor.machine.sourcePC]
      have same : (head++[STune.Certificate.source (cursor.block.start+cursor.offset)])++rest =
          head++STune.Certificate.source (cursor.block.start+cursor.offset)::rest := by
        simp only [List.append_assoc,List.singleton_append]
      rw [same,STune.Split.Memory.Trace.snoc] at finished
      exact ⟨finished⟩
  obtain ⟨initial⟩ := STune.Split.Memory.initial_cursor STune.Split.Memory.Metadata.checked run
  simpa only [List.nil_append,STune.Split.Memory.Trace.stateAt,Word.execute] using
    advance [] front remaining run.target split nonempty initial

end SShape.Split.Memory.Precedent
