import S4Shape.V2.ScanJoint.ColorClosed
import S4Shape.V2.ScanJoint.StringTail
import S4Shape.V2.ScanJoint.StringFailure
import S4Shape.V2.ScanJoint.TemplateTail

-- @ref LLP 0002.003#115-for-ccheever — retain only string return-site classification and the template call after closing their scalar and loop joins.
namespace S4Shape.V2.ScanJoint.Quoted
structure Residual : Prop where
  stringReturns : StringLiteral.RefusalReturnSites
  template : S4Shape.V2.EmitRefines → Template.Invocation

def Residual.remaining (rows : Residual) (emits : EmitCalls) : Remaining :=
  ⟨fun emit => StringLiteral.string_of_loop emit emits (StringLiteral.loop_of_body (StringLiteral.body_of_refusal (StringLiteral.refusal_of_sites rows.stringReturns))),fun emit => Template.template_of_call_tail (Template.call_tail_of_invocation emit emits (rows.template emit))⟩
end S4Shape.V2.ScanJoint.Quoted
