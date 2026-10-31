import SDscan.Split.Line.Prior.ReachChecks.G06

-- @ref LLP 0002.003#34-producers — kernel-check bounded first-obstacle reachability.
namespace SDscan.Split.Line.Prior
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
theorem reach_chunk_49 : reachChunk 49 = true := by decide +kernel
theorem reach_chunk_50 : reachChunk 50 = true := by decide +kernel
theorem reach_chunk_51 : reachChunk 51 = true := by decide +kernel
theorem reach_chunk_52 : reachChunk 52 = true := by decide +kernel
theorem reach_chunk_53 : reachChunk 53 = true := by decide +kernel
theorem reach_chunk_54 : reachChunk 54 = true := by decide +kernel
theorem reach_chunk_55 : reachChunk 55 = true := by decide +kernel
end SDscan.Split.Line.Prior
