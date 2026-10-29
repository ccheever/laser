import STune.Split.Rows
import STune.Reduction

/-! [inferred] Four independently proved rows discharge the only semantic
premise of the exact refinement. No row is declared true in this package.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — assemble the canonical headline with standard axioms only.
-/
namespace STune.Split
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000

theorem path_lift_of_rows (control : ControlRow) (safety : SafetyRow)
    (memory : MemoryRow) (values : ValuesRow) : TunedPathLift := by
  intro run
  have registers := values run
  exact ⟨(control run).1,safety run,(control run).2,
    Endpoint.observation run registers.1 (memory run),
    Endpoint.abi run (control run).1 registers.2.2 registers.2.1⟩

theorem lexer_tuned_refines_of_rows (control : ControlRow) (safety : SafetyRow)
    (memory : MemoryRow) (values : ValuesRow) : Refines lexerS3 tunedImage.toArtifact :=
  lexer_tuned_refines_of_path_lift (path_lift_of_rows control safety memory values)

example : ControlRow → SafetyRow → MemoryRow → ValuesRow →
    Validator.Showcase.FragmentV1.Refines Validator.Showcase.FragmentV1.lexerS3 STune.tunedImage.toArtifact :=
  lexer_tuned_refines_of_rows

#print axioms path_lift_of_rows
#print axioms lexer_tuned_refines_of_rows
end STune.Split
