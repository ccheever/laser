import S4Shape.V2.ScanJoint.Literal
import S4Shape.V2.ScanJoint.IdentifierProjection
import S4Shape.V2.Attempt

-- @ref LLP 0002.003#118-s4-the-route — fill all three canonical scan rows from the one joint replay, leaving the existing root rows explicit.
namespace S4Shape.V2.ScanJoint
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer

theorem semantic_rows_of_joint (vendor : S4Shape.Callee.VendorRefines shapeProgram) (scan : LiteralRows)
    (rootProgress : EmitRefines → ScanRefines → RootCompletes)
    (rootMemory : EmitRefines → ScanRefines → RootMemoryAgrees) : SemanticRows :=
  ⟨scanProgress_of_subrows vendor scan,scanValues_of_subrows vendor scan,
    scanMemory_of_subrows vendor scan,rootProgress,rootMemory⟩

theorem canonical_refines_of_joint (vendor : S4Shape.Callee.VendorRefines shapeProgram) (scan : LiteralRows)
    (rootProgress : EmitRefines → ScanRefines → RootCompletes)
    (rootMemory : EmitRefines → ScanRefines → RootMemoryAgrees) : Refines lexerS3 shapeImage.toArtifact :=
  lexer_shape_refines_of_rows (semantic_rows_of_joint vendor scan rootProgress rootMemory)

#print axioms semantic_rows_of_joint
#print axioms canonical_refines_of_joint
end S4Shape.V2.ScanJoint
