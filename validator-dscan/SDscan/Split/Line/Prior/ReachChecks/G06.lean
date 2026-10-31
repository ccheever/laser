import SDscan.Split.Line.Prior.ReachChecks.G05

-- @ref LLP 0002.003#34-producers — kernel-check bounded first-obstacle reachability.
namespace SDscan.Split.Line.Prior
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
theorem reach_chunk_42 : reachChunk 42 = true := by decide +kernel
theorem reach_chunk_43 : reachChunk 43 = true := by decide +kernel
theorem reach_chunk_44 : reachChunk 44 = true := by decide +kernel
theorem reach_chunk_45 : reachChunk 45 = true := by decide +kernel
theorem reach_chunk_46 : reachChunk 46 = true := by decide +kernel
theorem reach_chunk_47 : reachChunk 47 = true := by decide +kernel
theorem reach_chunk_48 : reachChunk 48 = true := by decide +kernel
end SDscan.Split.Line.Prior
