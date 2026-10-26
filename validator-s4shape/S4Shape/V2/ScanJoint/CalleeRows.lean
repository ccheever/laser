import S4Shape.V2.ScanJoint.Canonical
import S4Shape.V2.ScanJoint.TemplateCalls

-- @ref LLP 0002.003#118-s4-the-route — make the exact remaining callee and string-site integration obligations explicit.
namespace S4Shape.V2.ScanJoint

theorem literal_rows_of_callee_calls (prepared : PreparedCalls)
    (number : S4Shape.Callee.numberRow.Refines shapeProgram) (numberCalls : Decimal.NumberCalls)
    (stringReturns : Quoted.StringLiteral.RefusalReturnSites)
    (template : EmitRefines → S4Shape.Callee.templateRow.Refines shapeProgram)
    (templateCalls : EmitRefines → Quoted.Template.Calls) : LiteralRows :=
  ⟨prepared,Decimal.number_invocation number numberCalls,
    ⟨stringReturns,fun emit => Quoted.Template.invocation_of_calls (template emit) (templateCalls emit)⟩⟩

#print axioms literal_rows_of_callee_calls
end S4Shape.V2.ScanJoint
