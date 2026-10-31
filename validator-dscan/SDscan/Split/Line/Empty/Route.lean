import SDscan.Split.Line.Empty.ScalarCursor

-- @ref LLP 0002.003#34-producers — keep actual empty-input execution within the startup and exit corridor.
namespace SDscan.Split.Line.Empty
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

inductive Route (run : Run 3) (source : FragmentV1Machine.State) : Prop
  | startup (bound : sourceIndex run source ≤ 70)
      (scratch : Startup.Holds run.a (Startup.row (sourceIndex run source)) source.machine)
      (roots : RootHolds run.a (rootRow (sourceIndex run source)) source.machine)
      (cursor : CursorPhi (sourceIndex run source) source.machine)
      (zero : Startup.Zero (sourceIndex run source) source) : Route run source
  | exiting (bounds : 918 ≤ sourceIndex run source ∧ sourceIndex run source ≤ 1062) : Route run source

theorem Route.inside {run source} (route : Route run source) : corridor (sourceIndex run source) := by
  cases route with
  | startup bound => exact Or.inl bound
  | exiting bounds => exact Or.inr bounds

theorem initial_route (run : Run 3) : Route run (Reference.state 3 run.a run.target) := by
  have start := initial_index run
  apply Route.startup (by rw [start]; decide)
  · rw [start,Startup.initial_pin]
    exact Startup.initial_holds run
  · rw [start,root_entry_masks]
    exact root_initial_holds run
  · rw [start]
    trivial
  · rw [start]
    intro impossible
    omega

theorem route_step (run : Run 3) (trace : SourceTrace run) (empty : run.a.n = 0)
    (instruction following : Instr) (rest : List Instr) (source : FragmentV1Machine.State)
    (history : History run trace (instruction::following::rest) source)
    (route : Route run source) (host : Host run source) : Route run (Word.exec instruction source) := by
  have current := history.position
  have edge := actual_next history (host.returns history)
  cases route with
  | startup bound scratch roots cursor zero =>
    by_cases atGuard : sourceIndex run source = 70
    · have roots70 : RootHolds run.a (rootRow 70) source.machine := by simpa only [atGuard] using roots
      have cursor70 : CursorPhi 70 source.machine := by simpa only [atGuard] using cursor
      have next := Startup.guard_empty_successor run trace instruction (following::rest) source history atGuard empty
        roots70 cursor70 (zero (by omega))
      exact Route.exiting (by rw [next]; decide)
    · have active : sourceIndex run source < 70 := by omega
      have progress := Startup.before_guard_edge _ active instruction current.2.1 _ edge
      have filtered : sourceIndex run (Word.exec instruction source) ∈ Startup.next (sourceIndex run source) instruction := by
        simp only [Startup.next,List.mem_filter,decide_eq_true_eq]
        exact ⟨edge,by omega⟩
      have nextPC := history.next.position
      exact Route.startup progress.2
        (Startup.scratch_step run trace instruction (following::rest) source history (by omega) _ filtered scratch)
        (Startup.root_step run trace instruction (following::rest) source history (by omega) _ edge scratch roots)
        (cursor_step _ _ current.1 instruction current.2.1 edge run.a.imageBase source.machine current.2.2 nextPC.2.2 cursor)
        (Startup.zero_step run trace instruction (following::rest) source history (by omega) scratch _ filtered zero)
  | exiting bounds =>
    by_cases atReturn : sourceIndex run source = 1062
    · have actual := current.2.1
      rw [atReturn,return_pin] at actual
      have same := Option.some.inj actual
      subst instruction
      have afterPC : (Word.exec (.branchReg 30 true) source).machine.pc = run.target.entry.machine.x 30 := by
        simpa +decide [Word.exec,Arm64.exec,State.readX] using host.register
      have nextPC := history.next.position
      exact False.elim (host_not_index run _ (by omega) (afterPC.symm.trans nextPC.2.2))
    · exact Route.exiting (exit_edge _ bounds.1 (by omega) instruction current.2.1 _ edge)

#print axioms route_step
end SDscan.Split.Line.Empty
