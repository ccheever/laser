import SDscan.Split.InlineIdent.Replay.Forms.Check05

-- [observed] Kernel checks of the literal original memory forms.
-- @ref LLP 0002.003#34-producers — only checked physical instruction forms enter replay.
namespace SDscan.Split.InlineIdent
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem replay_source_memory_chunk_48 : replaySourceMemoryChunk 48 = true := by decide +kernel
theorem replay_source_memory_chunk_49 : replaySourceMemoryChunk 49 = true := by decide +kernel
theorem replay_source_memory_chunk_50 : replaySourceMemoryChunk 50 = true := by decide +kernel
theorem replay_source_memory_chunk_51 : replaySourceMemoryChunk 51 = true := by decide +kernel
theorem replay_source_memory_chunk_52 : replaySourceMemoryChunk 52 = true := by decide +kernel
theorem replay_source_memory_chunk_53 : replaySourceMemoryChunk 53 = true := by decide +kernel
theorem replay_source_memory_chunk_54 : replaySourceMemoryChunk 54 = true := by decide +kernel
theorem replay_source_memory_chunk_55 : replaySourceMemoryChunk 55 = true := by decide +kernel

end SDscan.Split.InlineIdent
