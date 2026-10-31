import SDscan.Split.Line.Prior.ReachChecks.G08

-- @ref LLP 0002.003#34-producers — kernel-check bounded first-obstacle reachability.
namespace SDscan.Split.Line.Prior
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
theorem reach_chunk_63 : reachChunk 63 = true := by decide +kernel
theorem reach_chunk_64 : reachChunk 64 = true := by decide +kernel
theorem reach_chunk_65 : reachChunk 65 = true := by decide +kernel
theorem reach_chunk_66 : reachChunk 66 = true := by decide +kernel
theorem reach_chunk_67 : reachChunk 67 = true := by decide +kernel
theorem reach_chunk_68 : reachChunk 68 = true := by decide +kernel
theorem reach_chunk_69 : reachChunk 69 = true := by decide +kernel
end SDscan.Split.Line.Prior
