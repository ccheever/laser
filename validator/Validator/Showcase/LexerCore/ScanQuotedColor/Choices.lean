import Validator.Showcase.LexerCore.ScanQuotedColor.Selection

/-!
[inferred] Equality tests select the three actual frozen branch arms.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — quoted/template/color choices.
-/
namespace Validator.Showcase.FragmentV1.Lexer.ScanSplit.Quoted
open Hoare.CoreRules Scan
set_option maxRecDepth 8192
set_option backward.isDefEq.respectTransparency false

def quoteChoiceEnv (byte : Nat) : Symbolic.Env :=
  [("$equalityRight209",u8 34),("$equalityLeft208",u8 byte),("c@1484",u8 byte)]
def templateChoiceEnv (byte : Nat) : Symbolic.Env :=
  [("$equalityRight256",u8 96),("$equalityLeft255",u8 byte),("c@1484",u8 byte)]
def colorChoiceEnv (byte : Nat) : Symbolic.Env :=
  [("$equalityRight272",u8 35),("$equalityLeft271",u8 byte),("c@1484",u8 byte)]

theorem quote_choice_run : Symbolic.exec LaserFragment.fn_934.locals routeKeep Symbolic.noLengths
    [("c@1484",u8 byte)] (testPrep quoteChoice) = .ok (quoteChoiceEnv byte,none) := rfl
theorem template_choice_run : Symbolic.exec LaserFragment.fn_934.locals routeKeep Symbolic.noLengths
    [("c@1484",u8 byte)] (testPrep templateChoice) = .ok (templateChoiceEnv byte,none) := rfl
theorem color_choice_run : Symbolic.exec LaserFragment.fn_934.locals routeKeep Symbolic.noLengths
    [("c@1484",u8 byte)] (testPrep colorChoice) = .ok (colorChoiceEnv byte,none) := rfl

theorem quote_choice_test (selected : QuotedColor byte) : Symbolic.eval (quoteChoiceEnv byte) Symbolic.noLengths
    (testExpr quoteChoice) = .ok (.bool (decide (byte = 34))) := by rcases selected with rfl | rfl | rfl <;> rfl
theorem template_choice_test (selected : byte = 96 ∨ byte = 35) : Symbolic.eval (templateChoiceEnv byte) Symbolic.noLengths
    (testExpr templateChoice) = .ok (.bool (decide (byte = 96))) := by rcases selected with rfl | rfl <;> rfl
theorem color_choice_test : Symbolic.eval (colorChoiceEnv 35) Symbolic.noLengths
    (testExpr colorChoice) = .ok (.bool true) := rfl

end Validator.Showcase.FragmentV1.Lexer.ScanSplit.Quoted
