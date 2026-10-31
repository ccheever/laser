import SDscan.Split.InlineIdent.Replay.Map.Check00

-- [observed] Kernel checks of origin-to-replay contexts and ordinary edges.
-- @ref LLP 0002.003#34-producers — retain an independently checked finite correspondence.
namespace SDscan.Split.InlineIdent
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem origin_replay_chunk_08 : originReplayChunk 8 = true := by decide +kernel
theorem origin_replay_chunk_09 : originReplayChunk 9 = true := by decide +kernel
theorem origin_replay_chunk_10 : originReplayChunk 10 = true := by decide +kernel
theorem origin_replay_chunk_11 : originReplayChunk 11 = true := by decide +kernel
theorem origin_replay_chunk_12 : originReplayChunk 12 = true := by decide +kernel
theorem origin_replay_chunk_13 : originReplayChunk 13 = true := by decide +kernel
theorem origin_replay_chunk_14 : originReplayChunk 14 = true := by decide +kernel
theorem origin_replay_chunk_15 : originReplayChunk 15 = true := by decide +kernel

end SDscan.Split.InlineIdent
