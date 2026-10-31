import SDscan.Split.InlineIdent.Origins.IncomingCheck
import SDscan.Split.InlineIdent.Origins.Forms
import SDscan.Split.InlineIdent.Origins.Check

-- [observed] Kernel check of the first finite prefix-invariant region.
-- @ref LLP 0002.003#34-producers — the producer's bound hints do not occur in this check.
namespace SDscan.Split.InlineIdent
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem origin_checked_00 : originCheckChunk 0 = true := by decide +kernel

#print axioms origin_checked_00
theorem origin_incoming_checked_00 : originIncomingChunk 0 = true := by decide +kernel

theorem origin_forms_checked_00 : originFormChunk 0 = true := by decide +kernel

end SDscan.Split.InlineIdent
