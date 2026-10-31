import SDscan.Split.Line.CursorChecks.G03

-- @ref LLP 0002.003#34-producers — check incoming cursor-monitor edges in bounded regions.
namespace SDscan.Split.Line
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem cursor_incoming_chunk_28 : cursorIncomingChunk 28 = true := by decide +kernel
theorem cursor_incoming_chunk_29 : cursorIncomingChunk 29 = true := by decide +kernel
theorem cursor_incoming_chunk_30 : cursorIncomingChunk 30 = true := by decide +kernel
theorem cursor_incoming_chunk_31 : cursorIncomingChunk 31 = true := by decide +kernel
theorem cursor_incoming_chunk_32 : cursorIncomingChunk 32 = true := by decide +kernel
theorem cursor_incoming_chunk_33 : cursorIncomingChunk 33 = true := by decide +kernel
theorem cursor_incoming_chunk_34 : cursorIncomingChunk 34 = true := by decide +kernel

end SDscan.Split.Line
