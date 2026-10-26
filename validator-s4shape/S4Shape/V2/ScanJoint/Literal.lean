import S4Shape.V2.ScanJoint.IdentifierClosed
import S4Shape.V2.ScanJoint.DecimalClosed
import S4Shape.V2.ScanJoint.QuotedResidual

-- @ref LLP 0002.003#118-s4-the-route — assemble all three scan fields over the same remaining literal sub-rows and named vendor refinement.
namespace S4Shape.V2.ScanJoint
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer

/-- Internal route assembly data. CalleeRows constructs this from prepared
calls and nested helper CallSites, closing the string return classification. -/
structure LiteralRows : Prop where
  calls : PreparedCalls
  number : Decimal.NumberInvocation
  quoted : Quoted.Residual

def LiteralRows.routes (vendor : S4Shape.Callee.VendorRefines shapeProgram) (rows : LiteralRows) : Rows where
  identifier := identifier vendor rows.calls
  decimal := fun emit => Decimal.decimal_of_number_invocation emit rows.calls.emit rows.number
  quoted := fun emit => Quoted.quoted ((rows.quoted.remaining rows.calls.emit).subrows.rows rows.calls.emit emit)

theorem LiteralRows.of_number_calls (prepared : PreparedCalls)
    (number : S4Shape.Callee.numberRow.Refines shapeProgram) (numberCalls : Decimal.NumberCalls)
    (quoted : Quoted.Residual) : LiteralRows :=
  ⟨prepared,Decimal.number_invocation number numberCalls,quoted⟩

theorem scanProgress_of_subrows (vendor : S4Shape.Callee.VendorRefines shapeProgram) (rows : LiteralRows)
    (emit : EmitRefines) (ident : IdentRefines) : Completes LaserFragment.fn_934 shapeScan ScanPre :=
  scanProgress (rows.routes vendor) emit ident

theorem scanValues_of_subrows (vendor : S4Shape.Callee.VendorRefines shapeProgram) (rows : LiteralRows)
    (emit : EmitRefines) (ident : IdentRefines) : ValuesAgree LaserFragment.fn_934 shapeScan ScanPre :=
  scanValues (rows.routes vendor) emit ident

theorem scanMemory_of_subrows (vendor : S4Shape.Callee.VendorRefines shapeProgram) (rows : LiteralRows)
    (emit : EmitRefines) (ident : IdentRefines) :
    MemoryAgrees LaserFragment.fn_934 shapeScan ScanPre scanWritesFor scanMutable :=
  scanMemory (rows.routes vendor) emit ident

theorem scanRefines_of_subrows (vendor : S4Shape.Callee.VendorRefines shapeProgram) (rows : LiteralRows)
    (emit : EmitRefines) (ident : IdentRefines) :
    FunctionRefines LaserFragment.fn_934 shapeScan ScanPre scanWritesFor scanMutable :=
  scanRefines (rows.routes vendor) emit ident

#print axioms scanProgress_of_subrows
#print axioms scanValues_of_subrows
#print axioms scanMemory_of_subrows
#print axioms scanRefines_of_subrows
end S4Shape.V2.ScanJoint
