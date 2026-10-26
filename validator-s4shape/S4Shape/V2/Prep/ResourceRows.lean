import S4Shape.V2.Prep.ByteRows
import S4Shape.V2.Prep.Assemblies

-- @ref LLP 0002.003#118-s4-the-route — assemble complete call sites from nine separately named source resource rows; byte sites and vendor admission are closed.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 3000000
set_option maxRecDepth 16384

/-- Original caller precondition and a source prefix only. No target, prepared
pair, resumed state, callee execution, or budget is an admission premise. -/
def SourceSiteRow (caller : Function) (P : EntryInput → Config → Prop) (name : Name)
    (facts : EntryInput → Config → Config → Prop) : Prop :=
  ∀ (a : EntryInput) (entry c : Config) count, P a entry →
    Steps lexerS3 count {entry with todo := .stmt caller.body :: entry.todo} c →
    c.frame = entry.frame → c.callers = entry.callers →
    ∀ dst args site rest, c.todo = .stmt (.call dst name args site) :: rest → facts a entry c

structure RootSourceResources : Prop where
  trimmed : SourceSiteRow LaserFragment.fn_935 RootPre "trimmed_end" (SizeSiteFacts .trim LaserFragment.fn_935 [])
  declaration : SourceSiteRow LaserFragment.fn_935 RootPre "declaration" (SizeSiteFacts .declaration LaserFragment.fn_935 [])
  scan : SourceSiteRow LaserFragment.fn_935 RootPre "scan_line" ScanSiteFacts
  emit : SourceSiteRow LaserFragment.fn_935 RootPre "emit" (fun a entry c => EmitSiteFacts .root a entry c (rootWrites a))

