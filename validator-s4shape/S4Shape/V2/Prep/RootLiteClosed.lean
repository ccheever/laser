import S4Shape.V2.Prep.RootClosed
import S4Shape.Callee.LiteWirePrep

-- @ref LLP 0002.003#118-s4-the-route — eliminate the V2-lite root and vendor hypotheses, leaving exactly the scan call-site bundle.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
set_option backward.isDefEq.respectTransparency false

theorem lite_wire_root_call_sites_closed : LiteWire.RootCallSites := lite_root_call_sites_closed

theorem lite_wire_vendor_and_root_call_sites_closed : LiteWire.VendorCallSites ∧ LiteWire.RootCallSites :=
  ⟨lite_vendor_call_sites,lite_wire_root_call_sites_closed⟩

theorem lite_root_function_refines_of_scan_call_sites (scan : LiteWire.ScanCallSites) :
    RootFunctionRefines Lite.program LaserFragment.fn_935 :=
  LiteWire.root_function_refines lite_vendor_call_sites scan lite_wire_root_call_sites_closed

theorem lite_root_refines_of_scan_call_sites (scan : LiteWire.ScanCallSites) :
    RootRefines Lite.program LaserFragment.fn_935 :=
  LiteWire.lex_spans_refines lite_vendor_call_sites scan lite_wire_root_call_sites_closed

#print axioms lite_wire_root_call_sites_closed
#print axioms lite_root_function_refines_of_scan_call_sites
#print axioms lite_root_refines_of_scan_call_sites
end S4Shape.Callee
