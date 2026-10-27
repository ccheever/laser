import S6.SurfaceMachine

/-!
[inferred] Permission-carrying finite paths are the proof-facing meaning. Machine
states retain local root loans, read-only roots, region reservations and every
continuation. The executable search is both sound and complete for these paths.
-- @ref LLP 0002.003#4-sequence-gates-and-cost — both directions at the S6 trust boundary.
-/
namespace S6.Surface
open Validator.Showcase.FragmentV1

namespace Exact

/-- Every control construct, effectful call, trap and range uses the same step.
There is no alternative rule that can forget a permission or loop annotation. -/
def Exec (layouts : List Layout) (p : Program) (initial final : Machine) : Prop :=
  MachineSteps layouts p initial final ∧ machineTerminal final = true

set_option maxRecDepth 32768
set_option maxHeartbeats 4000000

theorem terminal_step (terminal : machineTerminal m = true) : machineStep layouts p m = m := by
  rcases m with ⟨control,c,stack,loans,readonly⟩
  cases stack with
  | cons k ks => simp [machineTerminal] at terminal
  | nil =>
    cases control <;> simp_all [machineTerminal,machineStep,Machine.next]

theorem terminal_path (terminal : machineTerminal m = true)
    (path : MachineSteps layouts p m t) : t = m := by
  induction path with
  | refl => rfl
  | next step rest ih =>
    have same := (terminal_step terminal).symm.trans step
    subst same
    exact ih terminal

theorem run_terminal (run : runMachine layouts p fuel m = .ok t) : machineTerminal t = true := by
  induction fuel generalizing m with
  | zero => cases run
  | succ fuel ih =>
    simp only [runMachine] at run
    split at run
    · cases run; assumption
    · exact ih run

theorem execute_sound (run : runMachine layouts p fuel initial = .ok final) :
    Exec layouts p initial final := ⟨runMachine_sound run,run_terminal run⟩

theorem path_complete (path : MachineSteps layouts p initial final)
    (terminal : machineTerminal final = true) :
    ∃ fuel, runMachine layouts p fuel initial = .ok final := by
  induction path with
  | refl => exact ⟨1,by simp [runMachine,terminal]⟩
  | @next m n t step rest ih =>
    obtain ⟨fuel,run⟩ := ih terminal
    by_cases done : machineTerminal m = true
    · have same := (terminal_step done).symm.trans step
      subst same
      exact ⟨fuel,run⟩
    · exact ⟨fuel+1,by simp [runMachine,done,step,run]⟩

/-- Completeness is existential only in search fuel; it adds no source-completion
hypothesis. In particular, a derivation cannot return when the machine traps. -/
theorem execute_complete (execution : Exec layouts p initial final) :
    ∃ fuel, runMachine layouts p fuel initial = .ok final :=
  path_complete execution.1 execution.2

theorem run_mono (run : runMachine layouts p fuel initial = .ok final) :
    runMachine layouts p (fuel+extra) initial = .ok final := by
  induction fuel generalizing initial with
  | zero => cases run
  | succ fuel ih =>
    simp only [runMachine] at run
    simp only [Nat.succ_add,runMachine]
    split at run
    · rename_i done
      simp [done,run]
    · rename_i notDone
      simp only [notDone,↓reduceIte]
      exact ih run

theorem deterministic (first : Exec layouts p initial a) (second : Exec layouts p initial b) : a = b := by
  obtain ⟨fa,ha⟩ := execute_complete first
  obtain ⟨fb,hb⟩ := execute_complete second
  have ha' := run_mono (extra := fb) ha
  have hb' := run_mono (extra := fa) hb
  rw [Nat.add_comm fb fa,ha'] at hb'
  exact Except.ok.inj hb'

#print axioms execute_sound
#print axioms execute_complete
#print axioms deterministic
end Exact

/-- The trusted execution relation carries the complete entry/final machine,
including loans, readonly roots, region reservations and continuations. -/
abbrev Exec := Exact.Exec

theorem exec_complete (run : Exec layouts p initial final) :
    ∃ fuel, runMachine layouts p fuel initial = .ok final := Exact.execute_complete run

theorem exec_deterministic (first : Exec layouts p initial a) (second : Exec layouts p initial b) :
    a = b := Exact.deterministic first second
end S6.Surface
