import S4Shape.V2.Prep.ScanSourceAssembly
import S4Shape.V2.Prep.ScanQuotedRoute

-- @ref LLP 0002.003#118-s4-the-route — close the five frozen scan source rows and literal-program call sites through one globally covered S3 execution.
namespace S4Shape.Callee.ScanCoverage
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Scan ScanSplit
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000

theorem source_quoted : QuotedSource := by
  intro a entry initial start finish available entryReady ready inputs
  exact Quoted.covered (ordinary := accept_ordinary) a (helper_summaries a) initial start finish available
    (template_admission entryReady ready inputs)
    (Commit.covered a (helper_summaries a) initial start finish available accept_ordinary
      (emit_admission entryReady ready inputs))

theorem routes : RouteSources := routes_of_quoted source_quoted

theorem scan_source_resources : ScanSourceResources := source_resources routes

theorem vendor_source_row :
    SourceSiteRow LaserFragment.fn_934 ScanPre "vendor_end"
      (SizeSiteFacts .vendor LaserFragment.fn_934 scanMutable) := scan_source_resources.vendor

theorem ident_source_row :
    SourceSiteRow LaserFragment.fn_934 ScanPre "ident_end"
      (SizeSiteFacts .ident LaserFragment.fn_934 scanMutable) := scan_source_resources.ident

theorem number_source_row :
    SourceSiteRow LaserFragment.fn_934 ScanPre "number_overflows"
      (SizeSiteFacts .number LaserFragment.fn_934 scanMutable) := scan_source_resources.number

theorem template_source_row :
    SourceSiteRow LaserFragment.fn_934 ScanPre "template_end"
      (fun a entry c => TemplateSiteFacts LaserFragment.fn_934 scanMutable a entry c (scanWritesFor a entry)) :=
  scan_source_resources.template

theorem emit_source_row :
    SourceSiteRow LaserFragment.fn_934 ScanPre "emit"
      (fun a entry c => EmitSiteFacts .scan a entry c (scanWritesFor a entry)) := scan_source_resources.emit

/-- Supplies the conclusion of SourceAssembly.scan_call_sites_of_emit_origins
without any source-row or emit-origin premise. -/
theorem scan_call_sites (interface : SameInterface q) (lookups : PreparedLookups q) :
    CallSites q Lite.scanRow (Callee.Sync scanWritesFor scanMutable) Lite.ScanCall Lite.scanCallees (fun _ => True) :=
  call_sites routes interface lookups

theorem literal_scan_call_sites :
    CallSites Lite.program Lite.scanRow (Callee.Sync scanWritesFor scanMutable) Lite.ScanCall Lite.scanCallees (fun _ => True) :=
  scan_call_sites Lite.interface lite_prepared_lookups

theorem literal_scan_prepared_rows :
    PreparedSiteRows Lite.program LaserFragment.fn_934 ScanPre scanWritesFor scanMutable
      Lite.ScanCall Lite.scanCallees (fun _ => True) :=
  scan_prepared_rows_of_resources Lite.interface lite_prepared_lookups scan_source_resources

#print axioms scan_source_resources
#print axioms vendor_source_row
#print axioms ident_source_row
#print axioms number_source_row
#print axioms template_source_row
#print axioms emit_source_row
#print axioms scan_call_sites
#print axioms literal_scan_call_sites
#print axioms literal_scan_prepared_rows
end S4Shape.Callee.ScanCoverage
