import SDscan.Split.InlineIdent.Replay.Forms.Check04

-- [observed] Kernel checks of the literal original memory forms.
-- @ref LLP 0002.003#34-producers — only checked physical instruction forms enter replay.
namespace SDscan.Split.InlineIdent
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem replay_source_memory_chunk_40 : replaySourceMemoryChunk 40 = true := by decide +kernel
theorem replay_source_memory_chunk_41 : replaySourceMemoryChunk 41 = true := by decide +kernel
theorem replay_source_memory_chunk_42 : replaySourceMemoryChunk 42 = true := by decide +kernel
theorem replay_source_memory_chunk_43 : replaySourceMemoryChunk 43 = true := by decide +kernel
theorem replay_source_memory_chunk_44 : replaySourceMemoryChunk 44 = true := by decide +kernel
theorem replay_source_memory_chunk_45 : replaySourceMemoryChunk 45 = true := by decide +kernel
theorem replay_source_memory_chunk_46 : replaySourceMemoryChunk 46 = true := by decide +kernel
theorem replay_source_memory_chunk_47 : replaySourceMemoryChunk 47 = true := by decide +kernel

end SDscan.Split.InlineIdent
