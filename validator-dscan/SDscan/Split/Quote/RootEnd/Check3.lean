import SDscan.Split.Quote.RootEndData

/-! [inferred] Check a small portion of the root-end demand table.
-- @ref LLP 0002.003#34-producers — validate numeric demand at every call-context edge.
-/
namespace SDscan.Split.Quote.RootEnd
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
theorem chunk_48 : checkChunk 48 = true := by decide +kernel
theorem chunk_49 : checkChunk 49 = true := by decide +kernel
theorem chunk_50 : checkChunk 50 = true := by decide +kernel
theorem chunk_51 : checkChunk 51 = true := by decide +kernel
theorem chunk_52 : checkChunk 52 = true := by decide +kernel
theorem chunk_53 : checkChunk 53 = true := by decide +kernel
theorem chunk_54 : checkChunk 54 = true := by decide +kernel
theorem chunk_55 : checkChunk 55 = true := by decide +kernel
theorem chunk_56 : checkChunk 56 = true := by decide +kernel
theorem chunk_57 : checkChunk 57 = true := by decide +kernel
theorem chunk_58 : checkChunk 58 = true := by decide +kernel
theorem chunk_59 : checkChunk 59 = true := by decide +kernel
theorem chunk_60 : checkChunk 60 = true := by decide +kernel
theorem chunk_61 : checkChunk 61 = true := by decide +kernel
theorem chunk_62 : checkChunk 62 = true := by decide +kernel
end SDscan.Split.Quote.RootEnd
