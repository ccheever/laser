import SDscan.Split.InlineIdent.Replay.Map.Check07

-- [observed] Kernel checks of origin-to-replay contexts and ordinary edges.
-- @ref LLP 0002.003#34-producers — retain an independently checked finite correspondence.
namespace SDscan.Split.InlineIdent
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem origin_replay_chunk_64 : originReplayChunk 64 = true := by decide +kernel
theorem origin_replay_chunk_65 : originReplayChunk 65 = true := by decide +kernel
theorem origin_replay_chunk_66 : originReplayChunk 66 = true := by decide +kernel
theorem origin_replay_chunk_67 : originReplayChunk 67 = true := by decide +kernel
theorem origin_replay_chunk_68 : originReplayChunk 68 = true := by decide +kernel
theorem origin_replay_chunk_69 : originReplayChunk 69 = true := by decide +kernel
theorem origin_replay_chunk_70 : originReplayChunk 70 = true := by decide +kernel
theorem origin_replay_chunk_71 : originReplayChunk 71 = true := by decide +kernel

end SDscan.Split.InlineIdent
