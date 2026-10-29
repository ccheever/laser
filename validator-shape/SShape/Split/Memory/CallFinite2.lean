import SShape.Split.Memory.DemandExtra

-- @ref LLP 0002.003#34-producers — check actual call continuations and region-boundary closure.
namespace SShape.Split.Memory.Demand
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem call_chunk_028 : callChunk 28 = true := by decide +kernel
theorem call_chunk_029 : callChunk 29 = true := by decide +kernel
theorem call_chunk_030 : callChunk 30 = true := by decide +kernel
theorem call_chunk_031 : callChunk 31 = true := by decide +kernel
theorem call_chunk_032 : callChunk 32 = true := by decide +kernel
theorem call_chunk_033 : callChunk 33 = true := by decide +kernel
theorem call_chunk_034 : callChunk 34 = true := by decide +kernel
theorem call_chunk_035 : callChunk 35 = true := by decide +kernel
theorem call_chunk_036 : callChunk 36 = true := by decide +kernel
theorem call_chunk_037 : callChunk 37 = true := by decide +kernel
theorem call_chunk_038 : callChunk 38 = true := by decide +kernel
theorem call_chunk_039 : callChunk 39 = true := by decide +kernel
theorem call_chunk_040 : callChunk 40 = true := by decide +kernel
theorem call_chunk_041 : callChunk 41 = true := by decide +kernel

end SShape.Split.Memory.Demand
