import SDscan.Split.Line.CursorChecks.G00

-- @ref LLP 0002.003#34-producers — check incoming cursor-monitor edges in bounded regions.
namespace SDscan.Split.Line
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem cursor_incoming_chunk_7 : cursorIncomingChunk 7 = true := by decide +kernel
theorem cursor_incoming_chunk_8 : cursorIncomingChunk 8 = true := by decide +kernel
theorem cursor_incoming_chunk_9 : cursorIncomingChunk 9 = true := by decide +kernel
theorem cursor_incoming_chunk_10 : cursorIncomingChunk 10 = true := by decide +kernel
theorem cursor_incoming_chunk_11 : cursorIncomingChunk 11 = true := by decide +kernel
theorem cursor_incoming_chunk_12 : cursorIncomingChunk 12 = true := by decide +kernel
theorem cursor_incoming_chunk_13 : cursorIncomingChunk 13 = true := by decide +kernel

end SDscan.Split.Line
