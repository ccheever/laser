import SDscan.Split.Line.Prior.ReachChecks

/-! [inferred] A closed whole-run alternative identifies the precise first
unbridged instruction, with a genuine scalar prefix and its real memory.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — expose the first remaining prefix obstacle instead of asserting an unproved whole row.
-/
namespace SDscan.Split.Line.Prior
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

theorem links_returns {run trace instruction rest source} (held : Links run source)
    (history : History run trace (instruction::rest) source) : ReturnsAt run instruction source.machine := by
  intro rn returned actual
  have position := history.position
  have register := source_return_register _ position.1 instruction position.2.1
  rw [actual] at register
  have same : rn = 30 := of_decide_eq_true register
  subst rn
  simpa +decide [State.readX] using held.register

theorem next_nonempty {run trace instruction rest source} (history : History run trace (instruction::rest) source)
    (nonempty : rest ≠ []) (returns : ReturnsAt run instruction source.machine) :
    sourceIndex run (Word.exec instruction source) < 4423 ∧
      sourceIndex run (Word.exec instruction source) ∈ successors demandData.calls (sourceIndex run source) instruction := by
  cases rest with
  | nil => contradiction
  | cons following later => exact ⟨history.next.position.1,actual_next history returns⟩

theorem paired_reached_prefix (run : Run 3) (trace : SourceTrace run) (old : SShape.Run)
    (input : old.a = run.a) (entry : old.target = Baseline.scalar run)
    (head : List Instr) (last : Instr) (tail : List Instr) (source scalar : FragmentV1Machine.State)
    (history : History run trace (head++last::tail) source) (path : Path run head source)
    (related : Mirror run source scalar) (links : Links run source)
    (cursor : Empty.ScalarCursor old history.headCode scalar) (marked : reached (sourceIndex run source) = true) :
    ∃ final, ∃ after : Empty.ScalarCursor old (history.headCode++head) final,
      Mirror run (Word.execute head source) final ∧ Links run (Word.execute head source) ∧
        reached (sourceIndex run (Word.execute head source)) = true := by
  induction head generalizing source scalar with
  | nil =>
    refine ⟨scalar,?_,related,links,marked⟩
    simpa only [List.append_nil] using cursor
  | cons first later ih =>
    have position := history.position
    obtain ⟨remaining,split⟩ := current run trace old entry first (later++last::tail) source scalar history path.1 related cursor
    have scope := store_scope run trace old input first (later++last::tail) source scalar history related cursor remaining split
    have nextLinks := links_step run trace first (later++last::tail) source history links
      (store_scope_links run first source history.facts.base scope)
    have nextRelated := step run trace old input first (later++last::tail) source scalar history path.1 related cursor remaining split
    have nonempty : later++last::tail ≠ [] := by intro impossible; have := (List.append_eq_nil_iff.mp impossible).2; contradiction
    have edge := next_nonempty history nonempty (links_returns links history)
    have nextMarked := reached_next _ position.1 marked path.1 first position.2.1 _ edge.1 edge.2
    obtain ⟨final,after,related,links,marked⟩ := ih (Word.exec first source) (Word.exec first scalar)
      history.next path.2 nextRelated nextLinks (cursor.next first remaining split) nextMarked
    refine ⟨final,?_,related,links,marked⟩
    simpa only [History.next,History.after,List.append_assoc,List.singleton_append] using after

theorem split_path (run : Run 3) (code : List Instr) (source : FragmentV1Machine.State) :
    Path run code source ∨ ∃ head instruction rest,
      code = head++instruction::rest ∧ Path run head source ∧
        ¬Common (sourceIndex run (Word.execute head source)) := by
  induction code generalizing source with
  | nil => exact Or.inl trivial
  | cons first tail ih =>
    by_cases good : Common (sourceIndex run source)
    · rcases ih (Word.exec first source) with all | ⟨head,instruction,rest,split,path,bad⟩
      · exact Or.inl ⟨good,all⟩
      · exact Or.inr ⟨first::head,instruction,rest,by simpa only [List.cons_append,split],⟨good,path⟩,bad⟩
    · exact Or.inr ⟨[],first,tail,rfl,trivial,good⟩

def Obstruction (run : Run 3) (trace : SourceTrace run) : Prop :=
  ∃ instruction rest source, ∃ history : History run trace (instruction::rest) source,
    sourceIndex run source ∈ [1832,3361,3669] ∧
    Path run history.headCode (Reference.state 3 run.a run.target) ∧
    ∃ old : SShape.Run, old.a = run.a ∧ old.target = Baseline.scalar run ∧
      ∃ scalar, ∃ cursor : Empty.ScalarCursor old history.headCode scalar,
        Mirror run source scalar ∧ Links run source

theorem completion_or_obstruction (run : Run 3) (trace : SourceTrace run) :
    MachineCompletion (after 3) run.a run.target run.observation ∨ Obstruction run trace := by
  rcases split_path run trace.code (Reference.state 3 run.a run.target) with path | ⟨head,instruction,rest,split,path,bad⟩
  · exact Or.inl (completion_of_path run trace path)
  · obtain ⟨old,input,entry⟩ := Baseline.witness run
    let source := Word.execute head (Reference.state 3 run.a run.target)
    let history : History run trace (instruction::rest) source := ⟨head,split,rfl⟩
    let initial : History run trace (head++instruction::rest) (Reference.state 3 run.a run.target) := ⟨[],split,rfl⟩
    have marked : reached (sourceIndex run (Reference.state 3 run.a run.target)) = true := by rw [initial_index]; exact initial_reached
    obtain ⟨scalar,cursor,related,links,marked⟩ := paired_reached_prefix run trace old input entry head instruction rest _ (Baseline.scalar run)
      initial path (initial_mirror run) (initial_links run) ⟨old.shaped,rfl,entry.symm⟩ marked
    have index := first_bad _ history.position.1 marked bad instruction history.position.2.1
    exact Or.inr ⟨instruction,rest,source,history,index,path,old,input,entry,scalar,cursor,related,links⟩

#print axioms completion_or_obstruction
end SDscan.Split.Line.Prior
