import SDscan.Split.InlineIdent.Replay.Forms.Check07

-- [observed] Kernel checks of the literal original memory forms.
-- @ref LLP 0002.003#34-producers — only checked physical instruction forms enter replay.
namespace SDscan.Split.InlineIdent
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem replay_source_memory_chunk_64 : replaySourceMemoryChunk 64 = true := by decide +kernel
theorem replay_source_memory_chunk_65 : replaySourceMemoryChunk 65 = true := by decide +kernel
theorem replay_source_memory_chunk_66 : replaySourceMemoryChunk 66 = true := by decide +kernel
theorem replay_source_memory_chunk_67 : replaySourceMemoryChunk 67 = true := by decide +kernel
theorem replay_source_memory_chunk_68 : replaySourceMemoryChunk 68 = true := by decide +kernel

end SDscan.Split.InlineIdent
