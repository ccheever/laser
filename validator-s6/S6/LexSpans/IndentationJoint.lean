import S6.LexSpans.NestedJoint
import S6.LexSpans.EqualJoint
import S6.LexSpans.TabJoint
import S6.LexSpans.PushJoint
import S6.LexSpans.PopOuter

/-!
[inferred] All indentation paths are paired from the actual snapshot Scope:
positive depth, tab refusal, unchanged, push, and pop/reinsert/dedent. Each
successful scan is obtained from the closed scan_line joint at its real entry.
-- @ref LLP 0002.003.001#8-the-s6-pilot — complete root indentation/source stage.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1 Validator.Showcase.FragmentV1.Lexer
open S6.Surface S6.Pilot S6.ScanLine RootSplit RootSplit.IndentScan
set_option maxRecDepth 32768
set_option backward.isDefEq.respectTransparency false

theorem indentation_source_joint (a : EntryInput) (helpers : Joint.HelpersReady)
    (scan : Joint.Normal scanLineFn scanLine ScanLineEntry) (c : Config) (l : Line) (state : LexState) (depth : Nat)
    (ready : SnapshotReady a c l state depth) (source : BeforeIndent a c scope l state depth) :
    ∃ t after count refusal badCol final, Path a c t ∧ ScannedReady a t l after count depth refusal badCol ∧
      LineSource a t final l after count depth refusal badCol ∧
      ScanLine.Prefix fullLayouts fullProgram afterSnapshotSource scope .normal final := by
  by_cases flat : state.depth=0
  · cases tab : l.tab with
    | true =>
      obtain ⟨t,final,path,scanned,source,body⟩ := tab_source_joint a c l state depth ready source flat tab
      exact ⟨t,reset state,l.header.count,1,1,final,path,scanned,source,body⟩
    | false =>
      by_cases equal : levelIndent c a.scratch (l.header.count-1) = l.pos-state.base
      · obtain ⟨t,after,code,bad,final,path,scanned,source,body⟩ := equal_source_joint a scan c l state depth ready source flat tab equal
        exact ⟨t,after,l.header.count,code,bad,final,path,scanned,source,body⟩
      · by_cases larger : levelIndent c a.scratch (l.header.count-1) < l.pos-state.base
        · obtain ⟨t,after,code,bad,final,path,scanned,source,body⟩ := push_source_joint a helpers scan c l state depth ready source flat tab larger
          exact ⟨t,after,l.header.count+1,code,bad,final,path,scanned,source,body⟩
        · exact pop_source_joint a helpers scan c l state depth ready source flat tab (by omega)
  · obtain ⟨t,after,code,bad,final,path,scanned,source,body⟩ := nested_source_joint a scan c l state depth ready source (by omega)
    exact ⟨t,after,l.header.count,code,bad,final,path,scanned,source,body⟩

#print axioms indentation_source_joint
end S6.LexSpans
