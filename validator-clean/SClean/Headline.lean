import SClean.Split.Assembly
import SClean.Split.Control.Proof
import SClean.Split.Safety.Proof
import SClean.Split.Memory.Proof
import SClean.Split.Values.Proof

/-!
[observed] The four frozen rows of `SClean/Split/Rows.lean` were proved
independently, in separate worktrees, by lanes sc-clean-control, -safety,
-memory and -values (2026-10-28/29). None of the row proofs uses another.
[inferred] (orchestrator) Their conjunction discharges the split's assembly,
so the cleaned image refines the frozen specification with no hypotheses.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — compose the four closed rows into the unconditional cleaned-image refinement.
-/
namespace SClean
open Validator Showcase.FragmentV1

theorem lexer_clean_refines : Refines lexerS3 cleanImage.toArtifact :=
  Split.lexer_clean_refines_of_rows Split.Control.proof Split.Safety.proof Split.Memory.proof
    Split.Values.proof

#print axioms lexer_clean_refines
end SClean
