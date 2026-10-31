import SDscan.Split.InlineIdent.Origins.IncomingCheck
import SDscan.Split.InlineIdent.Origins.Forms
import SDscan.Split.InlineIdent.Origins.Check

/-! [inferred] Kernel check of prefix-invariant edges 2880..2943.
-- @ref LLP 0002.003#34-producers — finite certificates are independently reduced in the kernel.
-/
namespace SDscan.Split.InlineIdent
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem origin_checked_45 : originCheckChunk 45 = true := by decide +kernel
theorem origin_incoming_checked_45 : originIncomingChunk 45 = true := by decide +kernel

theorem origin_forms_checked_45 : originFormChunk 45 = true := by decide +kernel

end SDscan.Split.InlineIdent
