import SDscan.Split.Line.Prior.ReachChecks.G00

-- @ref LLP 0002.003#34-producers — kernel-check bounded first-obstacle reachability.
namespace SDscan.Split.Line.Prior
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
theorem reach_chunk_7 : reachChunk 7 = true := by decide +kernel
theorem reach_chunk_8 : reachChunk 8 = true := by decide +kernel
theorem reach_chunk_9 : reachChunk 9 = true := by decide +kernel
theorem reach_chunk_10 : reachChunk 10 = true := by decide +kernel
theorem reach_chunk_11 : reachChunk 11 = true := by decide +kernel
theorem reach_chunk_12 : reachChunk 12 = true := by decide +kernel
theorem reach_chunk_13 : reachChunk 13 = true := by decide +kernel
end SDscan.Split.Line.Prior
