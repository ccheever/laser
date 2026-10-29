import SShape.Split.Assembly
import SShape.Split.Control.Proof
import SShape.Split.Safety.Proof
import SShape.Split.Memory.Proof
import SShape.Split.Values.Proof

/-!
[observed] The four frozen rows of `SShape/Split/Rows.lean` were proved
independently, in separate worktrees, by lanes sc-shape-control, -safety,
-memory and -values (2026-10-29). None of the row proofs imports another.
[inferred] (orchestrator) Their conjunction discharges the split's assembly,
so the shaped image refines the frozen specification with no hypotheses.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — compose the four closed rows into the unconditional shaped-image refinement.
-/
namespace SShape
open Validator Showcase.FragmentV1

theorem lexer_shaped_refines : Refines lexerS3 shapedImage.toArtifact :=
  Split.lexer_shaped_refines_of_rows Split.Control.proof Split.Safety.proof Split.Memory.proof
    Split.Values.proof

#print axioms lexer_shaped_refines
end SShape
