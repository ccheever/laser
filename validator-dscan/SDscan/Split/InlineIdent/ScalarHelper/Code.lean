import SDscan.Split.InlineIdent.Helper.Code

/-! [inferred] Original helper-site code used only by this lane's contextual replay.
-- @ref LLP 0002.003#34-producers — retain a local physical-site summary.
-/
namespace SDscan.Split.InlineIdent.ScalarHelper
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
def sourceCode : Array Arm64.Instr := inline_code% 0 1832 57
end SDscan.Split.InlineIdent.ScalarHelper
