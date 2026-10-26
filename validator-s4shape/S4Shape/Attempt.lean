import S4Shape.Rows
import S4Shape.Boundary

-- @ref LLP 0002.003#115-for-ccheever — proved assembly over openly named rows; no claim of an admission-free variant.
namespace S4Shape
open Validator Showcase.FragmentV1

/-- The requested canonical headline is false for this literal candidate's pool
metadata, even before compilation correctness or lexical refinement is considered. -/
theorem requested_headline_impossible : ¬ Refines lexerS3 shapeImage.toArtifact := by
  intro h
  have names := h.2.1.2.2.2.2.2.1
  rw [image_pool_names, frozen_pool_names] at names
  cases names

/-- Proposed corrected headline. Its proof body is an assembly; open rows and
its sorryAx closure are intentionally exposed for session-1 handoff. -/
theorem lexer_shape_refines_via : RefinesVia lexerS3 shapeProgram shapeImage.toArtifact := by
  obtain ⟨complete, observations⟩ := substitution_and_composition entry_transport root_refines
  exact frozen_assembly lexerS3 shapeProgram shapeAllocation shapeImage
    lexerS3_programContract shape_programContract shape_compiles_with shape_certificate
    complete shape_ingress shape_coverage observations

#print axioms requested_headline_impossible
#print axioms lexer_shape_refines_via
end S4Shape
