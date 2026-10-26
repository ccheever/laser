import S4Shape.V2.ScanJoint.IdentDirect
import S4Shape.V2.ScanJoint.PunctInvoke
import S4Shape.V2.ScanJoint.Slash
import S4Shape.V2.ScanJoint.Assembly

-- @ref LLP 0002.003#118-s4-the-route — close the representative route once, with prepared calls supplied by the callee lanes.
namespace S4Shape.V2.ScanJoint
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer

/-- These are call admission/resumption relations, not lexical route or
execution hypotheses. The joint proof executes the scalar bodies and calls. -/
structure PreparedCalls : Prop where
  vendor : Identifier.VendorCalls
  ident : Identifier.IdentCalls
  emit : EmitCalls

theorem identifier (vendor : S4Shape.Callee.VendorRefines shapeProgram)
    (calls : PreparedCalls) (emit : EmitRefines) (ident : IdentRefines) :
    Route ScanProgress.Identifier := by
  apply Identifier.identifier_route vendor
    { slash := Identifier.slash_entry
      vendor := calls.vendor
      positive := Identifier.positive_of_calls calls.emit calls.ident
      punctuation := fun emit => Identifier.punctuation_of_body
        (Identifier.punct_body_of_invocation emit calls.emit Identifier.punct_invocation) }
    emit ident

/-- Only decimal and quoted lexical routes remain. Prepared-call and vendor
refinement obligations are kept separate from the remaining scan routes. -/
structure RemainingRoutes : Prop where
  decimal : EmitRefines → Route ScanProgress.Decimal
  quoted : EmitRefines → Route ScanProgress.Quoted

def rows_of_identifier (vendor : S4Shape.Callee.VendorRefines shapeProgram)
    (calls : PreparedCalls) (remaining : RemainingRoutes) : Rows where
  identifier := identifier vendor calls
  decimal := remaining.decimal
  quoted := remaining.quoted

theorem scan_refines_of_identifier (vendor : S4Shape.Callee.VendorRefines shapeProgram)
    (calls : PreparedCalls) (remaining : RemainingRoutes) (emit : EmitRefines) (ident : IdentRefines) :
    FunctionRefines LaserFragment.fn_934 shapeScan ScanPre scanWritesFor scanMutable :=
  scanRefines (rows_of_identifier vendor calls remaining) emit ident

#print axioms identifier
#print axioms scan_refines_of_identifier
end S4Shape.V2.ScanJoint
