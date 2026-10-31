import SDscan.Split.Line.Startup.LineBase
import SDscan.Split.Line.Conditional

/-! [inferred] Every nonempty admitted before-3 execution actually reaches
the first LF entry through startup. The PC window is a conclusion.
-- @ref LLP 0002.003#34-producers — construct the first real caller without a global memory-provenance premise.
-/
namespace SDscan.Split.Line.Startup
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

theorem Window.nil (run : Run 3) (source : FragmentV1Machine.State) (bound : sourceIndex run source ≤ 76) :
    Window run [] source := by
  intro front suffix split
  obtain ⟨rfl,rfl⟩ := List.append_eq_nil_iff.mp split.symm
  exact ⟨bound,by intro impossible; contradiction⟩

theorem Window.cons (run : Run 3) (instruction : Instr) (rest : List Instr) (source : FragmentV1Machine.State)
    (bound : sourceIndex run source < 76) (tail : Window run rest (Word.exec instruction source)) :
    Window run (instruction::rest) source := by
  intro front suffix split
  cases front with
  | nil => exact ⟨by simpa only [Word.execute] using Nat.le_of_lt bound,fun _ => bound⟩
  | cons actual front =>
    have equal := List.cons.inj split
    have same := equal.1
    subst actual
    exact tail front suffix equal.2

theorem Window.snoc (run : Run 3) (headCode : List Instr) (source : FragmentV1Machine.State)
    (instruction : Instr) (window : Window run headCode source)
    (active : sourceIndex run (Word.execute headCode source) < 76)
    (bound : sourceIndex run (Word.exec instruction (Word.execute headCode source)) ≤ 76) :
    Window run (headCode++[instruction]) source := by
  induction headCode generalizing source with
  | nil => exact Window.cons run instruction [] source active (Window.nil run _ bound)
  | cons first rest ih =>
    exact Window.cons run first _ source window.active
      (ih (Word.exec first source) window.tail active bound)

theorem edge_cases (i : Nat) (bound : i < 76) (instruction : Instr) (actual : codeAt i = some instruction)
    (j : Nat) (edge : j ∈ successors demandData.calls i instruction) :
    (i < j ∧ j ≤ 76) ∨ (i = 70 ∧ j = 918) := by
  have cert := List.all_eq_true.mp edges_checked i (List.mem_range.mpr bound)
  simp only [edgeCheck,actual] at cert
  exact of_decide_eq_true (List.all_eq_true.mp cert j edge)

def Reached (run : Run 3) (trace : SourceTrace run) : Prop :=
  ∃ instruction rest source, ∃ history : History run trace (instruction::rest) source,
    sourceIndex run source = 76 ∧ Window run history.headCode (Reference.state 3 run.a run.target)

theorem reach_bounded (run : Run 3) (trace : SourceTrace run) (positive : 0 < run.a.n) (fuel : Nat) :
    ∀ instruction rest source, ∀ history : History run trace (instruction::rest) source,
      76-sourceIndex run source ≤ fuel → sourceIndex run source ≤ 76 →
      Holds run.a (row (sourceIndex run source)) source.machine →
      RootHolds run.a (rootRow (sourceIndex run source)) source.machine →
      CursorPhi (sourceIndex run source) source.machine → Zero (sourceIndex run source) source →
      Window run history.headCode (Reference.state 3 run.a run.target) → Reached run trace := by
  induction fuel using Nat.strongRecOn with
  | ind fuel ih =>
    intro instruction rest source history measure bound scratch roots cursor zero window
    by_cases atEntry : sourceIndex run source = 76
    · exact ⟨instruction,rest,source,history,atEntry,window⟩
    have active : sourceIndex run source < 76 := by omega
    have current := history.position
    cases rest with
    | nil =>
      have edge := actual_final history
      have impossible := edge_cases _ active instruction current.2.1 4423 edge
      omega
    | cons following others =>
      have edge := actual_next history (returns_at run _ active instruction current.2.1 source.machine)
      have step := edge_cases _ active instruction current.2.1 _ edge
      have progress : sourceIndex run source < sourceIndex run (Word.exec instruction source) ∧
          sourceIndex run (Word.exec instruction source) ≤ 76 := by
        rcases step with regular | special
        · exact regular
        · have roots70 : RootHolds run.a (rootRow 70) source.machine := by rw [special.1] at roots; exact roots
          have cursor70 : CursorPhi 70 source.machine := by rw [special.1] at cursor; exact cursor
          have next71 := guard_successor run trace instruction (following::others) source history special.1 positive roots70 cursor70
            (zero (by omega))
          omega
      have filtered : sourceIndex run (Word.exec instruction source) ∈ next (sourceIndex run source) instruction := by
        simp only [next,List.mem_filter,decide_eq_true_eq]
        exact ⟨edge,progress.2⟩
      have afterScratch := scratch_step run trace instruction (following::others) source history active _ filtered scratch
      have afterRoots := root_step run trace instruction (following::others) source history active _ edge scratch roots
      have nextPC := history.next.position
      have afterCursor := cursor_step _ _ current.1 instruction current.2.1 edge run.a.imageBase source.machine
        current.2.2 nextPC.2.2 cursor
      have afterZero := zero_step run trace instruction (following::others) source history active scratch _ filtered zero
      have headActive : sourceIndex run (Word.execute history.headCode (Reference.state 3 run.a run.target)) < 76 := by
        rw [←history.atState]
        exact active
      have afterBound : sourceIndex run (Word.exec instruction (Word.execute history.headCode (Reference.state 3 run.a run.target))) ≤ 76 := by
        rw [←history.atState]
        exact progress.2
      have afterWindow : Window run history.next.headCode (Reference.state 3 run.a run.target) :=
        Window.snoc run history.headCode _ instruction window headActive afterBound
      have decrease : 76-sourceIndex run (Word.exec instruction source) < fuel := by omega
      exact ih _ decrease following others (Word.exec instruction source) history.next (Nat.le_refl _) progress.2
        afterScratch afterRoots afterCursor afterZero afterWindow

theorem reached (run : Run 3) (trace : SourceTrace run) (positive : 0 < run.a.n) : Reached run trace := by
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
  have window : Window run (initial_history run trace).headCode (Reference.state 3 run.a run.target) := by
    apply Window.nil run _
    rw [start]
    decide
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
    let history : History run trace (instruction::rest) (Reference.state 3 run.a run.target) :=
      ⟨[],code,rfl⟩
    apply reach_bounded run trace positive 76 instruction rest _
      history (by rw [start]; decide) (by rw [start]; decide)
      scratch roots cursor zero
    exact window

#print axioms reached
end SDscan.Split.Line.Startup
