import S4Shape.Callee.ControlSteps

-- @ref LLP 0002.003#118-s4-the-route — structured control preserves the actual active return-buffer support.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1

theorem loopExit_supported (exited : loopExit mode before = .ok active)
    (support : TasksSupported fn before) : TasksSupported fn active := by
  induction before with
  | nil => cases exited
  | cons head rest ih =>
    have parts := tasksSupported_cons support
    cases head <;> try {exact ih exited parts.2}
    case loopNext prep condition ann body rank =>
      simp only [loopExit] at exited
      cases mode <;> cases exited
      · intro task member name named
        rcases List.mem_cons.mp member with rfl | member
        · cases named
        · exact parts.2 task member name named
      · intro task member name named
        rcases List.mem_cons.mp member with rfl | member
        · exact parts.1 name named
        · exact parts.2 task member name named

theorem ControlStep.supported (control : ControlStep fn f s before active)
    (support : TasksSupported fn before) : TasksSupported fn active := by
  cases control with
  | breakLoop exited | continueLoop exited =>
    exact loopExit_supported exited (tasksSupported_cons support).2
  | branch supported evaluated =>
    intro task member name named
    rcases List.mem_cons.mp member with rfl | member
    · have head := (tasksSupported_cons support).1
      simp only [taskReturnBuffers,List.mem_append] at head
      split at named
      · exact head name (Or.inl named)
      · exact head name (Or.inr named)
    · exact (tasksSupported_cons support).2 task member name named
  | _ =>
    simp_all [TasksSupported,taskReturnBuffers,returnBuffers]
    all_goals first | exact support | exact support.2

#print axioms ControlStep.supported
end S4Shape.Callee
