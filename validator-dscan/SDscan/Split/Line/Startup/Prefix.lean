import SDscan.Split.Line.Startup.Reach
import SDscan.Split.Line.Startup.Local

/-! [inferred] Replay the actual startup prefix and the first vector LF scan
for every nonempty admitted run, without a global provenance premise.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — construct the target prefix from its actual source history.
-/
namespace SDscan.Split.Line.Startup
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

theorem read_domain (run : Run 3) (trace : SourceTrace run) (instruction : Instr) (rest : List Instr)
    (source : FragmentV1Machine.State) (history : History run trace (instruction::rest) source)
    (bound : sourceIndex run source < 76) : ReadDomain run instruction source.machine := by
  intro size rt rn mode actual
  have current := history.position
  have cert := List.all_eq_true.mp reads_checked _ (List.mem_range.mpr bound)
  simp only [readCheck,current.2.1,actual] at cert
  have baseReg : rn = 6 := of_decide_eq_true cert
  subst rn
  exact frame_read_domain run source history.facts.base size rt mode
    (by rw [←actual]; exact source_frame_class _ current.1 instruction current.2.1)

def PrefixExecution (run : Run 3) (code : List Instr) (source target : FragmentV1Machine.State) : Prop :=
  Word.Decodes code target ∧ Word.Safe code target ∧ Word.InCode (after 3).toArtifact code target ∧
    (∀ instruction ∈ code, ReservedInstruction instruction) ∧
    Boundary run (sourceIndex run (Word.execute code source)) (Word.execute code source) (Word.execute code target)

theorem replay_head (run : Run 3) (trace : SourceTrace run) (remaining : List Instr)
    (source target : FragmentV1Machine.State) (history : History run trace remaining source)
    (related : Boundary run (sourceIndex run source) source target) :
    ∀ headCode instruction rest, remaining = headCode++instruction::rest → Window run headCode source →
      PrefixExecution run headCode source target := by
  induction remaining generalizing source target with
  | nil =>
    intro headCode instruction rest split
    cases headCode <;> simp at split
  | cons first tail ih =>
    intro headCode instruction rest split window
    cases headCode with
    | nil => exact ⟨trivial,trivial,trivial,(by intro i member; cases member),related⟩
    | cons actual later =>
      have equal := List.cons.inj split
      have firstSame := equal.1
      subst actual
      have tailSplit := equal.2
      cases tail with
      | nil => cases later <;> simp at tailSplit
      | cons following others =>
        have bound := window.active
        have current := history.position
        have edge := actual_next history (returns_at run _ bound first current.2.1 source.machine)
        obtain ⟨decoded,safe,inCode,reserved,after⟩ := SDscan.Split.Line.boundary_step run trace first (following::others)
          _ _ current.1 current.2.1 (by omega) edge source target history related current.2.2
          (read_domain run trace first (following::others) source history bound)
        obtain ⟨decodedTail,safeTail,inCodeTail,reservedTail,final⟩ :=
          ih (Word.exec first source) (Word.exec first target) history.next after later instruction rest tailSplit window.tail
        refine ⟨?_,?_,?_,?_,final⟩
        · exact ⟨decoded.1,decodedTail⟩
        · exact ⟨safe.1,safeTail⟩
        · exact ⟨inCode.1,inCodeTail⟩
        · intro i member
          rcases List.mem_cons.mp member with rfl | member
          · exact reserved
          · exact reservedTail i member

theorem first_entry (run : Run 3) (trace : SourceTrace run) (positive : 0 < run.a.n) :
    ∃ instruction rest source, ∃ history : History run trace (instruction::rest) source,
      sourceIndex run source = 76 ∧ Window run history.headCode (Reference.state 3 run.a run.target) ∧
      PrefixExecution run history.headCode (Reference.state 3 run.a run.target) run.target := by
  obtain ⟨instruction,rest,source,history,position,window⟩ := reached run trace positive
  refine ⟨instruction,rest,source,history,position,window,?_⟩
  exact replay_head run trace trace.code _ run.target (initial_history run trace)
    (by rw [initial_index]; exact initial_boundary run) history.headCode instruction rest history.split window

theorem first_line (run : Run 3) (trace : SourceTrace run) (positive : 0 < run.a.n) :
    ∃ oldCode newCode rest final,
      trace.code = oldCode++rest ∧ oldCode ≠ [] ∧
      Word.Decodes newCode run.target ∧ final = Word.execute newCode run.target ∧
      Word.Safe newCode run.target ∧ Word.InCode (after 3).toArtifact newCode run.target ∧
      (∀ instruction ∈ newCode, ReservedInstruction instruction) ∧
      (Word.execute oldCode (Reference.state 3 run.a run.target)).machine.pc = run.a.imageBase+336 ∧
      Boundary run 84 (Word.execute oldCode (Reference.state 3 run.a run.target)) final := by
  obtain ⟨instruction,remaining,source,history,position,window,decodedHead,safeHead,inCodeHead,reservedHead,related⟩ :=
    first_entry run trace positive
  rw [←history.atState,position] at related
  obtain ⟨oldCode,newCode,rest,final,split,nonempty,decoded,finalEq,safe,inCode,reserved,sourcePC,after⟩ :=
    boundary_line run trace instruction remaining source _ history related position window
  refine ⟨history.headCode++oldCode,history.headCode++newCode,rest,final,?_,?_,?_,?_,?_,?_,?_,?_,?_⟩
  · exact history.split.trans ((congrArg (fun code => history.headCode++code) split).trans (List.append_assoc ..).symm)
  · intro empty
    exact nonempty (List.append_eq_nil_iff.mp empty).2
  · exact (Word.decodes_append ..).mpr ⟨decodedHead,decoded⟩
  · simpa only [Word.execute_append] using finalEq
  · exact (Word.safe_append ..).mpr ⟨safeHead,safe⟩
  · exact (Word.inCode_append ..).mpr ⟨inCodeHead,inCode⟩
  · intro i member
    rcases List.mem_append.mp member with earlier | later
    · exact reservedHead i earlier
    · exact reserved i later
  · simpa only [Word.execute_append,←history.atState] using sourcePC
  · simpa only [Word.execute_append,←history.atState] using after

#print axioms first_entry
#print axioms first_line
end SDscan.Split.Line.Startup
