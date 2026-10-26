import S4Shape.V2.Prep.RootEofSource

-- @ref LLP 0002.003#118-s4-the-route — remove the closed final EOF site from the remaining root emit source obligation and retain the existing CallSites assembly.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
set_option backward.isDefEq.respectTransparency false

/-- Only non-final root emits remain. The final EOF call is discharged from
RootPre and its actual source prefix by root_final_emit_source. -/
def RootOtherEmitResources : Prop :=
  ∀ (a : EntryInput) (entry c : Config) count, RootPre a entry →
    Steps lexerS3 count {entry with todo := .stmt LaserFragment.fn_935.body :: entry.todo} c →
    c.frame = entry.frame → c.callers = entry.callers →
    ∀ dst args site rest, c.todo = .stmt (.call dst "emit" args site) :: rest →
      rootEofTarget (.call dst "emit" args site) = false →
      EmitSiteFacts .root a entry c (rootWrites a)

 theorem root_emit_source_row_of_other (other : RootOtherEmitResources) :
    SourceSiteRow LaserFragment.fn_935 RootPre "emit"
      (fun a entry c => EmitSiteFacts .root a entry c (rootWrites a)) := by
  intro a entry c count pre reached same callers dst args site rest pending
  cases selected : rootEofTarget (.call dst "emit" args site) with
  | true => exact root_final_emit_source pre reached same pending selected
  | false => exact other a entry c count pre reached same callers dst args site rest pending selected

 theorem root_final_emit_prepared_site
    (interface : SameInterface q) (lookup : q.function "emit" = .ok V2.shapeEmit)
    (i : Invocation q LaserFragment.fn_935 LaserFragment.fn_935 RootPre)
    (paired : Sync (fun a _ => rootWrites a) [] i c d)
    (pending : c.todo = .stmt (.call dst "emit" args site) :: rest)
    (selected : rootEofTarget (.call dst "emit" args site) = true) :
    PreparedSiteData i compactEmitRow (fun a _ => rootWrites a) [] c d := by
  obtain ⟨count,reached⟩ := paired.reached
  have facts := root_final_emit_source i.pre reached paired.frozenEffect.1 pending selected
  have tokens := (sync_root_resources i paired).2.2.1
  exact emit_site_data_of_facts .root interface lookup i paired (root_variant_footprint interface i)
    (by intro impossible; cases impossible) tokens facts

 theorem root_call_sites_of_other_emit
    (interface : SameInterface q) (lookups : PreparedLookups q)
    (trimmed : SourceSiteRow LaserFragment.fn_935 RootPre "trimmed_end" (SizeSiteFacts .trim LaserFragment.fn_935 []))
    (declaration : SourceSiteRow LaserFragment.fn_935 RootPre "declaration" (SizeSiteFacts .declaration LaserFragment.fn_935 []))
    (scan : SourceSiteRow LaserFragment.fn_935 RootPre "scan_line" ScanSiteFacts)
    (other : RootOtherEmitResources) :
    CallSites q (rootRow LaserFragment.fn_935) (Sync (fun a _ => rootWrites a) [])
      Lite.RootCall Lite.rootCallees (fun _ => True) :=
  root_call_sites_of_resources interface lookups ⟨trimmed,declaration,scan,root_emit_source_row_of_other other⟩

#print axioms root_final_emit_prepared_site
#print axioms root_call_sites_of_other_emit
end S4Shape.Callee
