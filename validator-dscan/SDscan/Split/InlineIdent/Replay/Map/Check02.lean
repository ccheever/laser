import SDscan.Split.InlineIdent.Replay.Map.Check01

-- [observed] Kernel checks of origin-to-replay contexts and ordinary edges.
-- @ref LLP 0002.003#34-producers — retain an independently checked finite correspondence.
namespace SDscan.Split.InlineIdent
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem origin_replay_chunk_16 : originReplayChunk 16 = true := by decide +kernel
theorem origin_replay_chunk_17 : originReplayChunk 17 = true := by decide +kernel
theorem origin_replay_chunk_18 : originReplayChunk 18 = true := by decide +kernel
theorem origin_replay_chunk_19 : originReplayChunk 19 = true := by decide +kernel
theorem origin_replay_chunk_20 : originReplayChunk 20 = true := by decide +kernel
theorem origin_replay_chunk_21 : originReplayChunk 21 = true := by decide +kernel
theorem origin_replay_chunk_22 : originReplayChunk 22 = true := by decide +kernel
theorem origin_replay_chunk_23 : originReplayChunk 23 = true := by decide +kernel

end SDscan.Split.InlineIdent
