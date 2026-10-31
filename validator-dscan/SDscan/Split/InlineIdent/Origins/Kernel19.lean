import SDscan.Split.InlineIdent.Origins.IncomingCheck
import SDscan.Split.InlineIdent.Origins.Forms
import SDscan.Split.InlineIdent.Origins.Check

/-! [inferred] Kernel check of prefix-invariant edges 1216..1279.
-- @ref LLP 0002.003#34-producers — finite certificates are independently reduced in the kernel.
-/
namespace SDscan.Split.InlineIdent
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem origin_checked_19 : originCheckChunk 19 = true := by decide +kernel
theorem origin_incoming_checked_19 : originIncomingChunk 19 = true := by decide +kernel

theorem origin_forms_checked_19 : originFormChunk 19 = true := by decide +kernel

end SDscan.Split.InlineIdent
