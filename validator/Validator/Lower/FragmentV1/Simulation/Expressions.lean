import Validator.Lower.FragmentV1.Simulation.Contracts
import Validator.Lower.FragmentV1.ExpressionSyntax
import Validator.Lower.FragmentV1.ExpressionLeaves
import Validator.Lower.FragmentV1.BooleanPC
import Validator.Lower.FragmentV1.Fields
import Validator.Lower.FragmentV1.ScalarIR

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
  sorry

end Validator.Lower.FragmentV1.Simulation
