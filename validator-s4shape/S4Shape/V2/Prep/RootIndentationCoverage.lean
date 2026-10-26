import S4Shape.V2.Prep.RootPopDedentCoverage
import S4Shape.V2.Prep.RootIndentPushCoverage
import S4Shape.V2.Prep.RootIndentEqualCoverage
import S4Shape.V2.Prep.RootIndentNestedCoverage
import S4Shape.V2.Prep.RootIndentTabCoverage
import S4Shape.V2.Prep.RootCoveredStages

-- @ref LLP 0002.003#118-s4-the-route — close every frozen indentation/scan branch under one shared source-coverage interface.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open RootSplit RootSplit.IndentScan
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 5000000
set_option maxRecDepth 65536

theorem root_indentation_resources : RootIndentationResources := by
  intro a entry pre c l s savedDepth ready source
  let helpers := helper_summaries a
  let scan := scan_line_summary a helpers
  by_cases flat : s.depth = 0
  · cases tab : l.tab with
    | true =>
      obtain ⟨t,path,scanned,covered⟩ := root_tab_step_covered (entry := entry) a c l s savedDepth ready flat tab
      exact ⟨t,reset s,l.header.count,1,1,covered,scanned⟩
    | false =>
      by_cases equal : levelIndent c a.scratch (l.header.count-1) = l.pos-s.base
      · obtain ⟨t,after,code,badCol,path,scanned,covered⟩ := root_equal_step_covered a scan c l s pre source savedDepth ready flat tab equal
        exact ⟨t,after,l.header.count,code,badCol,covered,scanned⟩
      · by_cases larger : levelIndent c a.scratch (l.header.count-1) < l.pos-s.base
        · obtain ⟨t,after,refusal,badCol,path,scanned,covered⟩ := root_push_step_covered a helpers scan c l s pre source savedDepth ready flat tab larger
          exact ⟨t,after,l.header.count+1,refusal,badCol,covered,scanned⟩
        · obtain ⟨t,after,count,refusal,badCol,path,scanned,covered⟩ := root_pop_dedent_covered a helpers scan c l s pre source savedDepth ready flat tab (by omega)
          exact ⟨t,after,count,refusal,badCol,covered,scanned⟩
  · obtain ⟨t,after,code,badCol,path,scanned,covered⟩ := root_nested_step_covered a scan c l s pre source savedDepth ready (by omega)
    exact ⟨t,after,l.header.count,code,badCol,covered,scanned⟩

#print axioms root_indentation_resources
end S4Shape.Callee
