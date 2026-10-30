import SDscan.Split.SourceStage3
import SDscan.Headline

/-! [observed] All four source domains and their concrete target completions
are inhabited without any universal scan row.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — finite positive non-vacuity, without assuming any target conclusion.
-/
namespace SDscan.Split.ExampleRun
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine ExampleData
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem completion (stage : Fin 5) :
    MachineCompletion (imageAt stage) Vacuity.input (Vacuity.target stage) observation := by
  rcases stage with ⟨n,bound⟩
  match n with
  | 0 => exact ExampleStage0.completion
  | 1 => exact ExampleStage1.completion
  | 2 => exact ExampleStage2.completion
  | 3 => exact ExampleStage3.completion
  | 4 => exact ExampleStage4.completion
  | n+5 => omega

theorem source_completion (cut : Fin 4) :
    MachineCompletion (before cut) Vacuity.input
      (Reference.state cut Vacuity.input (Vacuity.target ⟨cut.val+1,by omega⟩)) observation := by
  rcases cut with ⟨n,bound⟩
  match n with
  | 0 => exact SourceStage0.completion
  | 1 => exact SourceStage1.completion
  | 2 => exact SourceStage2.completion
  | 3 => exact SourceStage3.completion
  | n+4 => omega

def run (cut : Fin 4) : Run cut := {
  a := Vacuity.input
  memory := (Vacuity.target ⟨cut.val+1,by omega⟩).machine.mem
  target := Vacuity.target ⟨cut.val+1,by omega⟩
  observation := observation
  contract := Vacuity.contract ⟨cut.val+1,by omega⟩
  machine := Vacuity.machine ⟨cut.val+1,by omega⟩
  entry := Vacuity.entry ⟨cut.val+1,by omega⟩
  sourceCompletion := source_completion cut }

theorem all_domains_inhabited : ∀ cut : Fin 4, Nonempty (Run cut) := fun cut => ⟨run cut⟩

/-- [observed] Concrete target success is stronger than merely inhabiting the source domain. -/
theorem target_completion (cut : Fin 4) :
    MachineCompletion (after cut) (run cut).a (run cut).target (run cut).observation :=
  completion ⟨cut.val+1,by omega⟩

#print axioms all_domains_inhabited
#print axioms target_completion
end SDscan.Split.ExampleRun
