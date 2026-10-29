import SShape.Split.Memory.DemandExtra

-- @ref LLP 0002.003#34-producers — check actual call continuations and region-boundary closure.
namespace SShape.Split.Memory.Demand
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem call_chunk_014 : callChunk 14 = true := by decide +kernel
theorem call_chunk_015 : callChunk 15 = true := by decide +kernel
theorem call_chunk_016 : callChunk 16 = true := by decide +kernel
theorem call_chunk_017 : callChunk 17 = true := by decide +kernel
theorem call_chunk_018 : callChunk 18 = true := by decide +kernel
theorem call_chunk_019 : callChunk 19 = true := by decide +kernel
theorem call_chunk_020 : callChunk 20 = true := by decide +kernel
theorem call_chunk_021 : callChunk 21 = true := by decide +kernel
theorem call_chunk_022 : callChunk 22 = true := by decide +kernel
theorem call_chunk_023 : callChunk 23 = true := by decide +kernel
theorem call_chunk_024 : callChunk 24 = true := by decide +kernel
theorem call_chunk_025 : callChunk 25 = true := by decide +kernel
theorem call_chunk_026 : callChunk 26 = true := by decide +kernel
theorem call_chunk_027 : callChunk 27 = true := by decide +kernel

end SShape.Split.Memory.Demand
