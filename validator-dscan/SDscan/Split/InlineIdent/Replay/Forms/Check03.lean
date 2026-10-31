import SDscan.Split.InlineIdent.Replay.Forms.Check02

-- [observed] Kernel checks of the literal original memory forms.
-- @ref LLP 0002.003#34-producers — only checked physical instruction forms enter replay.
namespace SDscan.Split.InlineIdent
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem replay_source_memory_chunk_24 : replaySourceMemoryChunk 24 = true := by decide +kernel
theorem replay_source_memory_chunk_25 : replaySourceMemoryChunk 25 = true := by decide +kernel
theorem replay_source_memory_chunk_26 : replaySourceMemoryChunk 26 = true := by decide +kernel
theorem replay_source_memory_chunk_27 : replaySourceMemoryChunk 27 = true := by decide +kernel
theorem replay_source_memory_chunk_28 : replaySourceMemoryChunk 28 = true := by decide +kernel
theorem replay_source_memory_chunk_29 : replaySourceMemoryChunk 29 = true := by decide +kernel
theorem replay_source_memory_chunk_30 : replaySourceMemoryChunk 30 = true := by decide +kernel
theorem replay_source_memory_chunk_31 : replaySourceMemoryChunk 31 = true := by decide +kernel

end SDscan.Split.InlineIdent
