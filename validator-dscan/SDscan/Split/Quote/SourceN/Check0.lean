import SDscan.Split.Quote.SourceN.Data

/-! [inferred] Kernel-check bounded source length-provenance cells.
-- @ref LLP 0002.003#34-producers — validate incoming register and private-home definitions.
-/
namespace SDscan.Split.Quote.SourceN
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
theorem chunk_0 : checkChunk 0 = true := by decide +kernel
theorem chunk_1 : checkChunk 1 = true := by decide +kernel
theorem chunk_2 : checkChunk 2 = true := by decide +kernel
theorem chunk_3 : checkChunk 3 = true := by decide +kernel
theorem chunk_4 : checkChunk 4 = true := by decide +kernel
theorem chunk_5 : checkChunk 5 = true := by decide +kernel
theorem chunk_6 : checkChunk 6 = true := by decide +kernel
theorem chunk_7 : checkChunk 7 = true := by decide +kernel
theorem chunk_8 : checkChunk 8 = true := by decide +kernel
theorem chunk_9 : checkChunk 9 = true := by decide +kernel
theorem chunk_10 : checkChunk 10 = true := by decide +kernel
theorem chunk_11 : checkChunk 11 = true := by decide +kernel
theorem chunk_12 : checkChunk 12 = true := by decide +kernel
theorem chunk_13 : checkChunk 13 = true := by decide +kernel
theorem chunk_14 : checkChunk 14 = true := by decide +kernel
theorem chunk_15 : checkChunk 15 = true := by decide +kernel
theorem chunk_16 : checkChunk 16 = true := by decide +kernel
theorem chunk_17 : checkChunk 17 = true := by decide +kernel
end SDscan.Split.Quote.SourceN
