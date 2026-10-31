import SDscan.Split.InlineIdent.Replay.Map.Data

-- [observed] Kernel checks of origin-to-replay contexts and ordinary edges.
-- @ref LLP 0002.003#34-producers — retain an independently checked finite correspondence.
namespace SDscan.Split.InlineIdent
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem origin_replay_chunk_00 : originReplayChunk 0 = true := by decide +kernel
theorem origin_replay_chunk_01 : originReplayChunk 1 = true := by decide +kernel
theorem origin_replay_chunk_02 : originReplayChunk 2 = true := by decide +kernel
theorem origin_replay_chunk_03 : originReplayChunk 3 = true := by decide +kernel
theorem origin_replay_chunk_04 : originReplayChunk 4 = true := by decide +kernel
theorem origin_replay_chunk_05 : originReplayChunk 5 = true := by decide +kernel
theorem origin_replay_chunk_06 : originReplayChunk 6 = true := by decide +kernel
theorem origin_replay_chunk_07 : originReplayChunk 7 = true := by decide +kernel

end SDscan.Split.InlineIdent
