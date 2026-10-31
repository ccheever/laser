import SDscan.Split.InlineIdent.Origins.IncomingCheck
import SDscan.Split.InlineIdent.Origins.Forms
import SDscan.Split.InlineIdent.Origins.Check

/-! [inferred] Kernel check of prefix-invariant edges 3328..3391.
-- @ref LLP 0002.003#34-producers — finite certificates are independently reduced in the kernel.
-/
namespace SDscan.Split.InlineIdent
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem origin_checked_52 : originCheckChunk 52 = true := by decide +kernel
theorem origin_incoming_checked_52 : originIncomingChunk 52 = true := by decide +kernel

theorem origin_forms_checked_52 : originFormChunk 52 = true := by decide +kernel

end SDscan.Split.InlineIdent
