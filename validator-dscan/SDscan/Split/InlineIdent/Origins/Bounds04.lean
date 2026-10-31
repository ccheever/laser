import SDscan.Split.InlineIdent.Origins.Bounds

/-! [inferred] Kernel check of source memory-form region 4.
-- @ref LLP 0002.003#34-producers — keep finite checks within a bounded region.
-/
namespace SDscan.Split.InlineIdent
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem origin_memory_form_04 : originMemoryFormChunk 4 = true := by decide +kernel
end SDscan.Split.InlineIdent
