import S4Shape.V2.ScanJoint.SitesNumber
import S4Shape.V2.ScanJoint.Canonical
import S4Shape.V2.Prep.ScanClosed
import S4Shape.V2.Prep.ScanTemplateClosed

-- @ref LLP 0002.003#118-s4-the-route — substitute the closed vendor, number-site and template-site proofs into canonical V2 assembly while retaining exact heterogeneous caller and template obligations.
namespace S4Shape.V2.ScanJoint.Sites
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer

theorem scan_refines_of_remaining (prepared : PreparedCalls)
    (numberCalls : Decimal.NumberCalls) (templateCalls : Quoted.Template.Calls) : ScanRefines :=
  scan_refines_of_calls vendor_refines prepared number_call_sites numberCalls template_call_sites templateCalls

theorem canonical_refines_of_remaining (prepared : PreparedCalls)
    (numberCalls : Decimal.NumberCalls) (templateCalls : Quoted.Template.Calls)
    (rootProgress : EmitRefines → ScanRefines → RootCompletes)
    (rootMemory : EmitRefines → ScanRefines → RootMemoryAgrees) : Refines lexerS3 shapeImage.toArtifact :=
  canonical_refines_of_calls vendor_refines prepared number_call_sites numberCalls template_call_sites templateCalls
    rootProgress rootMemory

/-- The exact remaining scan work, split into the five actual heterogeneous
caller preparation/resumption relations rather than source resource rows. -/
theorem scan_refines_of_five_calls
    (vendorCalls : Identifier.VendorCalls) (identCalls : Identifier.IdentCalls) (emitCalls : EmitCalls)
    (numberCalls : Decimal.NumberCalls) (templateCalls : Quoted.Template.Calls) : ScanRefines :=
  scan_refines_of_remaining ⟨vendorCalls,identCalls,emitCalls⟩ numberCalls templateCalls

theorem canonical_refines_of_five_calls
    (vendorCalls : Identifier.VendorCalls) (identCalls : Identifier.IdentCalls) (emitCalls : EmitCalls)
    (numberCalls : Decimal.NumberCalls) (templateCalls : Quoted.Template.Calls)
    (rootProgress : EmitRefines → ScanRefines → RootCompletes)
    (rootMemory : EmitRefines → ScanRefines → RootMemoryAgrees) : Refines lexerS3 shapeImage.toArtifact :=
  canonical_refines_of_remaining ⟨vendorCalls,identCalls,emitCalls⟩ numberCalls templateCalls rootProgress rootMemory

#print axioms scan_refines_of_remaining
#print axioms canonical_refines_of_remaining
#print axioms scan_refines_of_five_calls
#print axioms canonical_refines_of_five_calls
end S4Shape.V2.ScanJoint.Sites
