import SDscan.Split.Line.Prior.Mirror

/-! [inferred] Exact scalar prefix correspondence before the first preceding
scan substitution. Source safety alone is never used as byte provenance.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — compose actual common prefixes and recover their indirect footprints.
-/
namespace SDscan.Split.Line.Prior
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

def Path (run : Run 3) : List Instr → FragmentV1Machine.State → Prop
  | [],_ => True
  | instruction::rest,source => Common (sourceIndex run source) ∧ Path run rest (Word.exec instruction source)

theorem path_append (run : Run 3) (head tail : List Instr) (source : FragmentV1Machine.State) :
    Path run (head++tail) source ↔ Path run head source ∧ Path run tail (Word.execute head source) := by
  induction head generalizing source with
  | nil => simp only [List.nil_append,Word.execute,Path,true_and]
  | cons first rest ih => simp only [List.cons_append,Path,Word.execute,ih,and_assoc]

theorem paired_prefix (run : Run 3) (trace : SourceTrace run) (old : SShape.Run)
    (input : old.a = run.a) (entry : old.target = Baseline.scalar run)
    (head tail : List Instr) (source scalar : FragmentV1Machine.State)
    (history : History run trace (head++tail) source) (path : Path run head source)
    (related : Mirror run source scalar) (links : Links run source)
    (cursor : Empty.ScalarCursor old history.headCode scalar) :
    ∃ final, ∃ after : Empty.ScalarCursor old (history.headCode++head) final,
      Mirror run (Word.execute head source) final ∧ Links run (Word.execute head source) := by
  induction head generalizing source scalar with
  | nil =>
    refine ⟨scalar,?_,related,links⟩
    simpa only [List.append_nil] using cursor
  | cons first later ih =>
    obtain ⟨remaining,split⟩ := current run trace old entry first (later++tail) source scalar history path.1 related cursor
    have scope := store_scope run trace old input first (later++tail) source scalar history related cursor remaining split
    have nextLinks := links_step run trace first (later++tail) source history links
      (store_scope_links run first source history.facts.base scope)
    have nextRelated := step run trace old input first (later++tail) source scalar history path.1 related cursor remaining split
    obtain ⟨final,after,related,links⟩ := ih (Word.exec first source) (Word.exec first scalar)
      history.next path.2 nextRelated nextLinks (cursor.next first remaining split)
    refine ⟨final,?_,related,links⟩
    simpa only [History.next,History.after,List.append_assoc,List.singleton_append] using after

theorem at_prefix (run : Run 3) (trace : SourceTrace run) (old : SShape.Run)
    (input : old.a = run.a) (entry : old.target = Baseline.scalar run)
    (remaining : List Instr) (source : FragmentV1Machine.State) (history : History run trace remaining source)
    (path : Path run history.headCode (Reference.state 3 run.a run.target)) :
    ∃ scalar, ∃ cursor : Empty.ScalarCursor old history.headCode scalar,
      Mirror run source scalar ∧ Links run source := by
  let initial : History run trace (history.headCode++remaining) (Reference.state 3 run.a run.target) :=
    ⟨[],history.split,rfl⟩
  obtain ⟨final,after,related,links⟩ := paired_prefix run trace old input entry history.headCode remaining _ (Baseline.scalar run)
    initial path (initial_mirror run) (initial_links run) ⟨old.shaped,rfl,entry.symm⟩
  refine ⟨final,after,?_,?_⟩
  · simpa only [←history.atState] using related
  · simpa only [←history.atState] using links

theorem source_memory_of_path (run : Run 3) (trace : SourceTrace run)
    (path : Path run trace.code (Reference.state 3 run.a run.target)) : MemoryProvenance run trace := by
  obtain ⟨old,input,entry⟩ := Baseline.witness run
  have reachedPair (instruction : Instr) (rest : List Instr) (source : FragmentV1Machine.State)
      (history : History run trace (instruction::rest) source) :
      ∃ scalar, ∃ cursor : Empty.ScalarCursor old history.headCode scalar,
        Mirror run source scalar ∧ Common (sourceIndex run source) := by
    have pathAll := path
    rw [history.split,path_append] at pathAll
    obtain ⟨scalar,cursor,related,_links⟩ := at_prefix run trace old input entry (instruction::rest) source history pathAll.1
    have common := pathAll.2.1
    rw [←history.atState] at common
    exact ⟨scalar,cursor,related,common⟩
  constructor
  · intro instruction rest source history
    obtain ⟨scalar,cursor,related,common⟩ := reachedPair instruction rest source history
    obtain ⟨remaining,split⟩ := current run trace old entry instruction rest source scalar history common related cursor
    exact read_domain run trace old input instruction rest source scalar history common related cursor remaining split
  · intro instruction rest source history
    obtain ⟨scalar,cursor,related,common⟩ := reachedPair instruction rest source history
    obtain ⟨remaining,split⟩ := current run trace old entry instruction rest source scalar history common related cursor
    exact store_scope run trace old input instruction rest source scalar history related cursor remaining split

theorem completion_of_path (run : Run 3) (trace : SourceTrace run)
    (path : Path run trace.code (Reference.state 3 run.a run.target)) :
    MachineCompletion (after 3) run.a run.target run.observation :=
  completion_of_source_provenance run trace (memory_source_provenance run trace (source_memory_of_path run trace path))

#print axioms at_prefix
#print axioms completion_of_path
end SDscan.Split.Line.Prior
