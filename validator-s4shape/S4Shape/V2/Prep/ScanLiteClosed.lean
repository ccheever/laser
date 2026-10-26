import S4Shape.V2.Prep.ScanClosed
import S4Shape.V2.Prep.ScanTemplateClosed
import S4Shape.V2.ScanJoint.SitesNumber

-- @ref LLP 0002.003#118-s4-the-route — wire all closed scan and nested helper call sites into the literal V2-lite scan refinement, leaving only independently owned root rows.
namespace S4Shape.Callee.ScanCoverage
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare

 theorem literal_scan_sites : LiteWire.ScanCallSites :=
  ⟨V2.ScanJoint.Sites.lite_number_call_sites,V2.ScanJoint.Sites.lite_template_call_sites,literal_scan_call_sites⟩

 theorem literal_scan_refines : ScanRefines Lite.program LaserFragment.fn_934 :=
  LiteWire.scan_refines lite_vendor_call_sites literal_scan_sites

 theorem literal_root_refines_of_resources (root : RootSourceResources) :
    RootRefines Lite.program LaserFragment.fn_935 :=
  LiteWire.lex_spans_refines lite_vendor_call_sites literal_scan_sites
    (root_call_sites_of_resources Lite.interface lite_prepared_lookups root)

#print axioms literal_scan_sites
#print axioms literal_scan_refines
#print axioms literal_root_refines_of_resources
end S4Shape.Callee.ScanCoverage
