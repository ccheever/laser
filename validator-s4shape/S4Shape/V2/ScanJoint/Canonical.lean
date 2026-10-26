import S4Shape.V2.ScanJoint.CalleeRows
import S4Shape.V2.ScanJoint.IdentifierProjection
import S4Shape.V2.Attempt

-- @ref LLP 0002.003#118-s4-the-route — fill all three canonical scan rows from the one joint replay, leaving the existing root rows explicit.
namespace S4Shape.V2.ScanJoint
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer

theorem semantic_rows_of_joint (vendor : S4Shape.Callee.VendorRefines shapeProgram)
    (prepared : PreparedCalls) (numberSites : Decimal.NumberCallSites) (numberCalls : Decimal.NumberCalls)
    (templateSites : Quoted.Template.CallSites) (templateCalls : Quoted.Template.Calls)
    (rootProgress : EmitRefines → ScanRefines → RootCompletes)
    (rootMemory : EmitRefines → ScanRefines → RootMemoryAgrees) : SemanticRows := by
  let scan := literal_rows_of_callee_calls prepared numberSites numberCalls templateSites templateCalls
  exact
  ⟨scanProgress_of_subrows vendor scan,scanValues_of_subrows vendor scan,
    scanMemory_of_subrows vendor scan,rootProgress,rootMemory⟩

theorem canonical_refines_of_joint (vendor : S4Shape.Callee.VendorRefines shapeProgram)
    (prepared : PreparedCalls) (numberSites : Decimal.NumberCallSites) (numberCalls : Decimal.NumberCalls)
    (templateSites : Quoted.Template.CallSites) (templateCalls : Quoted.Template.Calls)
    (rootProgress : EmitRefines → ScanRefines → RootCompletes)
    (rootMemory : EmitRefines → ScanRefines → RootMemoryAgrees) : Refines lexerS3 shapeImage.toArtifact :=
  lexer_shape_refines_of_rows (semantic_rows_of_joint vendor prepared numberSites numberCalls templateSites templateCalls
    rootProgress rootMemory)

theorem scan_refines_of_calls (vendor : S4Shape.Callee.VendorRefines shapeProgram)
    (prepared : PreparedCalls) (numberSites : Decimal.NumberCallSites) (numberCalls : Decimal.NumberCalls)
    (templateSites : Quoted.Template.CallSites) (templateCalls : Quoted.Template.Calls) : ScanRefines :=
  scanRefines_of_subrows vendor
    (literal_rows_of_callee_calls prepared numberSites numberCalls templateSites templateCalls) emit_refines ident_refines

/-- The root rows belong to the separate RootJoint lane. All scan assumptions
are precisely the prepared-call and nested CallSites rows listed in this type. -/
theorem canonical_refines_of_calls (vendor : S4Shape.Callee.VendorRefines shapeProgram)
    (prepared : PreparedCalls) (numberSites : Decimal.NumberCallSites) (numberCalls : Decimal.NumberCalls)
    (templateSites : Quoted.Template.CallSites) (templateCalls : Quoted.Template.Calls)
    (rootProgress : EmitRefines → ScanRefines → RootCompletes)
    (rootMemory : EmitRefines → ScanRefines → RootMemoryAgrees) : Refines lexerS3 shapeImage.toArtifact :=
  canonical_refines_of_joint vendor prepared numberSites numberCalls templateSites templateCalls rootProgress rootMemory

#print axioms semantic_rows_of_joint
#print axioms canonical_refines_of_joint
#print axioms scan_refines_of_calls
#print axioms canonical_refines_of_calls
end S4Shape.V2.ScanJoint
