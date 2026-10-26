import S4Shape.Rows
import S4Shape.Boundary

/-!
RETIRED session-1 table candidate. shapeProgram/shapeImage in this namespace
mean historical V, not V2. No theorem in this module is the current public
result; the canonical session-2 assembly is in S4Shape.V2.Attempt.
-/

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

/-- RETIRED session-1 proposal, rejected by the session-2 brief. This is historical
evidence only, is not the public claim, and still has admitted dependencies.
The canonical V2 assembly is S4Shape.V2.lexer_shape_refines_of_rows. -/
theorem lexer_shape_refines_via : RefinesVia lexerS3 shapeProgram shapeImage.toArtifact := by
  obtain ⟨complete, observations⟩ := substitution_and_composition entry_transport root_refines
  exact frozen_assembly lexerS3 shapeProgram shapeAllocation shapeImage
    lexerS3_programContract shape_programContract shape_compiles_with shape_certificate
    complete shape_ingress shape_coverage observations

#print axioms requested_headline_impossible
#print axioms lexer_shape_refines_via
end S4Shape
