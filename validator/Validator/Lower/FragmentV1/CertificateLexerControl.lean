import Validator.Lower.FragmentV1.Certificate

/-!
[observed] The concrete frozen lexer has no escaping loop-preparation exits.
This discharges only that syntactic certificate field, not compilation or the
complete lexer certificate.
-- @ref LLP 0002.003#34-producers — executable certificate restrictions are checked on the frozen IR.
-/
namespace Validator.Lower.FragmentV1.Certificate
open Showcase.FragmentV1
set_option maxRecDepth 10000
set_option maxHeartbeats 2000000

theorem lexer_loop_preparations_supported :
    lexerS3.functions.all (fun fn => loopPreparationsSupported fn.body) = true := by
  decide +kernel

#print axioms lexer_loop_preparations_supported
end Validator.Lower.FragmentV1.Certificate
