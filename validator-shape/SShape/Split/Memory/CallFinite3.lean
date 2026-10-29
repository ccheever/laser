import SShape.Split.Memory.DemandExtra

-- @ref LLP 0002.003#34-producers — check actual call continuations and region-boundary closure.
namespace SShape.Split.Memory.Demand
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem call_chunk_042 : callChunk 42 = true := by decide +kernel
theorem call_chunk_043 : callChunk 43 = true := by decide +kernel
theorem call_chunk_044 : callChunk 44 = true := by decide +kernel
theorem call_chunk_045 : callChunk 45 = true := by decide +kernel
theorem call_chunk_046 : callChunk 46 = true := by decide +kernel
theorem call_chunk_047 : callChunk 47 = true := by decide +kernel
theorem call_chunk_048 : callChunk 48 = true := by decide +kernel
theorem call_chunk_049 : callChunk 49 = true := by decide +kernel
theorem call_chunk_050 : callChunk 50 = true := by decide +kernel
theorem call_chunk_051 : callChunk 51 = true := by decide +kernel
theorem call_chunk_052 : callChunk 52 = true := by decide +kernel
theorem call_chunk_053 : callChunk 53 = true := by decide +kernel
theorem call_chunk_054 : callChunk 54 = true := by decide +kernel
theorem call_chunk_055 : callChunk 55 = true := by decide +kernel

end SShape.Split.Memory.Demand
