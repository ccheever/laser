import Validator.Showcase.LexerCore.ScanSplit.Contracts

/-!+[inferred] Owned prefix: ScanDecimal/. Prove all three digit loops, exponent
setup and NumberSlice before the existing number_overflows boundary.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — checked decimal routing.
-/
namespace Validator.Showcase.FragmentV1.Lexer.ScanSplit

theorem decimal_step (a : EntryInput) (helpers : HelperSummaries a)
    (commit : CommitCorrect a) : RoutingCorrect a (fun byte => digitByte byte = true) := by
  sorry

end Validator.Showcase.FragmentV1.Lexer.ScanSplit
