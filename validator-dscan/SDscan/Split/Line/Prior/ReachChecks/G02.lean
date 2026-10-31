import SDscan.Split.Line.Prior.ReachChecks.G01

-- @ref LLP 0002.003#34-producers — kernel-check bounded first-obstacle reachability.
namespace SDscan.Split.Line.Prior
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
theorem reach_chunk_14 : reachChunk 14 = true := by decide +kernel
theorem reach_chunk_15 : reachChunk 15 = true := by decide +kernel
theorem reach_chunk_16 : reachChunk 16 = true := by decide +kernel
theorem reach_chunk_17 : reachChunk 17 = true := by decide +kernel
theorem reach_chunk_18 : reachChunk 18 = true := by decide +kernel
theorem reach_chunk_19 : reachChunk 19 = true := by decide +kernel
theorem reach_chunk_20 : reachChunk 20 = true := by decide +kernel
end SDscan.Split.Line.Prior
