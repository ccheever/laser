import SDscan.Split.InlineIdent.Replay.Map.Check04

-- [observed] Kernel checks of origin-to-replay contexts and ordinary edges.
-- @ref LLP 0002.003#34-producers — retain an independently checked finite correspondence.
namespace SDscan.Split.InlineIdent
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem origin_replay_chunk_40 : originReplayChunk 40 = true := by decide +kernel
theorem origin_replay_chunk_41 : originReplayChunk 41 = true := by decide +kernel
theorem origin_replay_chunk_42 : originReplayChunk 42 = true := by decide +kernel
theorem origin_replay_chunk_43 : originReplayChunk 43 = true := by decide +kernel
theorem origin_replay_chunk_44 : originReplayChunk 44 = true := by decide +kernel
theorem origin_replay_chunk_45 : originReplayChunk 45 = true := by decide +kernel
theorem origin_replay_chunk_46 : originReplayChunk 46 = true := by decide +kernel
theorem origin_replay_chunk_47 : originReplayChunk 47 = true := by decide +kernel

end SDscan.Split.InlineIdent
