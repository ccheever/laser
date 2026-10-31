import SDscan.Split.Line.Prior.ReachChecks.G02

-- @ref LLP 0002.003#34-producers — kernel-check bounded first-obstacle reachability.
namespace SDscan.Split.Line.Prior
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
theorem reach_chunk_21 : reachChunk 21 = true := by decide +kernel
theorem reach_chunk_22 : reachChunk 22 = true := by decide +kernel
theorem reach_chunk_23 : reachChunk 23 = true := by decide +kernel
theorem reach_chunk_24 : reachChunk 24 = true := by decide +kernel
theorem reach_chunk_25 : reachChunk 25 = true := by decide +kernel
theorem reach_chunk_26 : reachChunk 26 = true := by decide +kernel
theorem reach_chunk_27 : reachChunk 27 = true := by decide +kernel
end SDscan.Split.Line.Prior
