import S4Shape.V2.Prep.ScanRunCoverage
import S4Shape.V2.Prep.SourceAssembly

-- @ref LLP 0002.003#118-s4-the-route — all five source resource rows are projections of one covered frozen scan run, independently of the target program.
namespace S4Shape.Callee.ScanCoverage
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Hoare.CoreRules Scan ScanSplit
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000

 structure SiteFacts (a : EntryInput) (entry c : Config) : Prop where
  vendor : ∀ dst args site rest, c.todo = .stmt (.call dst "vendor_end" args site) :: rest →
    SizeSiteFacts .vendor LaserFragment.fn_934 scanMutable a entry c
  ident : ∀ dst args site rest, c.todo = .stmt (.call dst "ident_end" args site) :: rest →
    SizeSiteFacts .ident LaserFragment.fn_934 scanMutable a entry c
  number : ∀ dst args site rest, c.todo = .stmt (.call dst "number_overflows" args site) :: rest →
    SizeSiteFacts .number LaserFragment.fn_934 scanMutable a entry c
  template : ∀ dst args site rest, c.todo = .stmt (.call dst "template_end" args site) :: rest →
    TemplateSiteFacts LaserFragment.fn_934 scanMutable a entry c (scanWritesFor a entry)
  emit : ∀ dst args site rest, c.todo = .stmt (.call dst "emit" args site) :: rest →
    EmitSiteFacts .scan a entry c (scanWritesFor a entry)

 def Accept (a : EntryInput) (entry c : Config) : Prop :=
  ∀ n, Steps lexerS3 n {entry with todo := .stmt LaserFragment.fn_934.body :: entry.todo} c →
    c.frame = entry.frame → c.callers = entry.callers → SiteFacts a entry c

 theorem accept_ordinary (point : Config) (ordinary : ¬ Relevant point) : Accept a entry point := by
  intro n prefix_ same callers
  constructor
  all_goals intro dst args site rest pending
  all_goals exact False.elim (ordinary ⟨dst,_,args,site,rest,pending,by simp⟩)

 /-- The four remaining rows concern one lexical iteration or the comment exit.
 They retain the original entry and S3 invariants, with no target or prepared call.
 The shared decreasing loop and entry/return coverage are already proved. -/
 structure RouteSources : Prop where
  comments : ∀ a entry initial start finish available,
    Entry LaserFragment.fn_934 entry entry → ScanReady a entry initial start finish available →
    Inputs entry (initial.values "s@1319" ++ [("start@1300",u64 start),("end@1289",u64 finish),("bad_col@1360",u32 1)]) →
    CommentCovered (Accept a entry) a initial start finish available
  ident : ∀ a entry initial start finish available,
    Entry LaserFragment.fn_934 entry entry → ScanReady a entry initial start finish available →
    Inputs entry (initial.values "s@1319" ++ [("start@1300",u64 start),("end@1289",u64 finish),("bad_col@1360",u32 1)]) →
    RoutingCovered (Accept a entry) a IdentifierPunctuation initial start finish available
  number : ∀ a entry initial start finish available,
    Entry LaserFragment.fn_934 entry entry → ScanReady a entry initial start finish available →
    Inputs entry (initial.values "s@1319" ++ [("start@1300",u64 start),("end@1289",u64 finish),("bad_col@1360",u32 1)]) →
    RoutingCovered (Accept a entry) a (fun byte => digitByte byte = true) initial start finish available
  quoted : ∀ a entry initial start finish available,
    Entry LaserFragment.fn_934 entry entry → ScanReady a entry initial start finish available →
    Inputs entry (initial.values "s@1319" ++ [("start@1300",u64 start),("end@1289",u64 finish),("bad_col@1360",u32 1)]) →
    RoutingCovered (Accept a entry) a QuotedColor initial start finish available

 theorem source_facts (routes : RouteSources) (pre : ScanPre a entry)
    (reached : Steps lexerS3 count {entry with todo := .stmt LaserFragment.fn_934.body :: entry.todo} c)
    (same : c.frame = entry.frame) (callers : c.callers = entry.callers) (call : CallHead c) : SiteFacts a entry c := by
  obtain ⟨initial,start,finish,available,entryReady,ready,inputs⟩ := pre
  obtain ⟨t,n,run,covered,frame,scope,returned⟩ := scan_covered_run a entry initial start finish available entryReady ready inputs
    (fun point => accept_ordinary point) (routes.comments _ _ _ _ _ _ entryReady ready inputs)
    (routes.ident _ _ _ _ _ _ entryReady ready inputs) (routes.number _ _ _ _ _ _ entryReady ready inputs)
    (routes.quoted _ _ _ _ _ _ entryReady ready inputs)
  have bound := call_before_return entryReady.2.live run frame scope returned reached same call
  exact covered count bound c reached same callers count reached same callers

 theorem source_resources (routes : RouteSources) : ScanSourceResources := by
  constructor
  all_goals intro a entry c count pre reached same callers dst args site rest pending
  · exact (source_facts routes pre reached same callers ⟨dst,"vendor_end",args,site,rest,pending⟩).vendor _ _ _ _ pending
  · exact (source_facts routes pre reached same callers ⟨dst,"ident_end",args,site,rest,pending⟩).ident _ _ _ _ pending
  · exact (source_facts routes pre reached same callers ⟨dst,"number_overflows",args,site,rest,pending⟩).number _ _ _ _ pending
  · exact (source_facts routes pre reached same callers ⟨dst,"template_end",args,site,rest,pending⟩).template _ _ _ _ pending
  · exact (source_facts routes pre reached same callers ⟨dst,"emit",args,site,rest,pending⟩).emit _ _ _ _ pending

 theorem call_sites (routes : RouteSources) (interface : SameInterface q) (lookups : PreparedLookups q) :
    CallSites q Lite.scanRow (Callee.Sync scanWritesFor scanMutable) Lite.ScanCall Lite.scanCallees (fun _ => True) :=
  scan_call_sites_of_resources interface lookups (source_resources routes)

 theorem lite_scan_call_sites (routes : RouteSources) :
    CallSites Lite.program Lite.scanRow (Callee.Sync scanWritesFor scanMutable) Lite.ScanCall Lite.scanCallees (fun _ => True) :=
  call_sites routes Lite.interface lite_prepared_lookups

 theorem lite_call_sites (routes : RouteSources) (root : RootSourceResources) :
    CallSites Lite.program vendorRow (Callee.Sync (fun _ _ _ => False) []) Bool
      (vendorCallees V2.shapeIdent) (fun _ => True) ∧
    CallSites Lite.program Lite.scanRow (Callee.Sync scanWritesFor scanMutable) Lite.ScanCall Lite.scanCallees (fun _ => True) ∧
    CallSites Lite.program (rootRow LaserFragment.fn_935) (Callee.Sync (fun a _ => rootWrites a) [])
      Lite.RootCall Lite.rootCallees (fun _ => True) :=
  lite_call_sites_of_resources (source_resources routes) root

#print axioms source_facts
#print axioms source_resources
#print axioms lite_scan_call_sites
end S4Shape.Callee.ScanCoverage
