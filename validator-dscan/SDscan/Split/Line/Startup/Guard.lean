import SDscan.Split.Line.Startup.Prefix

-- @ref LLP 0002.003#34-producers — recover the real initial guard and its empty-input exit.
namespace SDscan.Split.Line.Startup
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

def beforeGuardCheck (i : Nat) : Bool := match codeAt i with
  | none => false
  | some instruction => (successors demandData.calls i instruction).all fun j => decide (i < j ∧ j ≤ 70)

theorem before_guard_checked : (List.range 70).all beforeGuardCheck = true := by decide +kernel

theorem before_guard_edge (i : Nat) (bound : i < 70) (instruction : Instr) (actual : codeAt i = some instruction)
    (j : Nat) (edge : j ∈ successors demandData.calls i instruction) : i < j ∧ j ≤ 70 := by
  have cert := List.all_eq_true.mp before_guard_checked i (List.mem_range.mpr bound)
  simp only [beforeGuardCheck,actual] at cert
  exact of_decide_eq_true (List.all_eq_true.mp cert j edge)

def GuardReached (run : Run 3) (trace : SourceTrace run) : Prop :=
  ∃ instruction rest source, ∃ history : History run trace (instruction::rest) source,
    sourceIndex run source = 70 ∧ Window run history.headCode (Reference.state 3 run.a run.target) ∧
    RootHolds run.a (rootRow 70) source.machine ∧ CursorPhi 70 source.machine ∧ lineBase source.machine = 0

theorem guard_bounded (run : Run 3) (trace : SourceTrace run) (fuel : Nat) :
    ∀ instruction rest source, ∀ history : History run trace (instruction::rest) source,
      70-sourceIndex run source ≤ fuel → sourceIndex run source ≤ 70 →
      Holds run.a (row (sourceIndex run source)) source.machine →
      RootHolds run.a (rootRow (sourceIndex run source)) source.machine →
      CursorPhi (sourceIndex run source) source.machine → Zero (sourceIndex run source) source →
      Window run history.headCode (Reference.state 3 run.a run.target) → GuardReached run trace := by
  induction fuel using Nat.strongRecOn with
  | ind fuel ih =>
    intro instruction rest source history measure bound scratch roots cursor zero window
    by_cases atGuard : sourceIndex run source = 70
    · refine ⟨instruction,rest,source,history,atGuard,window,?_,?_,zero (by omega)⟩
      · simpa only [atGuard] using roots
      · simpa only [atGuard] using cursor
    have active : sourceIndex run source < 70 := by omega
    have current := history.position
    cases rest with
    | nil =>
      have edge := actual_final history
      have impossible := before_guard_edge _ active instruction current.2.1 4423 edge
      omega
    | cons following others =>
      have edge := actual_next history (returns_at run _ (by omega) instruction current.2.1 source.machine)
      have progress := before_guard_edge _ active instruction current.2.1 _ edge
      have filtered : sourceIndex run (Word.exec instruction source) ∈ next (sourceIndex run source) instruction := by
        simp only [next,List.mem_filter,decide_eq_true_eq]
        exact ⟨edge,by omega⟩
      have afterScratch := scratch_step run trace instruction (following::others) source history (by omega) _ filtered scratch
      have afterRoots := root_step run trace instruction (following::others) source history (by omega) _ edge scratch roots
      have nextPC := history.next.position
      have afterCursor := cursor_step _ _ current.1 instruction current.2.1 edge run.a.imageBase source.machine
        current.2.2 nextPC.2.2 cursor
      have afterZero := zero_step run trace instruction (following::others) source history (by omega) scratch _ filtered zero
      have headActive : sourceIndex run (Word.execute history.headCode (Reference.state 3 run.a run.target)) < 76 := by
        rw [←history.atState]
        omega
      have afterBound : sourceIndex run (Word.exec instruction (Word.execute history.headCode (Reference.state 3 run.a run.target))) ≤ 76 := by
        rw [←history.atState]
        omega
      have afterWindow : Window run history.next.headCode (Reference.state 3 run.a run.target) :=
        Window.snoc run history.headCode _ instruction window headActive afterBound
      have decrease : 70-sourceIndex run (Word.exec instruction source) < fuel := by omega
      exact ih _ decrease following others (Word.exec instruction source) history.next (Nat.le_refl _) progress.2
        afterScratch afterRoots afterCursor afterZero afterWindow

theorem guard_reached (run : Run 3) (trace : SourceTrace run) : GuardReached run trace := by
  have start := initial_index run
  have scratch : Holds run.a (row (sourceIndex run (Reference.state 3 run.a run.target)))
      (Reference.state 3 run.a run.target).machine := by rw [start,initial_pin]; exact initial_holds run
  have roots : RootHolds run.a (rootRow (sourceIndex run (Reference.state 3 run.a run.target)))
      (Reference.state 3 run.a run.target).machine := by rw [start,root_entry_masks]; exact root_initial_holds run
  have cursor : CursorPhi (sourceIndex run (Reference.state 3 run.a run.target))
      (Reference.state 3 run.a run.target).machine := by rw [start]; trivial
  have zero : Zero (sourceIndex run (Reference.state 3 run.a run.target)) (Reference.state 3 run.a run.target) := by
    rw [start]
    intro impossible
    omega
  cases code : trace.code with
  | nil =>
    have returned := trace.returned
    rw [code] at returned
    have pc := (Reference.artifact 3 run.a run.target run.entry).pc
    change (Reference.state 3 run.a run.target).machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*0) at pc
    have host : (Reference.state 3 run.a run.target).entry.machine.x 30 = run.target.entry.machine.x 30 := by
      rw [run.entry.canonical]; rfl
    exact False.elim (host_not_index run 0 (by decide) (host.symm.trans (returned.symm.trans pc)))
  | cons instruction rest =>
    let history : History run trace (instruction::rest) (Reference.state 3 run.a run.target) := ⟨[],code,rfl⟩
    apply guard_bounded run trace 70 instruction rest _ history (by rw [start]; decide) (by rw [start]; decide)
      scratch roots cursor zero
    exact Window.nil run _ (by rw [start]; decide)

theorem guard_empty_successor (run : Run 3) (trace : SourceTrace run) (instruction : Instr) (rest : List Instr)
    (source : FragmentV1Machine.State) (history : History run trace (instruction::rest) source)
    (position : sourceIndex run source = 70) (empty : run.a.n = 0)
    (roots : RootHolds run.a (rootRow 70) source.machine) (cursor : CursorPhi 70 source.machine)
    (zero : lineBase source.machine = 0) : sourceIndex run (Word.exec instruction source) = 918 := by
  have length := roots 9 (by decide) 0
  rw [length_at_guard] at length
  have length : source.machine.x 9 = BitVec.ofNat 64 run.a.n := length rfl
  have length : source.machine.x 9 = 0 := by rw [empty] at length; exact length
  have carry := cursor
  change source.machine.flags.c = decide (source.machine.x 9 ≤ lineBase source.machine) at carry
  have carry : source.machine.flags.c = true := carry.trans (by rw [length,zero]; decide +kernel)
  have actual := history.position.2.1
  rw [position,guard_pin] at actual
  have same := Option.some.inj actual
  subst instruction
  have pc := history.position.2.2
  rw [position] at pc
  apply source_index_pc run _ 918 (by decide)
  change (Arm64.exec (.branchCond 2 3392) source.machine).pc = _
  simp +decide [Lower.exec_branchCond,Arm64.condition,carry,pc,BitVec.add_assoc]

#print axioms guard_reached
#print axioms guard_empty_successor
end SDscan.Split.Line.Startup
