import S4Homes.Recipe.LaneFree

/-!
[observed] Scalar compilation rejects executable lane memory even in nested
subtrees. S3 source/control inversion transports unchanged; the successful
configured builder supplies the syntax exclusion.
-- @ref LLP 0002.003#118-s4-the-route — keep unsupported transitions outside the scalar proof.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe
open Showcase.FragmentV1

theorem unsupported_steps (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static atomicWide p candidate image) (_homes : HomeLaws) : R3.UnsupportedSteps p image := by
  intro a ir next s related _nonFrame selected _stepped _safe
  obtain ⟨statement, rest, lane, todo⟩ := selected
  exact False.elim (lane_statement_impossible h related lane rest todo)

#print axioms unsupported_steps
end Validator.Lower.FragmentV1.S4Homes.Recipe
