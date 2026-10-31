import SDscan.Split.Line.CursorData

-- @ref LLP 0002.003#34-producers — check incoming cursor-monitor edges in bounded regions.
namespace SDscan.Split.Line
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem cursor_incoming_chunk_0 : cursorIncomingChunk 0 = true := by decide +kernel
theorem cursor_incoming_chunk_1 : cursorIncomingChunk 1 = true := by decide +kernel
theorem cursor_incoming_chunk_2 : cursorIncomingChunk 2 = true := by decide +kernel
theorem cursor_incoming_chunk_3 : cursorIncomingChunk 3 = true := by decide +kernel
theorem cursor_incoming_chunk_4 : cursorIncomingChunk 4 = true := by decide +kernel
theorem cursor_incoming_chunk_5 : cursorIncomingChunk 5 = true := by decide +kernel
theorem cursor_incoming_chunk_6 : cursorIncomingChunk 6 = true := by decide +kernel

end SDscan.Split.Line
