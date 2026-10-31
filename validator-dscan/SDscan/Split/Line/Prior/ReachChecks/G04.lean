import SDscan.Split.Line.Prior.ReachChecks.G03

-- @ref LLP 0002.003#34-producers — kernel-check bounded first-obstacle reachability.
namespace SDscan.Split.Line.Prior
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
theorem reach_chunk_28 : reachChunk 28 = true := by decide +kernel
theorem reach_chunk_29 : reachChunk 29 = true := by decide +kernel
theorem reach_chunk_30 : reachChunk 30 = true := by decide +kernel
theorem reach_chunk_31 : reachChunk 31 = true := by decide +kernel
theorem reach_chunk_32 : reachChunk 32 = true := by decide +kernel
theorem reach_chunk_33 : reachChunk 33 = true := by decide +kernel
theorem reach_chunk_34 : reachChunk 34 = true := by decide +kernel
end SDscan.Split.Line.Prior
