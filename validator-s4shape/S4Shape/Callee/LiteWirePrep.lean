import S4Shape.Callee.LiteWire
import S4Shape.Callee.PrepSites

-- @ref LLP 0002.003#118-s4-the-route — expose direct substitutions from prepared rows to every remaining lite call-site hypothesis.
namespace S4Shape.Callee.LiteWire
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare

structure ScanPrepRows : Prop where
  number : PreparedSiteRows Lite.program LaserFragment.fn_938 NumberPre (fun _ _ _ => False) []
    Unit numberCallees (fun _ => True)
  template : PreparedSiteRows Lite.program LaserFragment.fn_947 TemplatePre templateWrites []
    Bool templateCallees (fun _ => True)
  scan : PreparedSiteRows Lite.program LaserFragment.fn_934 ScanPre scanWritesFor scanMutable
    Lite.ScanCall Lite.scanCallees (fun _ => True)

theorem scan_sites_of_prep_rows (rows : ScanPrepRows) : ScanCallSites :=
  ⟨call_sites_of_family_of_prep_rows Lite.program _ _ _ _
    (fun i => Round3.number_oldActivation i.entries.frozenReady) _ _ _ rows.number,
   call_sites_of_family_of_prep_rows Lite.program _ _ _ _
    (fun i => Round3.template_oldActivation i.entries.frozenReady) _ _ _ rows.template,
   scan_call_sites_of_prep_rows _ _ _ rows.scan⟩

def RootPrepRows : Prop :=
  PreparedSiteRows Lite.program LaserFragment.fn_935 RootPre (fun a _ => rootWrites a) []
    Lite.RootCall Lite.rootCallees (fun _ => True)

/-- The terminal root uses the same scalar/memory entry as RootPre, with its
body moved from the entry continuation into the scope-local active prefix. -/
theorem root_terminal_sites_of_prep_rows
    (rows : PreparedSiteRows Lite.program LaserFragment.fn_935 ScopeRootPre (fun a _ => rootWrites a) []
      Lite.RootCall Lite.rootCallees (fun _ => True)) :
    TerminalCallSites Lite.program (rootRow LaserFragment.fn_935) rootRelation
      Lite.RootCall Lite.rootCallees (fun _ => True) :=
  terminal_sites_of_call_sites _ _ _
    (call_sites_of_family_of_prep_rows Lite.program _ _ _ _
      (fun i => root_oldActivation i.entries.frozenReady) _ _ _ rows)

theorem root_sites_of_prep_rows (rows : RootPrepRows) : RootCallSites :=
  root_call_sites_of_prep_rows _ _ _ rows

#print axioms scan_sites_of_prep_rows
#print axioms root_sites_of_prep_rows
end S4Shape.Callee.LiteWire
