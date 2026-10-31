import SDscan.Split.InlineIdent.Replay.Forms.Definition

-- [observed] Kernel checks of the literal original memory forms.
-- @ref LLP 0002.003#34-producers — only checked physical instruction forms enter replay.
namespace SDscan.Split.InlineIdent
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem replay_source_memory_chunk_00 : replaySourceMemoryChunk 0 = true := by decide +kernel
theorem replay_source_memory_chunk_01 : replaySourceMemoryChunk 1 = true := by decide +kernel
theorem replay_source_memory_chunk_02 : replaySourceMemoryChunk 2 = true := by decide +kernel
theorem replay_source_memory_chunk_03 : replaySourceMemoryChunk 3 = true := by decide +kernel
theorem replay_source_memory_chunk_04 : replaySourceMemoryChunk 4 = true := by decide +kernel
theorem replay_source_memory_chunk_05 : replaySourceMemoryChunk 5 = true := by decide +kernel
theorem replay_source_memory_chunk_06 : replaySourceMemoryChunk 6 = true := by decide +kernel
theorem replay_source_memory_chunk_07 : replaySourceMemoryChunk 7 = true := by decide +kernel

end SDscan.Split.InlineIdent
