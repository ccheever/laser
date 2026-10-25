import Validator.Showcase.LexerCore.RootIndentScan.NestedStep
import Validator.Showcase.LexerCore.RootIndentScan.EqualStep

/-!
[inferred] This conditional reduction identifies the unfinished obligation:
flat non-tab lines whose indentation differs from the current stack top.
It does not assert that the changing-indentation obligation has been proved.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — compose the three completed subpaths without admitting the remaining one.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan

 theorem of_changed_indentation (a : EntryInput) (scan : scan_line_contract a)
    (changed : ∀ c l s savedDepth, SnapshotReady a c l s savedDepth → s.depth = 0 → l.tab = false →
      levelIndent c a.scratch (l.header.count-1) ≠ l.pos-s.base →
      ∃ t after count refusal badCol, Path a c t ∧ ScannedReady a t l after count savedDepth refusal badCol) :
    IndentationScanCorrect a := by
  intro c l s savedDepth ready
  by_cases flat : s.depth = 0
  · cases tab : l.tab with
    | true =>
      obtain ⟨t,path,scanned⟩ := tab_step a c l s savedDepth ready flat tab
      exact ⟨t,reset s,l.header.count,1,1,path,scanned⟩
    | false =>
      by_cases equal : levelIndent c a.scratch (l.header.count-1) = l.pos-s.base
      · obtain ⟨t,after,code,badCol,path,scanned⟩ := equal_step a scan c l s savedDepth ready flat tab equal
        exact ⟨t,after,l.header.count,code,badCol,path,scanned⟩
      · exact changed c l s savedDepth ready flat tab equal
  · obtain ⟨t,after,code,badCol,path,scanned⟩ := nested_step a scan c l s savedDepth ready (by omega)
    exact ⟨t,after,l.header.count,code,badCol,path,scanned⟩

#print axioms of_changed_indentation
end Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
