import S6.ScanLine.RecordTransport.Contexts

/-!
[inferred] A finite path ending at a body boundary can be lifted under any
source continuation. Terminal stutters are removed before appending a stack.
-- @ref LLP 0002.003.001#8-the-s6-pilot — arbitrary source continuations in local adapters.
-/
namespace S6.ScanLine.RecordTransport
open Validator Validator.Showcase.FragmentV1 S6.Surface S6.Pilot
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000

variable {layouts : List Layout} {p : Surface.Program} {m t : Machine}

def appendStack (m : Machine) (suffix : List Kont) : Machine := {m with stack := m.stack++suffix}

theorem step_terminal (terminal : machineTerminal m = true) : machineStep layouts p m = m := by
  rcases m with ⟨control,context,stack,loans,readonly⟩
  cases control <;> cases stack <;> simp only [machineTerminal] at terminal <;> try cases terminal
  all_goals rfl

theorem terminal_path (path : MachineSteps layouts p m t) (terminal : machineTerminal m = true) : t = m := by
  induction path with
  | refl => rfl
  | next step rest ih =>
    have same := step.symm.trans (step_terminal terminal)
    subst_vars
    exact ih terminal

theorem step_append (active : machineTerminal m = false) :
    machineStep layouts p (appendStack m suffix) = appendStack (machineStep layouts p m) suffix := by
  rcases m with ⟨control,context,stack,loans,readonly⟩
  cases control with
  | statements body =>
    cases body with
    | nil => rfl
    | cons stmt rest =>
      cases stmt <;> simp only [machineStep,appendStack,Id.run,pure]
      all_goals simp only [Machine.next,Machine.push,Machine.accept,prepareAssignment,beginArguments,
        beginRange,beginInvariants,afterInvariants,appendStack,List.cons_append,List.nil_append]
      all_goals repeat' first
        | (solve | rfl)
        | (solve | simp only [Machine.next,Machine.push,prepareAssignment,beginInvariants,afterInvariants,
            List.cons_append,List.nil_append])
        | (split <;> try simp_all only [Bind.bind,Except.bind,Pure.pure,Except.pure])
  | expression expr =>
    cases expr <;> simp only [machineStep,appendStack,Id.run,pure]
    all_goals simp only [Machine.next,Machine.push,Machine.accept,prepareAssignment,beginArguments,
      beginRange,beginInvariants,afterInvariants,appendStack,List.cons_append,List.nil_append]
    all_goals repeat' first
      | (solve | rfl)
      | (solve | simp only [Machine.next,Machine.push,Machine.accept,beginArguments,List.cons_append,List.nil_append])
      | (split <;> try simp_all only [Bind.bind,Except.bind,Pure.pure,Except.pure])
  | value value =>
    cases stack with
    | nil => cases active
    | cons k ks =>
      cases k <;> simp only [machineStep,appendStack,List.cons_append,Id.run,pure]
      all_goals simp only [Machine.next,Machine.push,Machine.accept,prepareAssignment,beginArguments,
        beginRange,beginInvariants,afterInvariants,appendStack,List.cons_append,List.nil_append]
      all_goals repeat' first
        | (solve | rfl)
        | (solve | simp only [Machine.next,Machine.push,Machine.accept,prepareAssignment,beginArguments,
            beginRange,beginInvariants,afterInvariants,List.cons_append,List.nil_append])
        | (split <;> try simp_all only [Bind.bind,Except.bind,Pure.pure,Except.pure])
  | flow flow =>
    cases stack with
    | nil => cases active
    | cons k ks =>
      cases k <;> cases flow <;> simp only [machineStep,appendStack,List.cons_append,Id.run,pure]
      all_goals simp only [Machine.next,Machine.push,Machine.accept,prepareAssignment,beginArguments,
        beginRange,beginInvariants,afterInvariants,appendStack,List.cons_append,List.nil_append]
      all_goals repeat' first
        | (solve | rfl)
        | (solve | simp only [Machine.next,Machine.push,beginRange,beginInvariants,afterInvariants,List.cons_append,List.nil_append])
        | (split <;> try simp_all only [Bind.bind,Except.bind,Pure.pure,Except.pure])
  | failed error =>
    cases stack with
    | nil => cases active
    | cons k ks =>
      cases k <;> simp only [machineStep,appendStack,List.cons_append,Id.run,pure]
      all_goals simp only [Machine.next,Machine.push,Machine.accept,prepareAssignment,beginArguments,
        beginRange,beginInvariants,afterInvariants,appendStack,List.cons_append,List.nil_append]
      all_goals repeat' first
        | (solve | rfl)
        | (split <;> try simp_all only [Bind.bind,Except.bind,Pure.pure,Except.pure])

theorem path_append (path : MachineSteps layouts p m t) :
    MachineSteps layouts p (appendStack m suffix) (appendStack t suffix) := by
  induction path with
  | refl => exact .refl
  | @next current middle final step rest ih =>
    by_cases terminal : machineTerminal current = true
    · have same := terminal_path (.next step rest) terminal
      cases same
      exact .refl
    · have active := Bool.eq_false_iff.mpr terminal
      exact .next ((step_append active).trans (congrArg (fun m => appendStack m suffix) step)) ih

theorem body_of_empty_path (s t : Scope) (path : MachineSteps layouts p (s.machine (.statements body) []) (t.machine (.flow flow) [])) :
    BodyPath layouts p body s flow t := by
  intro stack
  exact path_append (suffix := stack) path

#print axioms body_of_empty_path
end S6.ScanLine.RecordTransport
