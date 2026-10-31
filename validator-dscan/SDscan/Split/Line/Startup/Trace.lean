import SDscan.Split.Line.Startup.Homes
import SDscan.Split.Line.SourceMonitor

/-! [inferred] A source prefix confined to the initial root block has the
real descriptor and length at word 76. This conclusion uses no whole-program
read or store provenance premise.
-- @ref LLP 0002.003#34-producers — recover the first actual line caller from entry execution.
-/
namespace SDscan.Split.Line.Startup
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

def Window (run : Run 3) (code : List Instr) (source : FragmentV1Machine.State) : Prop :=
  ∀ front suffix, code = front++suffix →
    let i := sourceIndex run (Word.execute front source)
    i ≤ 76 ∧ (suffix ≠ [] → i < 76)

theorem Window.current {run code source} (window : Window run code source) : sourceIndex run source ≤ 76 :=
  (window [] code rfl).1

theorem Window.active {run instruction rest source} (window : Window run (instruction::rest) source) :
    sourceIndex run source < 76 := (window [] (instruction::rest) rfl).2 (by simp)

theorem Window.tail {run instruction rest source} (window : Window run (instruction::rest) source) :
    Window run rest (Word.exec instruction source) := by
  intro front suffix split
  have all : instruction::rest = (instruction::front)++suffix := by simp only [List.cons_append,split]
  exact window (instruction::front) suffix all

def noReturn (i : Nat) : Bool := match codeAt i with | some (.branchReg ..) => false | _ => true
theorem no_return_checked : (List.range 76).all noReturn = true := by decide +kernel

theorem returns_at (run : Run 3) (i : Nat) (bound : i < 76) (instruction : Instr)
    (actual : codeAt i = some instruction) (s : Arm64.State) : ReturnsAt run instruction s := by
  intro rn returned equal
  have cert := List.all_eq_true.mp no_return_checked i (List.mem_range.mpr bound)
  rw [equal] at actual
  simp only [noReturn,actual] at cert
  contradiction

theorem scratch_step (run : Run 3) (trace : SourceTrace run) (instruction : Instr) (rest : List Instr)
    (source : FragmentV1Machine.State) (history : History run trace (instruction::rest) source)
    (bound : sourceIndex run source < 76) (j : Nat) (edge : j ∈ next (sourceIndex run source) instruction)
    (held : Holds run.a (row (sourceIndex run source)) source.machine) :
    Holds run.a (row j) (Word.exec instruction source).machine := by
  have current := history.position
  have eligible := (source_context _ current.1 instruction current.2.1).1
  apply step_checked run.a _ j bound instruction current.2.1 edge source.machine _ held
  exact ⟨effects_frame instruction eligible source.machine,framed_homes run trace instruction rest source history bound held,
    assignment run.a _ source.machine history.facts.base held instruction⟩

theorem root_step (run : Run 3) (trace : SourceTrace run) (instruction : Instr) (rest : List Instr)
    (source : FragmentV1Machine.State) (history : History run trace (instruction::rest) source)
    (bound : sourceIndex run source < 76) (j : Nat)
    (edge : j ∈ successors demandData.calls (sourceIndex run source) instruction)
    (scratch : Holds run.a (row (sourceIndex run source)) source.machine)
    (roots : RootHolds run.a (rootRow (sourceIndex run source)) source.machine) :
    RootHolds run.a (rootRow j) (Word.exec instruction source).machine := by
  have current := history.position
  have eligible := (source_context _ current.1 instruction current.2.1).1
  apply root_step_checked run.a _ j current.1 instruction current.2.1 edge source.machine _ roots
  exact ⟨effects_frame instruction eligible source.machine,
    store_scope_homes run instruction source history.facts.base (source_link_class _ current.1 instruction current.2.1)
      (root_store_scope run trace instruction rest source history bound scratch),
    root_assignment run.a source.machine history.facts.base instruction⟩

