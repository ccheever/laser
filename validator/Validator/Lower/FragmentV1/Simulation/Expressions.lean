import Validator.Lower.FragmentV1.Simulation.Expressions.Complete

/-!
[inferred] Lane A: every successfully generated expression, including home and
length leaves, casts, short circuit and inRange. Unsupported forms are excluded
only by the actual generator equality in ExpressionSlice, never a hand list.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — preserve every accepted scalar expression.
-/
namespace Validator.Lower.FragmentV1.Simulation
open Showcase.FragmentV1

theorem expression_correct (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static p candidate image) : ExpressionCorrect p candidate image := by
  intro a ir s ctx depth expr start finish value hc hd hs hpc heval
  exact Expressions.correct_for p candidate image h expr a ir s ctx depth start finish value hc hd
    (Expressions.Slice.of_shared image ctx depth expr start finish hs) hpc heval

#print axioms expression_correct

end Validator.Lower.FragmentV1.Simulation
