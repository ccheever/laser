import S4Shape.V2.ScanJoint.DecimalAfterCall

-- @ref LLP 0002.003#118-s4-the-route — the decimal route consumes exactly the unchanged number helper and its prepared-call relation.
namespace S4Shape.V2.ScanJoint.Decimal
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer

theorem decimal_of_number_invocation (emit : EmitRefines) (emits : EmitCalls) (number : NumberInvocation) :
    Route ScanProgress.Decimal := decimal emit emits (exponent_tail_of_invocation emit emits number)

/-- Unlike the identifier representative, these two number obligations are
additional open callee obligations, not supplied as closed by the lane brief. -/
theorem decimal_of_number_calls (number : S4Shape.Callee.numberRow.Refines shapeProgram) (calls : NumberCalls)
    (emit : EmitRefines) (emits : EmitCalls) : Route ScanProgress.Decimal :=
  decimal_of_number_invocation emit emits (number_invocation number calls)

#print axioms decimal_of_number_invocation
#print axioms decimal_of_number_calls
end S4Shape.V2.ScanJoint.Decimal
