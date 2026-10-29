import SShape.Split.Memory.DemandExtra

-- @ref LLP 0002.003#34-producers — check actual call continuations and region-boundary closure.
namespace SShape.Split.Memory.Demand
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem call_chunk_000 : callChunk 0 = true := by decide +kernel
theorem call_chunk_001 : callChunk 1 = true := by decide +kernel
theorem call_chunk_002 : callChunk 2 = true := by decide +kernel
theorem call_chunk_003 : callChunk 3 = true := by decide +kernel
theorem call_chunk_004 : callChunk 4 = true := by decide +kernel
theorem call_chunk_005 : callChunk 5 = true := by decide +kernel
theorem call_chunk_006 : callChunk 6 = true := by decide +kernel
theorem call_chunk_007 : callChunk 7 = true := by decide +kernel
theorem call_chunk_008 : callChunk 8 = true := by decide +kernel
theorem call_chunk_009 : callChunk 9 = true := by decide +kernel
theorem call_chunk_010 : callChunk 10 = true := by decide +kernel
theorem call_chunk_011 : callChunk 11 = true := by decide +kernel
theorem call_chunk_012 : callChunk 12 = true := by decide +kernel
theorem call_chunk_013 : callChunk 13 = true := by decide +kernel

end SShape.Split.Memory.Demand
