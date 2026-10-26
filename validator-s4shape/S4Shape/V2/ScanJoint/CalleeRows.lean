import S4Shape.V2.ScanJoint.Literal
import S4Shape.V2.ScanJoint.NumberRefinement
import S4Shape.V2.ScanJoint.TemplateCalls

-- @ref LLP 0002.003#118-s4-the-route — the scan's remaining obligations are actual prepared calls and nested helper CallSites, with string returns and helper replay closed here.
namespace S4Shape.V2.ScanJoint

theorem literal_rows_of_callee_calls (prepared : PreparedCalls)
    (numberSites : Decimal.NumberCallSites) (numberCalls : Decimal.NumberCalls)
    (templateSites : Quoted.Template.CallSites)
    (templateCalls : Quoted.Template.Calls) : LiteralRows :=
  ⟨prepared,Decimal.number_invocation_of_callSites numberSites numberCalls,
    ⟨Quoted.StringLiteral.refusal_return_sites,
      fun _ => Quoted.Template.invocation_of_callSites templateSites templateCalls⟩⟩

#print axioms literal_rows_of_callee_calls
end S4Shape.V2.ScanJoint
