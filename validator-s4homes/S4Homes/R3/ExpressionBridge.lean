import S4Homes.R3.Expressions
import S4Homes.R4.ReturnSyntax

/-!
[observed] R4 fixes the lowering options in its context wrapper; R3 records
those same options as a context premise. Their runtime postconditions agree.
-- @ref LLP 0002.003#118-s4-the-route — share the expression theorem with terminal returns.
-/
namespace Validator.Lower.FragmentV1.S4Homes.R3
open Showcase.FragmentV1
set_option Elab.async false

theorem expressionCorrect_to_r4 (p : Program) (candidate : AllocationCandidate) (image : Image)
    (expressions : ExpressionCorrect p image) : R4.ExpressionCorrect p candidate image := by
  intro a ir s ctx depth expr startByte endByte value hc hd hs hpc heval
  exact expressions a ir s (R4.wideContext ctx) depth expr startByte endByte value
    ⟨rfl, hc⟩ hd hs hpc heval

#print axioms expressionCorrect_to_r4
end Validator.Lower.FragmentV1.S4Homes.R3
