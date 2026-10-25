import Validator.Lower.FragmentV1.Simulation.Statements.Data.Store

/-!
[inferred] Independent data-update simulation: assignments and scalar loads
and stores preserve aliases and resume the complete certified continuation.
-- @ref LLP 0002.003#34-producers — derive scalar recipes and relation updates from the certificate.
-/
namespace Validator.Lower.FragmentV1.Simulation.Statements
open Showcase.FragmentV1

theorem data_steps (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static p candidate image) (expressions : ExpressionCorrect p candidate image) :
    DataSteps p image := by
  intro a ir next s related _ selected stepped safe
  obtain ⟨stmt, rest, selected, todo⟩ := selected
  cases selected with
  | assign destination value =>
    exact Data.assign_step h expressions related destination value rest todo stepped
  | load destination buffer index field check =>
    exact Data.load_step h expressions related destination buffer index field check rest todo stepped safe
  | store buffer index field value check =>
    exact Data.store_step h expressions related buffer index field value check rest todo stepped safe

#print axioms data_steps
end Validator.Lower.FragmentV1.Simulation.Statements
