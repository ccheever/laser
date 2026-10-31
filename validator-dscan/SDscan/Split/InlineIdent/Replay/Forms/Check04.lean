import SDscan.Split.InlineIdent.Replay.Forms.Check03

-- [observed] Kernel checks of the literal original memory forms.
-- @ref LLP 0002.003#34-producers — only checked physical instruction forms enter replay.
namespace SDscan.Split.InlineIdent
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem replay_source_memory_chunk_32 : replaySourceMemoryChunk 32 = true := by decide +kernel
theorem replay_source_memory_chunk_33 : replaySourceMemoryChunk 33 = true := by decide +kernel
theorem replay_source_memory_chunk_34 : replaySourceMemoryChunk 34 = true := by decide +kernel
theorem replay_source_memory_chunk_35 : replaySourceMemoryChunk 35 = true := by decide +kernel
theorem replay_source_memory_chunk_36 : replaySourceMemoryChunk 36 = true := by decide +kernel
theorem replay_source_memory_chunk_37 : replaySourceMemoryChunk 37 = true := by decide +kernel
theorem replay_source_memory_chunk_38 : replaySourceMemoryChunk 38 = true := by decide +kernel
theorem replay_source_memory_chunk_39 : replaySourceMemoryChunk 39 = true := by decide +kernel

end SDscan.Split.InlineIdent
