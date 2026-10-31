import SDscan.Split.Line.Prior.ReachData

-- @ref LLP 0002.003#34-producers — kernel-check bounded first-obstacle reachability.
namespace SDscan.Split.Line.Prior
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
theorem reach_chunk_0 : reachChunk 0 = true := by decide +kernel
theorem reach_chunk_1 : reachChunk 1 = true := by decide +kernel
theorem reach_chunk_2 : reachChunk 2 = true := by decide +kernel
theorem reach_chunk_3 : reachChunk 3 = true := by decide +kernel
theorem reach_chunk_4 : reachChunk 4 = true := by decide +kernel
theorem reach_chunk_5 : reachChunk 5 = true := by decide +kernel
theorem reach_chunk_6 : reachChunk 6 = true := by decide +kernel
end SDscan.Split.Line.Prior
