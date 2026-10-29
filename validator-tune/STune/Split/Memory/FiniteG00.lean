import STune.Split.Memory.Metadata

-- @ref LLP 0002.003#34-producers — bounded kernel checks of every memory replay block.
namespace STune.Split.Memory.Metadata
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
theorem chunk_000 : chunk 0 = true := by decide +kernel
theorem chunk_001 : chunk 1 = true := by decide +kernel
theorem chunk_002 : chunk 2 = true := by decide +kernel
theorem chunk_003 : chunk 3 = true := by decide +kernel
theorem chunk_004 : chunk 4 = true := by decide +kernel
theorem chunk_005 : chunk 5 = true := by decide +kernel
theorem chunk_006 : chunk 6 = true := by decide +kernel
theorem chunk_007 : chunk 7 = true := by decide +kernel
theorem chunk_008 : chunk 8 = true := by decide +kernel
theorem chunk_009 : chunk 9 = true := by decide +kernel
theorem chunk_010 : chunk 10 = true := by decide +kernel
theorem chunk_011 : chunk 11 = true := by decide +kernel
theorem chunk_012 : chunk 12 = true := by decide +kernel
theorem chunk_013 : chunk 13 = true := by decide +kernel
theorem chunk_014 : chunk 14 = true := by decide +kernel
theorem chunk_015 : chunk 15 = true := by decide +kernel
end STune.Split.Memory.Metadata
