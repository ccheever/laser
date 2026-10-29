import SShape.Split.Memory.DemandExtra

-- @ref LLP 0002.003#34-producers — check actual call continuations and region-boundary closure.
namespace SShape.Split.Memory.Demand
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem call_chunk_056 : callChunk 56 = true := by decide +kernel
theorem call_chunk_057 : callChunk 57 = true := by decide +kernel
theorem call_chunk_058 : callChunk 58 = true := by decide +kernel
theorem call_chunk_059 : callChunk 59 = true := by decide +kernel
theorem call_chunk_060 : callChunk 60 = true := by decide +kernel
theorem call_chunk_061 : callChunk 61 = true := by decide +kernel
theorem call_chunk_062 : callChunk 62 = true := by decide +kernel
theorem call_chunk_063 : callChunk 63 = true := by decide +kernel
theorem call_chunk_064 : callChunk 64 = true := by decide +kernel
theorem call_chunk_065 : callChunk 65 = true := by decide +kernel
theorem call_chunk_066 : callChunk 66 = true := by decide +kernel
theorem call_chunk_067 : callChunk 67 = true := by decide +kernel
theorem call_chunk_068 : callChunk 68 = true := by decide +kernel
theorem call_chunk_069 : callChunk 69 = true := by decide +kernel

end SShape.Split.Memory.Demand
