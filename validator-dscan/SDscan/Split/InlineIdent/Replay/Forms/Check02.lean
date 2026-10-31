import SDscan.Split.InlineIdent.Replay.Forms.Check01

-- [observed] Kernel checks of the literal original memory forms.
-- @ref LLP 0002.003#34-producers — only checked physical instruction forms enter replay.
namespace SDscan.Split.InlineIdent
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem replay_source_memory_chunk_16 : replaySourceMemoryChunk 16 = true := by decide +kernel
theorem replay_source_memory_chunk_17 : replaySourceMemoryChunk 17 = true := by decide +kernel
theorem replay_source_memory_chunk_18 : replaySourceMemoryChunk 18 = true := by decide +kernel
theorem replay_source_memory_chunk_19 : replaySourceMemoryChunk 19 = true := by decide +kernel
theorem replay_source_memory_chunk_20 : replaySourceMemoryChunk 20 = true := by decide +kernel
theorem replay_source_memory_chunk_21 : replaySourceMemoryChunk 21 = true := by decide +kernel
theorem replay_source_memory_chunk_22 : replaySourceMemoryChunk 22 = true := by decide +kernel
theorem replay_source_memory_chunk_23 : replaySourceMemoryChunk 23 = true := by decide +kernel

end SDscan.Split.InlineIdent
