import S4Shape.V2.ScanJoint.DecimalNumberCall
import S4Shape.Callee.LiteWire

-- @ref LLP 0002.003#118-s4-the-route — reuse round 3's unchanged number body and the closed threshold leaf, leaving only actual prepared call sites.
namespace S4Shape.V2.ScanJoint.Decimal
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open S4Shape.Callee

def NumberCallSites : Prop :=
  CallSites shapeProgram numberRow (Callee.Sync (fun _ _ _ => False) [])
    Unit LiteWire.numberCallees (fun _ => True)

theorem number_refines (sites : NumberCallSites) : numberRow.Refines shapeProgram := by
  let interface : SameInterface shapeProgram := ⟨layouts_eq,constants_eq,entry_eq⟩
  apply refines_of_bodyRows_callSites shapeProgram numberRow (Callee.Sync (fun _ _ _ => False) [])
    number_frozen (Round3.number_ordinary_rows interface)
    Unit LiteWire.numberCallees (fun _ => True) sites
  intro key _
  exact LiteWire.threshold_refines interface

theorem number_invocation_of_callSites (sites : NumberCallSites) (calls : NumberCalls) :
    NumberInvocation :=
  number_invocation (number_refines sites) calls

#print axioms number_refines
#print axioms number_invocation_of_callSites
end S4Shape.V2.ScanJoint.Decimal
