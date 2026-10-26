import S4Shape.V2.Prep.RootEmitOrigins
import S4Shape.V2.Prep.RootScanSource
import S4Shape.V2.Prep.ScanEmitSource
import S4Shape.V2.Prep.VendorClosed

-- @ref LLP 0002.003#118-s4-the-route — exact CallSites assembly over smaller named source rows; all prepared calls, repaired entry pairs and native continuations are constructed internally.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384

 theorem root_call_sites_of_origins
    (interface : SameInterface q) (lookups : PreparedLookups q)
    (trimmed : SourceSiteRow LaserFragment.fn_935 RootPre "trimmed_end" (SizeSiteFacts .trim LaserFragment.fn_935 []))
    (declaration : SourceSiteRow LaserFragment.fn_935 RootPre "declaration" (SizeSiteFacts .declaration LaserFragment.fn_935 []))
    (scan : RootScanOrigins)
    (emits : ∀ occurrence, occurrence ≠ .finalEof → RootEmitContextOrigins occurrence) :
    CallSites q (rootRow LaserFragment.fn_935) (Sync (fun a _ => rootWrites a) [])
      Lite.RootCall Lite.rootCallees (fun _ => True) :=
  root_call_sites_of_other_emit interface lookups trimmed declaration
    (root_scan_source_row_of_origins scan) (root_other_emit_of_context_origins emits)

 theorem scan_call_sites_of_emit_origins
    (interface : SameInterface q) (lookups : PreparedLookups q)
    (vendor : SourceSiteRow LaserFragment.fn_934 ScanPre "vendor_end" (SizeSiteFacts .vendor LaserFragment.fn_934 scanMutable))
    (ident : SourceSiteRow LaserFragment.fn_934 ScanPre "ident_end" (SizeSiteFacts .ident LaserFragment.fn_934 scanMutable))
    (number : SourceSiteRow LaserFragment.fn_934 ScanPre "number_overflows" (SizeSiteFacts .number LaserFragment.fn_934 scanMutable))
    (template : SourceSiteRow LaserFragment.fn_934 ScanPre "template_end"
      (fun a entry c => TemplateSiteFacts LaserFragment.fn_934 scanMutable a entry c (scanWritesFor a entry)))
    (emit : ScanEmitOrigins) :
    CallSites q Lite.scanRow (Sync scanWritesFor scanMutable) Lite.ScanCall Lite.scanCallees (fun _ => True) :=
  scan_call_sites_of_resources interface lookups ⟨vendor,ident,number,template,scan_emit_source_row emit⟩

 theorem lite_call_sites_of_resources (scan : ScanSourceResources) (root : RootSourceResources) :
    CallSites Lite.program (vendorRow) (Sync (fun _ _ _ => False) []) Bool
      (vendorCallees V2.shapeIdent) (fun _ => True) ∧
    CallSites Lite.program Lite.scanRow (Sync scanWritesFor scanMutable) Lite.ScanCall Lite.scanCallees (fun _ => True) ∧
    CallSites Lite.program (rootRow LaserFragment.fn_935) (Sync (fun a _ => rootWrites a) [])
      Lite.RootCall Lite.rootCallees (fun _ => True) :=
  ⟨lite_vendor_call_sites,
    scan_call_sites_of_resources Lite.interface lite_prepared_lookups scan,
    root_call_sites_of_resources Lite.interface lite_prepared_lookups root⟩

 theorem lite_prepared_rows_of_resources (scan : ScanSourceResources) (root : RootSourceResources) :
    PreparedSiteRows Lite.program LaserFragment.fn_949 VendorPre (fun _ _ _ => False) [] Bool
      (vendorCallees V2.shapeIdent) (fun _ => True) ∧
    PreparedSiteRows Lite.program LaserFragment.fn_934 ScanPre scanWritesFor scanMutable
      Lite.ScanCall Lite.scanCallees (fun _ => True) ∧
    PreparedSiteRows Lite.program LaserFragment.fn_935 RootPre (fun a _ => rootWrites a) []
      Lite.RootCall Lite.rootCallees (fun _ => True) :=
  ⟨lite_vendor_prepared_rows,
    scan_prepared_rows_of_resources Lite.interface lite_prepared_lookups scan,
    root_prepared_rows_of_resources Lite.interface lite_prepared_lookups root⟩

#print axioms root_call_sites_of_origins
#print axioms scan_call_sites_of_emit_origins
#print axioms lite_call_sites_of_resources
#print axioms lite_prepared_rows_of_resources
end S4Shape.Callee
