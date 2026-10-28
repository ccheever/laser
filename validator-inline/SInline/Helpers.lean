import SInline.Ident.AtPrepare
import S4Shape.Callee.Emit
import S4Shape.Callee.Ident
import S4Shape.Callee.LiteWireLeaves
import S4Shape.Callee.ClosedInternal
import S4Shape.V2.Prep.ScanTemplateClosed
import S4Shape.V2.ScanJoint.SitesNumber
import S4Shape.V2.ScanJoint.SitesVendor

-- @ref LLP 0002.003#118-s4-the-route — instantiate the existing program-parametric helper refinements under the new caller bodies.
namespace SInline.Helpers
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open S4Shape.Callee
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000

 theorem interface : SameInterface inlineProgram := Ident.Primitive.interface
 theorem at_lookup : inlineProgram.function "at" = .ok LaserFragment.fn_944 := rfl
 theorem ident_lookup : inlineProgram.function "ident_end" = .ok S4Shape.V2.shapeIdent := rfl
 theorem threshold_lookup : inlineProgram.function "threshold_digit" = .ok LaserFragment.fn_937 := rfl
 theorem frame_lookup : inlineProgram.function "frame" = .ok LaserFragment.fn_946 := rfl

 theorem at_refines : AtRefines inlineProgram := S4Shape.Callee.at_refines interface at_lookup
 theorem emit_refines : EmitRefines inlineProgram S4Shape.V2.shapeEmit :=
   S4Shape.Callee.EmitProof.emit_refines inlineProgram interface
 theorem ident_refines : IdentRefines inlineProgram S4Shape.V2.shapeIdent :=
   S4Shape.Callee.IdentProof.ident_refines inlineProgram interface at_lookup
 theorem punct_refines : punctRow.Refines inlineProgram := LiteWire.punct_refines interface
 theorem trimmed_refines : trimmedRow.Refines inlineProgram := LiteWire.trimmed_refines interface
 theorem declaration_refines : declarationRow.Refines inlineProgram := LiteWire.declaration_refines interface
 theorem threshold_refines : LiteWire.thresholdRow.Refines inlineProgram := LiteWire.threshold_refines interface
 theorem frame_refines : LiteWire.frameRow.Refines inlineProgram := LiteWire.frame_refines interface

 theorem number_refines : numberRow.Refines inlineProgram := by
   apply refines_of_bodyRows_callSites inlineProgram numberRow (S4Shape.Callee.Sync (fun _ _ _ => False) [])
     number_frozen (Round3.number_ordinary_rows interface) Unit LiteWire.numberCallees (fun _ => True)
     (ScanNumberSites.call_sites interface threshold_lookup)
   intro key _
   exact threshold_refines

 theorem template_refines : templateRow.Refines inlineProgram := by
   apply refines_of_bodyRows_callSites inlineProgram templateRow (S4Shape.Callee.Sync templateWrites [])
     template_frozen (Round3.template_ordinary_rows interface) Bool LiteWire.templateCallees (fun _ => True)
     (ScanTemplateSites.template_call_sites interface at_lookup frame_lookup)
   intro key _
   cases key
   · exact at_refines
   · exact frame_refines

 theorem vendor_refines : VendorRefines inlineProgram := by
   apply vendor_refines_of_rows inlineProgram interface at_lookup S4Shape.V2.shapeIdent ident_refines
     (S4Shape.Callee.Sync (fun _ _ _ => False) [])
   · exact Round3.vendor_ordinary_rows interface
   · exact S4Shape.Callee.vendor_call_sites interface at_lookup ident_lookup

#print axioms number_refines
#print axioms template_refines
#print axioms vendor_refines
end SInline.Helpers
