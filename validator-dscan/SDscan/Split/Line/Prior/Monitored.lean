import SDscan.Split.Line.Prior.First

-- @ref LLP 0002.003#34-producers — recover every root LF caller before a preceding scan substitution, including repeated root visits.
namespace SDscan.Split.Line.Prior
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

theorem next_pc_nonempty {run trace instruction rest source}
    (history : History run trace (instruction::rest) source) (nonempty : rest ≠ []) :
    (Word.exec instruction source).machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*sourceIndex run (Word.exec instruction source)) := by
  cases rest with
  | nil => contradiction
  | cons following later => exact history.next.position.2.2

theorem monitored_prefix (run : Run 3) (trace : SourceTrace run) (old : SShape.Run)
    (input : old.a = run.a) (entry : old.target = Baseline.scalar run)
    (head : List Instr) (last : Instr) (tail : List Instr) (source scalar : FragmentV1Machine.State)
    (history : History run trace (head++last::tail) source) (path : Path run head source)
    (related : Mirror run source scalar) (links : Links run source)
    (oldCursor : Empty.ScalarCursor old history.headCode scalar)
    (roots : RootHolds run.a (rootRow (sourceIndex run source)) source.machine)
    (cursor : CursorPhi (sourceIndex run source) source.machine) :
    let final := Word.execute head source
    RootHolds run.a (rootRow (sourceIndex run final)) final.machine ∧ CursorPhi (sourceIndex run final) final.machine := by
  induction head generalizing source scalar with
  | nil => exact ⟨roots,cursor⟩
  | cons first later ih =>
    have position := history.position
    obtain ⟨remaining,split⟩ := current run trace old entry first (later++last::tail) source scalar history path.1 related oldCursor
    have scope := store_scope run trace old input first (later++last::tail) source scalar history related oldCursor remaining split
    have nextLinks := links_step run trace first (later++last::tail) source history links
      (store_scope_links run first source history.facts.base scope)
    have nextRelated := step run trace old input first (later++last::tail) source scalar history path.1 related oldCursor remaining split
    have nonempty : later++last::tail ≠ [] := by intro impossible; have := (List.append_eq_nil_iff.mp impossible).2; contradiction
    have edge := (next_nonempty history nonempty (links_returns links history)).2
    have eligible := (source_context _ position.1 first position.2.1).1
    have nextRoots : RootHolds run.a (rootRow (sourceIndex run (Word.exec first source))) (Word.exec first source).machine := by
      apply root_step_checked run.a _ _ position.1 first position.2.1 edge source.machine _ roots
      exact ⟨effects_frame first eligible source.machine,
        store_scope_homes run first source history.facts.base (source_link_class _ position.1 first position.2.1) scope,
        root_assignment run.a source.machine history.facts.base first⟩
    have nextCursor := cursor_step _ _ position.1 first position.2.1 edge run.a.imageBase source.machine
      position.2.2 (next_pc_nonempty history nonempty) cursor
    exact ih (Word.exec first source) (Word.exec first scalar) history.next path.2 nextRelated nextLinks
      (oldCursor.next first remaining split) nextRoots nextCursor

theorem source_line_contract (run : Run 3) (trace : SourceTrace run)
    (instruction : Instr) (rest : List Instr) (source : FragmentV1Machine.State)
    (history : History run trace (instruction::rest) source) (position : sourceIndex run source = 76)
    (path : Path run history.headCode (Reference.state 3 run.a run.target)) :
    descriptor source.machine = run.a.source ∧ source.machine.x 9 = BitVec.ofNat 64 run.a.n ∧
      (source.machine.x 13).toNat ≤ run.a.n := by
  obtain ⟨old,input,entry⟩ := Baseline.witness run
  have start := initial_index run
  have roots : RootHolds run.a (rootRow (sourceIndex run (Reference.state 3 run.a run.target)))
      (Reference.state 3 run.a run.target).machine := by rw [start,root_entry_masks]; exact root_initial_holds run
  have cursor : CursorPhi (sourceIndex run (Reference.state 3 run.a run.target))
      (Reference.state 3 run.a run.target).machine := by rw [start]; trivial
  let initial : History run trace (history.headCode++instruction::rest) (Reference.state 3 run.a run.target) := ⟨[],history.split,rfl⟩
  have monitored := monitored_prefix run trace old input entry history.headCode instruction rest _ (Baseline.scalar run)
    initial path (initial_mirror run) (initial_links run) ⟨old.shaped,rfl,entry.symm⟩ roots cursor
  rw [←history.atState] at monitored
  dsimp only at monitored
  rw [position] at monitored
  have values := root_line_values run.a source.machine monitored.1
  have length : run.a.n < 2^64 := by have bound : run.a.n ≤ 16777214 := run.contract.1; omega
  have inside := monitored.2
  change (source.machine.x 13).toNat ≤ (source.machine.x 9).toNat at inside
  rw [values.1,BitVec.toNat_ofNat,Nat.mod_eq_of_lt length] at inside
  refine ⟨?_,values.1,inside⟩
  unfold descriptor
  rw [history.facts.base]
  exact values.2.2

theorem boundary_line (run : Run 3) (trace : SourceTrace run)
    (instruction : Instr) (remaining : List Instr) (source target : FragmentV1Machine.State)
    (history : History run trace (instruction::remaining) source)
    (related : Boundary run 76 source target) (position : sourceIndex run source = 76)
    (path : Path run history.headCode (Reference.state 3 run.a run.target)) :
    ∃ oldCode newCode rest final,
      instruction::remaining = oldCode++rest ∧ oldCode ≠ [] ∧
      Word.Decodes newCode target ∧ final = Word.execute newCode target ∧
      Word.Safe newCode target ∧ Word.InCode (after 3).toArtifact newCode target ∧
      (∀ instruction ∈ newCode, ReservedInstruction instruction) ∧
      (Word.execute oldCode source).machine.pc = run.a.imageBase+336 ∧
      Boundary run 84 (Word.execute oldCode source) final :=
  boundary_line_of_contract run trace instruction remaining source target history related position
    (source_line_contract run trace instruction remaining source history position path)

#print axioms source_line_contract
#print axioms boundary_line
end SDscan.Split.Line.Prior
