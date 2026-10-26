import S4Shape.V2.ScanJoint.SitesExecuteIdentifier

-- @ref LLP 0002.003#118-s4-the-route — assemble all joint scan routes from closed endpoint, number and template execution, retaining only actual emit execution.
namespace S4Shape.V2.ScanJoint.Sites
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer

 theorem execution_rows (emits : EmitExecution) : Rows where
  identifier := fun emit ident => Identifier.identifier_route_of_execution vendor_refines
    { slash := Identifier.slash_entry
      vendor := vendor_execution
      positive := Identifier.positive_of_calls_of_execution emits ident_execution
      punctuation := fun emit => Identifier.punctuation_of_body
        (Identifier.punct_body_of_invocation_of_execution emit emits Identifier.punct_invocation) }
    emit ident
  decimal := fun emit => Decimal.decimal_of_number_invocation_of_execution emit emits number_invocation
  quoted := fun emit => Quoted.quoted {
    stringLiteral := Quoted.StringLiteral.string_of_loop_of_execution emit emits
      (Quoted.StringLiteral.loop_of_body (Quoted.StringLiteral.body_of_refusal
        (Quoted.StringLiteral.refusal_of_sites Quoted.StringLiteral.refusal_return_sites)))
    template := Quoted.Template.template_of_call_tail
      (Quoted.Template.call_tail_of_invocation_of_execution emit emits template_invocation)
    color := Quoted.Color.color_of_post_of_execution emit emits Quoted.Color.post_replay }

 theorem scan_refines_of_emit_execution (emit : EmitExecution) : ScanRefines :=
  scanRefines (execution_rows emit) emit_refines ident_refines

 theorem canonical_refines_of_emit_execution (emit : EmitExecution)
    (rootProgress : EmitRefines → ScanRefines → RootCompletes)
    (rootMemory : EmitRefines → ScanRefines → RootMemoryAgrees) : Refines lexerS3 shapeImage.toArtifact :=
  lexer_shape_refines_of_rows
    ⟨scanProgress (execution_rows emit),scanValues (execution_rows emit),
      scanMemory (execution_rows emit),rootProgress,rootMemory⟩

#print axioms scan_refines_of_emit_execution
#print axioms canonical_refines_of_emit_execution
end S4Shape.V2.ScanJoint.Sites
