import S4Shape.V2.ScanJoint.SitesTemplateInvocation

-- @ref LLP 0002.003#118-s4-the-route — assemble canonical V2 scan refinement from closed source and helper invocations, leaving only vendor, ident and emit caller admissions.
namespace S4Shape.V2.ScanJoint.Sites
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer

theorem literal_rows_of_prepared (prepared : PreparedCalls) : LiteralRows :=
  ⟨prepared,number_invocation,⟨Quoted.StringLiteral.refusal_return_sites,fun _ => template_invocation⟩⟩

theorem scan_refines_of_prepared (prepared : PreparedCalls) : ScanRefines :=
  scanRefines_of_subrows vendor_refines (literal_rows_of_prepared prepared) emit_refines ident_refines

theorem canonical_refines_of_prepared (prepared : PreparedCalls)
    (rootProgress : EmitRefines → ScanRefines → RootCompletes)
    (rootMemory : EmitRefines → ScanRefines → RootMemoryAgrees) : Refines lexerS3 shapeImage.toArtifact :=
  lexer_shape_refines_of_rows
    ⟨scanProgress_of_subrows vendor_refines (literal_rows_of_prepared prepared),
      scanValues_of_subrows vendor_refines (literal_rows_of_prepared prepared),
      scanMemory_of_subrows vendor_refines (literal_rows_of_prepared prepared),rootProgress,rootMemory⟩

theorem scan_refines_of_three_calls
    (vendorCalls : Identifier.VendorCalls) (identCalls : Identifier.IdentCalls) (emitCalls : EmitCalls) : ScanRefines :=
  scan_refines_of_prepared ⟨vendorCalls,identCalls,emitCalls⟩

#print axioms scan_refines_of_prepared
#print axioms canonical_refines_of_prepared
end S4Shape.V2.ScanJoint.Sites
