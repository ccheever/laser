import S4Shape.V2.Prep.CallShapes
import S4Shape.V2.Prep.RootFrozen

-- @ref LLP 0002.003#118-s4-the-route — close every root/scan lookahead and scan punctuation prepared site from the original source contract and current Sync.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 3000000
set_option maxRecDepth 16384

 theorem root_at_prepared_site
    (interface : SameInterface q) (lookup : q.function "at" = .ok LaserFragment.fn_944)
    (i : Invocation q LaserFragment.fn_935 LaserFragment.fn_935 RootPre)
    (paired : Sync (fun a _ => rootWrites a) [] i c d)
    (pending : c.todo = .stmt (.call dst "at" args site) :: rest) :
    PreparedSiteData i atRow (fun a _ => rootWrites a) [] c d := by
  have arguments := root_at_arguments (root_call_shape i paired pending) pending
  have policy : SourceCallPolicy LaserFragment.fn_935 [] rootCallNames i.frozen c := fun _ _ _ _ _ => root_call_policy_syntax i paired
  have facts := atSiteFacts_of_arguments policy arguments
  exact at_site_data_of_syntax interface lookup i paired (root_oldActivation i.entries.frozenReady) prep_root_frozen
    (sync_root_resources i paired).2.1 (by decide) (by decide) (root_variant_footprint interface i) facts

 theorem scan_at_prepared_site
    (interface : SameInterface q) (lookup : q.function "at" = .ok LaserFragment.fn_944)
    (i : Invocation q LaserFragment.fn_934 LaserFragment.fn_934 ScanPre)
    (paired : Sync scanWritesFor scanMutable i c d)
    (pending : c.todo = .stmt (.call dst "at" args site) :: rest) :
    PreparedSiteData i atRow scanWritesFor scanMutable c d := by
  have arguments := scan_at_arguments (scan_call_shape i paired pending) pending
  have policy : SourceCallPolicy LaserFragment.fn_934 scanMutable scanCallNames i.frozen c := fun _ _ _ _ _ => scan_call_policy_syntax i paired
  have facts := atSiteFacts_of_arguments policy arguments
  exact at_site_data_of_syntax interface lookup i paired (scan_oldActivation i.entries.frozenReady) scan_frozen
    (sync_scan_resources i paired).1 (by decide) (by decide) (scan_variant_footprint i) facts

 theorem scan_punct_prepared_site
    (interface : SameInterface q) (lookup : q.function "punct" = .ok LaserFragment.fn_951)
    (i : Invocation q LaserFragment.fn_934 LaserFragment.fn_934 ScanPre)
    (paired : Sync scanWritesFor scanMutable i c d)
    (pending : c.todo = .stmt (.call dst "punct" args site) :: rest) :
    PreparedSiteData i punctRow scanWritesFor scanMutable c d := by
  have arguments := scan_punct_arguments (scan_call_shape i paired pending) pending
  have policy : SourceCallPolicy LaserFragment.fn_934 scanMutable scanCallNames i.frozen c := fun _ _ _ _ _ => scan_call_policy_syntax i paired
  have facts := punctSiteFacts_of_arguments policy arguments
  exact punct_site_data_of_syntax interface lookup i paired (scan_oldActivation i.entries.frozenReady) scan_frozen
    (by decide) (scan_variant_footprint i) facts

#print axioms root_at_prepared_site
#print axioms scan_at_prepared_site
#print axioms scan_punct_prepared_site
end S4Shape.Callee
