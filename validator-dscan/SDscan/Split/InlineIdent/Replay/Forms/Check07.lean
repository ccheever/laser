import SDscan.Split.InlineIdent.Replay.Forms.Check06

-- [observed] Kernel checks of the literal original memory forms.
-- @ref LLP 0002.003#34-producers — only checked physical instruction forms enter replay.
namespace SDscan.Split.InlineIdent
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem replay_source_memory_chunk_56 : replaySourceMemoryChunk 56 = true := by decide +kernel
theorem replay_source_memory_chunk_57 : replaySourceMemoryChunk 57 = true := by decide +kernel
theorem replay_source_memory_chunk_58 : replaySourceMemoryChunk 58 = true := by decide +kernel
theorem replay_source_memory_chunk_59 : replaySourceMemoryChunk 59 = true := by decide +kernel
theorem replay_source_memory_chunk_60 : replaySourceMemoryChunk 60 = true := by decide +kernel
theorem replay_source_memory_chunk_61 : replaySourceMemoryChunk 61 = true := by decide +kernel
theorem replay_source_memory_chunk_62 : replaySourceMemoryChunk 62 = true := by decide +kernel
theorem replay_source_memory_chunk_63 : replaySourceMemoryChunk 63 = true := by decide +kernel

end SDscan.Split.InlineIdent