structure ScanSourceResources : Prop where
  vendor : SourceSiteRow LaserFragment.fn_934 ScanPre "vendor_end" (SizeSiteFacts .vendor LaserFragment.fn_934 scanMutable)
  ident : SourceSiteRow LaserFragment.fn_934 ScanPre "ident_end" (SizeSiteFacts .ident LaserFragment.fn_934 scanMutable)
  number : SourceSiteRow LaserFragment.fn_934 ScanPre "number_overflows" (SizeSiteFacts .number LaserFragment.fn_934 scanMutable)
  template : SourceSiteRow LaserFragment.fn_934 ScanPre "template_end" (fun a entry c => TemplateSiteFacts LaserFragment.fn_934 scanMutable a entry c (scanWritesFor a entry))
  emit : SourceSiteRow LaserFragment.fn_934 ScanPre "emit" (fun a entry c => EmitSiteFacts .scan a entry c (scanWritesFor a entry))

 theorem callPolicy_name (accepted : callPolicyAllowed caller mutable names ⟨dst,name,args,site⟩ = true) : name ∈ names := by
  have member : names.contains name = true := by
    have all : names.contains name = true ∧ destinationsPrivate caller mutable ⟨dst,name,args,site⟩ = true ∧
        destinationsTyped caller ⟨dst,name,args,site⟩ = true := by
      simpa only [callPolicyAllowed,Bool.and_eq_true,and_assoc] using accepted
    exact all.1
  simpa using member

 theorem root_prepared_rows_of_resources
    (interface : SameInterface q) (lookups : PreparedLookups q) (resources : RootSourceResources) :
    PreparedSiteRows q LaserFragment.fn_935 RootPre (fun a _ => rootWrites a) [] Lite.RootCall Lite.rootCallees (fun _ => True) := by
  intro i c d paired call
  obtain ⟨dst,name,args,site,rest,pending⟩ := call
  have policy := (root_call_policy_syntax i paired pending).1
  have names := callPolicy_name policy
  obtain ⟨count,reached⟩ := paired.reached
  have source := (sync_root_resources i paired).2.1
  have pool := (sync_root_resources i paired).2.2.2
  have tokens := (sync_root_resources i paired).2.2.1
  have footprint := root_variant_footprint interface i
  simp only [rootCallNames,List.mem_cons,List.not_mem_nil,or_false] at names
  rcases names with rfl | rfl | rfl | rfl | rfl
  · refine ⟨.trimmed,trivial,?_⟩
    exact size_site_data .trim interface lookups.trimmed i paired source pool (by decide) (by decide) footprint
      (resources.trimmed i.af i.frozen c count i.pre reached paired.frozenEffect.1 paired.frozenEffect.2.1 _ _ _ _ pending)
  · exact ⟨.at,trivial,root_at_prepared_site interface lookups.atCall i paired pending⟩
  · refine ⟨.declaration,trivial,?_⟩
    exact size_site_data .declaration interface lookups.declaration i paired source pool (by decide) (by decide) footprint
      (resources.declaration i.af i.frozen c count i.pre reached paired.frozenEffect.1 paired.frozenEffect.2.1 _ _ _ _ pending)
  · have facts := resources.scan i.af i.frozen c count i.pre reached paired.frozenEffect.1 paired.frozenEffect.2.1 _ _ _ _ pending
    obtain ⟨s,start,finish,available,site',rest',tail,ready,inputs,badRead,endRead,startRead,pending',restEq,nonempty⟩ := facts.resources
    exact ⟨.scan,trivial,root_scan_site_data interface lookups.scan i paired s start finish available ready inputs badRead endRead startRead pending' tail nonempty restEq⟩
  · refine ⟨.emit,trivial,?_⟩
    exact emit_site_data_of_facts .root interface lookups.emit i paired footprint (by intro impossible; cases impossible) tokens
      (resources.emit i.af i.frozen c count i.pre reached paired.frozenEffect.1 paired.frozenEffect.2.1 _ _ _ _ pending)

 theorem scan_prepared_rows_of_resources
    (interface : SameInterface q) (lookups : PreparedLookups q) (resources : ScanSourceResources) :
    PreparedSiteRows q LaserFragment.fn_934 ScanPre scanWritesFor scanMutable Lite.ScanCall Lite.scanCallees (fun _ => True) := by
  intro i c d paired call
  obtain ⟨dst,name,args,site,rest,pending⟩ := call
  have names := callPolicy_name (scan_call_policy_syntax i paired pending).1
  obtain ⟨count,reached⟩ := paired.reached
  obtain ⟨source,tokens,pool⟩ := sync_scan_resources i paired
  have footprint := scan_variant_footprint i
  simp only [scanCallNames,List.mem_cons,List.not_mem_nil,or_false] at names
  rcases names with rfl | rfl | rfl | rfl | rfl | rfl | rfl
  · exact ⟨.at,trivial,scan_at_prepared_site interface lookups.atCall i paired pending⟩
  · refine ⟨.vendor,trivial,?_⟩
    exact size_site_data .vendor interface lookups.vendor i paired source pool (by decide) (by decide) footprint
      (resources.vendor i.af i.frozen c count i.pre reached paired.frozenEffect.1 paired.frozenEffect.2.1 _ _ _ _ pending)
  · refine ⟨.ident,trivial,?_⟩
    exact size_site_data .ident interface lookups.ident i paired source pool (by decide) (by decide) footprint
      (resources.ident i.af i.frozen c count i.pre reached paired.frozenEffect.1 paired.frozenEffect.2.1 _ _ _ _ pending)
  · refine ⟨.number,trivial,?_⟩
    exact size_site_data .number interface lookups.number i paired source pool (by decide) (by decide) footprint
      (resources.number i.af i.frozen c count i.pre reached paired.frozenEffect.1 paired.frozenEffect.2.1 _ _ _ _ pending)
  · refine ⟨.template,trivial,?_⟩
    exact template_site_data_of_facts interface lookups.template i paired source tokens (by decide) (by decide) (by decide) footprint
      (resources.template i.af i.frozen c count i.pre reached paired.frozenEffect.1 paired.frozenEffect.2.1 _ _ _ _ pending)
  · exact ⟨.punct,trivial,scan_punct_prepared_site interface lookups.punct i paired pending⟩
  · refine ⟨.emit,trivial,?_⟩
    exact emit_site_data_of_facts .scan interface lookups.emit i paired footprint (by intro _; decide) tokens
      (resources.emit i.af i.frozen c count i.pre reached paired.frozenEffect.1 paired.frozenEffect.2.1 _ _ _ _ pending)

 theorem root_call_sites_of_resources
    (interface : SameInterface q) (lookups : PreparedLookups q) (resources : RootSourceResources) :
    CallSites q (rootRow LaserFragment.fn_935) (Sync (fun a _ => rootWrites a) []) Lite.RootCall Lite.rootCallees (fun _ => True) :=
  root_call_sites_of_prep_rows _ _ _ (root_prepared_rows_of_resources interface lookups resources)

 theorem scan_call_sites_of_resources
    (interface : SameInterface q) (lookups : PreparedLookups q) (resources : ScanSourceResources) :
    CallSites q Lite.scanRow (Sync scanWritesFor scanMutable) Lite.ScanCall Lite.scanCallees (fun _ => True) :=
  scan_call_sites_of_prep_rows _ _ _ (scan_prepared_rows_of_resources interface lookups resources)

#print axioms root_call_sites_of_resources
#print axioms scan_call_sites_of_resources
end S4Shape.Callee
