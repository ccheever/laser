import S4Shape.V2.RootJoint.Canonical
import S4Shape.V2.ScanJoint.SitesClosed

-- @ref LLP 0002.003#118-s4-the-route — close the canonical V2 headline with scan projections and root execution rows; no prepared-call premise remains.
namespace S4Shape.V2
open Validator Showcase.FragmentV1

/-- The five semantic fields are projections of the closed scan and root replays. -/
theorem semantic_rows : SemanticRows where
  scanProgress := fun _ _ => ScanJoint.Sites.scan_progress
  scanValues := fun _ _ => ScanJoint.Sites.scan_values
  scanMemory := fun _ _ => ScanJoint.Sites.scan_memory
  rootProgress := RootJoint.root_progress
  rootMemory := RootJoint.root_memory

theorem lexer_shape_refines : Refines lexerS3 shapeImage.toArtifact :=
  lexer_shape_refines_of_rows semantic_rows

#print axioms semantic_rows
#print axioms lexer_shape_refines
end S4Shape.V2