theorem monitored_tail (run : Run 3) (trace : SourceTrace run) (remaining : List Instr)
    (source : FragmentV1Machine.State) (history : History run trace remaining source)
    (scratch : Holds run.a (row (sourceIndex run source)) source.machine)
    (roots : RootHolds run.a (rootRow (sourceIndex run source)) source.machine)
    (cursor : CursorPhi (sourceIndex run source) source.machine) :
    ∀ headCode instruction rest, remaining = headCode++instruction::rest → Window run headCode source →
      let state := Word.execute headCode source
      Holds run.a (row (sourceIndex run state)) state.machine ∧
        RootHolds run.a (rootRow (sourceIndex run state)) state.machine ∧ CursorPhi (sourceIndex run state) state.machine := by
  induction remaining generalizing source with
  | nil =>
    intro headCode instruction rest split
    cases headCode <;> simp at split
  | cons first tail ih =>
    intro headCode instruction rest split window
    cases headCode with
    | nil => exact ⟨scratch,roots,cursor⟩
    | cons actual later =>
      have equal := List.cons.inj split
      have firstSame := equal.1
      subst actual
      have tailSplit := equal.2
      cases tail with
      | nil => cases later <;> simp at tailSplit
      | cons following others =>
        have bound := window.active
        have edge := actual_next history (returns_at run _ bound first history.position.2.1 source.machine)
        have windowTail := window.tail
        have jBound := windowTail.current
        have checkedEdge : sourceIndex run (Word.exec first source) ∈ next (sourceIndex run source) first := by
          simp only [next,List.mem_filter,decide_eq_true_eq]
          exact ⟨edge,jBound⟩
        have nextScratch := scratch_step run trace first (following::others) source history bound _ checkedEdge scratch
        have nextRoots := root_step run trace first (following::others) source history bound _ edge scratch roots
        have atCurrent := history.position
        have atNext := history.next.position
        have nextCursor := cursor_step _ _ atCurrent.1 first atCurrent.2.1 edge run.a.imageBase source.machine
          atCurrent.2.2 atNext.2.2 cursor
        exact ih (Word.exec first source) history.next nextScratch nextRoots nextCursor later instruction rest tailSplit windowTail

theorem source_line_contract (run : Run 3) (trace : SourceTrace run) (instruction : Instr) (rest : List Instr)
    (source : FragmentV1Machine.State) (history : History run trace (instruction::rest) source)
    (position : sourceIndex run source = 76)
    (window : Window run history.headCode (Reference.state 3 run.a run.target)) :
    descriptor source.machine = run.a.source ∧ source.machine.x 9 = BitVec.ofNat 64 run.a.n ∧
      (source.machine.x 13).toNat ≤ run.a.n := by
  have pc := (Reference.artifact 3 run.a run.target run.entry).pc
  change (Reference.state 3 run.a run.target).machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*0) at pc
  have start := source_index_pc run _ 0 (by decide) pc
  have scratch : Holds run.a (row (sourceIndex run (Reference.state 3 run.a run.target)))
      (Reference.state 3 run.a run.target).machine := by rw [start,initial_pin]; exact initial_holds run
  have roots : RootHolds run.a (rootRow (sourceIndex run (Reference.state 3 run.a run.target)))
      (Reference.state 3 run.a run.target).machine := by rw [start,root_entry_masks]; exact root_initial_holds run
  have cursor : CursorPhi (sourceIndex run (Reference.state 3 run.a run.target))
      (Reference.state 3 run.a run.target).machine := by rw [start]; trivial
  have monitored := monitored_tail run trace trace.code _ (initial_history run trace) scratch roots cursor
    history.headCode instruction rest history.split window
  rw [←history.atState] at monitored
  dsimp only at monitored
  rw [position] at monitored
  have values := root_line_values run.a source.machine monitored.2.1
  have length : run.a.n < 2^64 := by have bound : run.a.n ≤ 16777214 := run.contract.1; omega
  have inside := monitored.2.2
  change (source.machine.x 13).toNat ≤ (source.machine.x 9).toNat at inside
  rw [values.1,BitVec.toNat_ofNat,Nat.mod_eq_of_lt length] at inside
  refine ⟨?_,values.1,inside⟩
  unfold descriptor
  rw [history.facts.base]
  exact values.2.2

#print axioms source_line_contract
end SDscan.Split.Line.Startup
