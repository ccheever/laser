import S4Shape.V2.Prep.SourceFamilies
import S4Shape.V2.Prep.VendorSource

/-!
[inferred] Exact CallSites assemblies consume source-only admission facts.
All real preparations, repaired EntryPairs, caller policies, checked returns,
write inclusion and resumed Sync are constructed, with unchanged caller inputs.
-- @ref LLP 0002.003#118-s4-the-route — assemble vendor, scan and root call rows through call_sites_of_family_of_prep_rows.
-/
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 3000000
set_option maxRecDepth 16384

theorem root_prepared_rows_of_source
    (interface : SameInterface q) (lookups : PreparedLookups q) (sourceCalls : RootSourceCalls) :
    PreparedSiteRows q LaserFragment.fn_935 RootPre (fun a _ => rootWrites a) []
      Lite.RootCall Lite.rootCallees (fun _ => True) := by
  intro i c d paired call
  obtain ⟨count,reached⟩ := paired.reached
  obtain ⟨key,facts⟩ := sourceCalls i.af i.frozen c count i.pre reached paired.frozenEffect.1 paired.frozenEffect.2.1 call
  obtain ⟨_,source,tokens,pool⟩ := sync_root_resources i paired
  have footprint := root_variant_footprint interface i
  refine ⟨key,trivial,?_⟩
  cases key with
  | trimmed => exact size_site_data .trim interface lookups.trimmed i paired source pool (by decide) (by decide) footprint facts
  | declaration => exact size_site_data .declaration interface lookups.declaration i paired source pool (by decide) (by decide) footprint facts
  | «at» =>
    exact at_site_data_of_inputs interface lookups.atCall i paired source (by decide) (by decide) footprint facts
  | scan =>
    obtain ⟨s,start,finish,available,site,rest,tail,ready,inputs,badRead,endRead,startRead,pending,restEq,nonempty⟩ := facts.resources
    exact root_scan_site_data interface lookups.scan i paired s start finish available ready inputs badRead endRead startRead pending tail nonempty restEq
  | emit => exact emit_site_data_of_facts .root interface lookups.emit i paired footprint (by intro impossible; cases impossible) tokens facts

theorem scan_prepared_rows_of_source
    (interface : SameInterface q) (lookups : PreparedLookups q) (sourceCalls : ScanSourceCalls) :
    PreparedSiteRows q LaserFragment.fn_934 ScanPre scanWritesFor scanMutable
      Lite.ScanCall Lite.scanCallees (fun _ => True) := by
  intro i c d paired call
  obtain ⟨count,reached⟩ := paired.reached
  obtain ⟨key,facts⟩ := sourceCalls i.af i.frozen c count i.pre reached paired.frozenEffect.1 paired.frozenEffect.2.1 call
  obtain ⟨source,tokens,pool⟩ := sync_scan_resources i paired
  have footprint := scan_variant_footprint i
  refine ⟨key,trivial,?_⟩
  cases key with
  | «at» =>
    exact at_site_data_of_syntax interface lookups.atCall i paired (scan_oldActivation i.entries.frozenReady)
      scan_frozen source (by decide) (by decide) footprint facts
  | vendor => exact size_site_data .vendor interface lookups.vendor i paired source pool (by decide) (by decide) footprint facts
  | ident => exact size_site_data .ident interface lookups.ident i paired source pool (by decide) (by decide) footprint facts
  | number => exact size_site_data .number interface lookups.number i paired source pool (by decide) (by decide) footprint facts
  | template => exact template_site_data_of_facts interface lookups.template i paired source tokens (by decide) (by decide) (by decide) footprint facts
  | punct =>
    exact punct_site_data_of_syntax interface lookups.punct i paired (scan_oldActivation i.entries.frozenReady)
      scan_frozen (by decide) footprint facts
  | emit => exact emit_site_data_of_facts .scan interface lookups.emit i paired footprint (by intro _; decide) tokens facts

theorem root_call_sites_of_source
    (interface : SameInterface q) (lookups : PreparedLookups q) (sourceCalls : RootSourceCalls) :
    CallSites q ⟨LaserFragment.fn_935,LaserFragment.fn_935,RootPre,(fun a _ => rootWrites a),[]⟩
      (Sync (fun a _ => rootWrites a) []) Lite.RootCall Lite.rootCallees (fun _ => True) :=
  root_call_sites_of_prep_rows _ _ _ (root_prepared_rows_of_source interface lookups sourceCalls)

theorem scan_call_sites_of_source
    (interface : SameInterface q) (lookups : PreparedLookups q) (sourceCalls : ScanSourceCalls) :
    CallSites q Lite.scanRow (Sync scanWritesFor scanMutable) Lite.ScanCall Lite.scanCallees (fun _ => True) :=
  scan_call_sites_of_prep_rows _ _ _ (scan_prepared_rows_of_source interface lookups sourceCalls)

theorem lite_prepared_rows (scan : ScanSourceCalls) (root : RootSourceCalls) :
    PreparedSiteRows Lite.program LaserFragment.fn_949 VendorPre (fun _ _ _ => False) [] Bool (vendorCallees V2.shapeIdent) (fun _ => True) ∧
    PreparedSiteRows Lite.program LaserFragment.fn_934 ScanPre scanWritesFor scanMutable Lite.ScanCall Lite.scanCallees (fun _ => True) ∧
    PreparedSiteRows Lite.program LaserFragment.fn_935 RootPre (fun a _ => rootWrites a) [] Lite.RootCall Lite.rootCallees (fun _ => True) :=
  ⟨vendor_prepared_rows Lite.interface Lite.at_exact Lite.ident_exact,
    scan_prepared_rows_of_source Lite.interface lite_prepared_lookups scan,
    root_prepared_rows_of_source Lite.interface lite_prepared_lookups root⟩

#print axioms root_call_sites_of_source
#print axioms scan_call_sites_of_source
#print axioms lite_prepared_rows
end S4Shape.Callee
