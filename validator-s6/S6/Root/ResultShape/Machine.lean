import S6.Root.ResultShape.Expression

/-!
[inferred] Every finite actual source body path retains the captured syntactic
return shape, including nested calls, annotations and early exits.
-- @ref LLP 0002.003.001#8-the-s6-pilot — a generic local adapter for callee return discriminators.
-/
namespace S6.Root.ResultShape
open Validator.Showcase.FragmentV1 S6.Surface
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000
variable {layouts : List Layout} {p : Surface.Program} {m : Machine}

theorem flow_step (fits : ∀ v, flow = .returned v → mode.holds v) (stack : StmtStack root mode m.stack) :
    SafeMachine root (machineStep layouts p {m with control := .flow flow}) := by
  rcases m with ⟨control,context,ks,loans,readonly⟩
  cases stack with
  | nil => exact .flow fits .nil
  | whileBody bodyCode restCode tail =>
    cases flow with
    | normal | continueLoop | breakLoop => exact begin_invariants_safe bodyCode restCode fits tail
    | returned value => exact .flow fits tail
  | rangeBody bodyCode restCode tail =>
    cases flow with
    | normal | continueLoop => exact begin_range_safe bodyCode restCode tail
    | breakLoop => exact .statements restCode tail
    | returned value => exact .flow fits tail
  | callReturn tail =>
    simp only [machineStep,Id.run,pure]
    split
    · exact .failed
    · cases flow
      · exact .value (tag := .any) True.intro tail
      · exact .value (tag := .any) True.intro tail
      · exact .failed
      · exact .failed

theorem failed_step : SafeMachine root (machineStep layouts p {m with control := .failed error}) := by
  rcases m with ⟨control,context,ks,loans,readonly⟩
  cases ks with
  | nil => exact .failed
  | cons k ks =>
    cases k <;> try exact .failed
    simp only [machineStep,Id.run,pure]
    split <;> exact .failed

theorem machine_step (safe : SafeMachine root m) : SafeMachine root (machineStep layouts p m) := by
  rcases m with ⟨control,context,ks,loans,readonly⟩
  cases safe with
  | expression shape stack => exact expression_step shape stack
  | value shape stack => exact value_step shape stack
  | statements code stack => exact statement_step code stack
  | flow shape stack => exact flow_step shape stack
  | failed => exact failed_step (m := ⟨.value .unit,context,ks,loans,readonly⟩)

theorem machine_path (path : MachineSteps layouts p initial final) (safe : SafeMachine root initial) :
    SafeMachine root final := by
  induction path with
  | refl => exact safe
  | next step rest ih => exact ih (step ▸ machine_step safe)

theorem body_path (code : BodyShape tag ss) (path : BodyPath layouts p ss s (.returned result) t) : tag.holds result := by
  have safe : SafeMachine tag (s.machine (.statements ss) []) := .statements code .nil
  have finalSafe := machine_path (path []) safe
  cases finalSafe with
  | flow shape stack =>
    cases stack with
    | nil => exact shape result rfl

end S6.Root.ResultShape
