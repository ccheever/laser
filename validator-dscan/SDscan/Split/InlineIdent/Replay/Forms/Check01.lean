import SDscan.Split.InlineIdent.Replay.Forms.Check00

-- [observed] Kernel checks of the literal original memory forms.
-- @ref LLP 0002.003#34-producers — only checked physical instruction forms enter replay.
namespace SDscan.Split.InlineIdent
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem replay_source_memory_chunk_08 : replaySourceMemoryChunk 8 = true := by decide +kernel
theorem replay_source_memory_chunk_09 : replaySourceMemoryChunk 9 = true := by decide +kernel
theorem replay_source_memory_chunk_10 : replaySourceMemoryChunk 10 = true := by decide +kernel
theorem replay_source_memory_chunk_11 : replaySourceMemoryChunk 11 = true := by decide +kernel
theorem replay_source_memory_chunk_12 : replaySourceMemoryChunk 12 = true := by decide +kernel
theorem replay_source_memory_chunk_13 : replaySourceMemoryChunk 13 = true := by decide +kernel
theorem replay_source_memory_chunk_14 : replaySourceMemoryChunk 14 = true := by decide +kernel
theorem replay_source_memory_chunk_15 : replaySourceMemoryChunk 15 = true := by decide +kernel

end SDscan.Split.InlineIdent
