import STune.Split.Assembly
import STune.Split.Control.Proof
import STune.Split.Safety.Proof
import STune.Split.Memory.Proof
import STune.Split.Values.Proof

/-!
[observed] The four frozen rows of `STune/Split/Rows.lean` were proved
independently, in separate worktrees, by lanes sc-tune-control, -safety,
-memory and -values (2026-10-29). None of the row proofs imports another.
[inferred] (orchestrator) Their conjunction discharges the split's assembly,
so the tuned image refines the frozen specification with no hypotheses.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — compose the four closed rows into the unconditional tuned-image refinement.
-/
namespace STune
open Validator Showcase.FragmentV1

theorem lexer_tuned_refines : Refines lexerS3 tunedImage.toArtifact :=
  Split.lexer_tuned_refines_of_rows Split.Control.proof Split.Safety.proof Split.Memory.proof
    Split.Values.proof

#print axioms lexer_tuned_refines
end STune
