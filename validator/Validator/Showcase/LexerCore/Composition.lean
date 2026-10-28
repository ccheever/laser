import Validator.Showcase.LexerCore.ScanSplit.Assembly
import Validator.Showcase.LexerCore.ScanCommit.Step
import Validator.Showcase.LexerCore.ScanIdentPunct.Step
import Validator.Showcase.LexerCore.ScanDecimal.Step
import Validator.Showcase.LexerCore.ScanQuotedColor.Step

import Validator.Showcase.LexerCore.RootSplit.Assembly
import Validator.Showcase.LexerCore.RootInit.Step
import Validator.Showcase.LexerCore.RootPhysical.Step
import Validator.Showcase.LexerCore.RootSnapshot.Step
import Validator.Showcase.LexerCore.RootIndentScan.Step
import Validator.Showcase.LexerCore.RootRecovery.Step
import Validator.Showcase.LexerCore.RootStructural.Step
import Validator.Showcase.LexerCore.RootEof.Step
import Validator.Showcase.LexerCore.RootObservation.Step

/-!
[inferred] Session-4 compositions from independently owned source transitions.
[observed] Both induction/assembly proofs and their instantiated summaries are
complete. The printed axioms below contain only propext, Classical.choice and
Quot.sound; no split-lemma admission remains in either summary's dependency closure.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — compose exact frozen calls and checked exits.
-/
namespace Validator.Showcase.FragmentV1.Lexer

/-- Outer scan induction, early returns and whole-function effect, composed from
three route steps and the classification/emission callback. -/
theorem scan_line_summary (a : EntryInput) (helpers : HelperSummaries a) :
    scan_line_contract a := by
  have commit := ScanSplit.classification_emit_step a helpers
  exact ScanSplit.scan_line_of_routes a helpers
    (ScanSplit.identifier_punctuation_step a helpers commit)
    (ScanSplit.decimal_step a helpers commit)
    (ScanSplit.quoted_color_step a helpers commit)

/-- Root initialization, n-base induction, EOF and actual checked root return,
composed without strengthening the public entry or helper contracts. -/
theorem lex_spans_summary (a : EntryInput) (helpers : HelperSummaries a) :
    lex_spans_contract a := by
  exact RootSplit.lex_spans_of_stages a
    (RootSplit.root_initialization a)
    (RootSplit.physical_line_step a helpers)
    (RootSplit.snapshot_step a helpers)
    (RootSplit.indentation_scan_step a helpers (scan_line_summary a helpers))
    (RootSplit.refusal_recovery_step a)
    (RootSplit.structural_success_step a helpers)
    (RootSplit.eof_step a helpers)
    (RootSplit.checked_observation_step a)

#print axioms scan_line_summary
#print axioms lex_spans_summary
end Validator.Showcase.FragmentV1.Lexer
