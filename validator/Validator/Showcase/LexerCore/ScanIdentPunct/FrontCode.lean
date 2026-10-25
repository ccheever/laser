import Validator.Showcase.LexerCore.ScanIdentPunct.Code

/-!
[observed] Closed shape equalities keep the unused frozen branches opaque.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — small reductions at the common front.
-/
namespace Validator.Showcase.FragmentV1.Lexer.ScanSplit.IdentPunct
open Scan
set_option maxRecDepth 16384

theorem after_white_shape : afterWhite = .seq Comment.branch initializeBegin := rfl

theorem initialize_shape : initializeBegin = .assign "$initializer25" (.local "i@1393") := rfl

theorem capture_shape : captureBegin =
  .seq (.assign "begin@1610" (.local "$initializer25"))
    (.seq (.assign "$lhs26" (.local "begin@1610")) (.assign "$rhs27" (.local "s@1319.base"))) := rfl

theorem pair_shape : Comment.testPair =
  .seq (.assign "$equalityLeft15" (.local "c@1484"))
    (.assign "$equalityRight16" (.lit (u8 47))) := rfl

theorem left_shape : Comment.storeLeft =
  .assign "$shortCircuitLeft17" (.andThen (.lit (.bool true))
    (.binary .eq .unsigned (.local "$equalityLeft15") (.local "$equalityRight16"))) := rfl

theorem result_shape : Comment.storeResult =
  .assign "$shortCircuitResult18" (.local "$shortCircuitLeft17") := rfl
end Validator.Showcase.FragmentV1.Lexer.ScanSplit.IdentPunct
