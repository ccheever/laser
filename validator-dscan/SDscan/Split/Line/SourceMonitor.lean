import SDscan.Split.Line.SourceFacts
import SDscan.Split.Line.CursorAdvance

/-! [inferred] Once source provenance is supplied, the caller contract at
entry 76 follows from actual prefixes and the checked finite monitors.
-- @ref LLP 0002.003#34-producers — recover the root descriptor, length and cursor rather than postulating them in Run.
-/
namespace SDscan.Split.Line
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

theorem monitored_tail (run : Run 3) (trace : SourceTrace run) (provenance : StructuralProvenance run trace)
    (remaining : List Instr) (source : FragmentV1Machine.State) (history : History run trace remaining source)
    (roots : RootHolds run.a (rootRow (sourceIndex run source)) source.machine)
    (cursor : CursorPhi (sourceIndex run source) source.machine) :
    ∀ headCode instruction rest, remaining = headCode++instruction::rest →
      let state := Word.execute headCode source
      RootHolds run.a (rootRow (sourceIndex run state)) state.machine ∧
        CursorPhi (sourceIndex run state) state.machine := by
  induction remaining generalizing source with
  | nil =>
    intro headCode instruction rest split
    cases headCode <;> simp at split
  | cons first tail ih =>
    intro headCode instruction rest split
    cases headCode with
    | nil => exact ⟨roots,cursor⟩
    | cons actual later =>
      have equal := List.cons.inj split
      have firstSame := equal.1
      subst actual
      have tailSplit := equal.2
      cases tail with
      | nil => cases later <;> simp at tailSplit
      | cons following others =>
        have edge := actual_next history (provenance.returns first following others source history)
        have nextRoots := source_root_step run trace provenance first (following::others) source history _ edge roots
        have atCurrent := history.position
        have atNext := history.next.position
        have nextCursor := cursor_step _ _ atCurrent.1 first atCurrent.2.1 edge run.a.imageBase source.machine
          atCurrent.2.2 atNext.2.2 cursor
        exact ih (Word.exec first source) history.next nextRoots nextCursor later instruction rest tailSplit

theorem source_monitored (run : Run 3) (trace : SourceTrace run) (provenance : StructuralProvenance run trace)
    (headCode : List Instr) (instruction : Instr) (rest : List Instr)
    (split : trace.code = headCode++instruction::rest) :
    let state := Word.execute headCode (Reference.state 3 run.a run.target)
    RootHolds run.a (rootRow (sourceIndex run state)) state.machine ∧
      CursorPhi (sourceIndex run state) state.machine := by
  have pc := (Reference.artifact 3 run.a run.target run.entry).pc
  change (Reference.state 3 run.a run.target).machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*0) at pc
  have position := source_index_pc run _ 0 (by decide) pc
  have roots : RootHolds run.a (rootRow (sourceIndex run (Reference.state 3 run.a run.target)))
      (Reference.state 3 run.a run.target).machine := by
    rw [position,root_entry_masks]
    exact root_initial_holds run
  have cursor : CursorPhi (sourceIndex run (Reference.state 3 run.a run.target))
      (Reference.state 3 run.a run.target).machine := by rw [position]; trivial
  exact monitored_tail run trace provenance trace.code _ (initial_history run trace) roots cursor headCode instruction rest split

theorem source_line_contract (run : Run 3) (trace : SourceTrace run) (provenance : StructuralProvenance run trace)
    (instruction : Instr) (rest : List Instr) (source : FragmentV1Machine.State)
    (history : History run trace (instruction::rest) source) (position : sourceIndex run source = 76) :
    descriptor source.machine = run.a.source ∧ source.machine.x 9 = BitVec.ofNat 64 run.a.n ∧
      (source.machine.x 13).toNat ≤ run.a.n := by
  have monitored := source_monitored run trace provenance history.headCode instruction rest history.split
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

#print axioms source_monitored
#print axioms source_line_contract
end SDscan.Split.Line
