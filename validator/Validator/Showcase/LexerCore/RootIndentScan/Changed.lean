import Validator.Showcase.LexerCore.RootIndentScan.PushStep
import Validator.Showcase.LexerCore.RootIndentScan.PopDedentStep

/-!
[inferred] The remaining flat non-tab case follows by comparing the current
indentation with the initialized stack top. Both changing branches are proved.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — close the changed-indentation obligation with the frozen push and pop paths.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan

theorem changed_indentation (a : EntryInput) (helpers : HelperSummaries a) (scan : scan_line_contract a)
    (c : Config) (l : Line) (s : LexState) (savedDepth : Nat)
    (ready : SnapshotReady a c l s savedDepth) (flat : s.depth = 0) (tab : l.tab = false)
    (different : levelIndent c a.scratch (l.header.count-1) ≠ l.pos-s.base) :
    ∃ t after count refusal badCol, Path a c t ∧ ScannedReady a t l after count savedDepth refusal badCol := by
  by_cases larger : levelIndent c a.scratch (l.header.count-1) < l.pos-s.base
  · obtain ⟨t,after,refusal,badCol,path,scanned⟩ := push_step a helpers scan c l s savedDepth ready flat tab larger
    exact ⟨t,after,l.header.count+1,refusal,badCol,path,scanned⟩
  · exact pop_dedent_step a helpers scan c l s savedDepth ready flat tab (by omega)

#print axioms changed_indentation
end Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
