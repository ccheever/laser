import SDscan.Split.Quote.RootEndData

/-! [inferred] Check a small portion of the root-end demand table.
-- @ref LLP 0002.003#34-producers — validate numeric demand at every call-context edge.
-/
namespace SDscan.Split.Quote.RootEnd
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
theorem chunk_16 : checkChunk 16 = true := by decide +kernel
theorem chunk_17 : checkChunk 17 = true := by decide +kernel
theorem chunk_18 : checkChunk 18 = true := by decide +kernel
theorem chunk_19 : checkChunk 19 = true := by decide +kernel
theorem chunk_20 : checkChunk 20 = true := by decide +kernel
theorem chunk_21 : checkChunk 21 = true := by decide +kernel
theorem chunk_22 : checkChunk 22 = true := by decide +kernel
theorem chunk_23 : checkChunk 23 = true := by decide +kernel
theorem chunk_24 : checkChunk 24 = true := by decide +kernel
theorem chunk_25 : checkChunk 25 = true := by decide +kernel
theorem chunk_26 : checkChunk 26 = true := by decide +kernel
theorem chunk_27 : checkChunk 27 = true := by decide +kernel
theorem chunk_28 : checkChunk 28 = true := by decide +kernel
theorem chunk_29 : checkChunk 29 = true := by decide +kernel
theorem chunk_30 : checkChunk 30 = true := by decide +kernel
theorem chunk_31 : checkChunk 31 = true := by decide +kernel
end SDscan.Split.Quote.RootEnd
