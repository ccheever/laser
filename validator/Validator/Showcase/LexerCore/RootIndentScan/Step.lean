import Validator.Showcase.LexerCore.RootIndentScan.Reduction
import Validator.Showcase.LexerCore.RootIndentScan.Changed

/-!
[inferred] Owned prefix: RootIndentScan/. Indent charge, push/pop, reset, actual scan call and conditional continuation credits.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — independent root composition stage.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit

theorem indentation_scan_step (a : EntryInput) (helpers : HelperSummaries a)
    (scan : scan_line_contract a) :
    IndentationScanCorrect a := by
  exact IndentScan.of_changed_indentation a scan (IndentScan.changed_indentation a helpers scan)

#print axioms indentation_scan_step
end Validator.Showcase.FragmentV1.Lexer.RootSplit
