import S4Shape.V2.Prep.VendorClosed
import S4Shape.Callee.ClosedInternal

-- @ref LLP 0002.003#118-s4-the-route — instantiate the unchanged vendor replay and its closed source call sites for the literal V2 program.
namespace S4Shape.V2.ScanJoint.Sites
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open S4Shape.Callee

theorem interface : SameInterface shapeProgram :=
  ⟨layouts_eq, constants_eq, entry_eq⟩

theorem vendor_call_sites :
    CallSites shapeProgram vendorRow (Callee.Sync (fun _ _ _ => False) []) Bool
      (vendorCallees shapeIdent) (fun _ => True) :=
  Callee.vendor_call_sites interface (by rfl) (by rfl)

theorem vendor_refines : Callee.VendorRefines shapeProgram := by
  apply vendor_refines_of_rows shapeProgram interface (by rfl) shapeIdent ident_refines
    (Callee.Sync (fun _ _ _ => False) [])
  · exact Round3.vendor_ordinary_rows interface
  · exact vendor_call_sites

#print axioms vendor_call_sites
#print axioms vendor_refines
end S4Shape.V2.ScanJoint.Sites
