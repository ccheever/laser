import SDscan.Split.Line.CursorChecks.G04

-- @ref LLP 0002.003#34-producers — check incoming cursor-monitor edges in bounded regions.
namespace SDscan.Split.Line
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem cursor_incoming_chunk_35 : cursorIncomingChunk 35 = true := by decide +kernel
theorem cursor_incoming_chunk_36 : cursorIncomingChunk 36 = true := by decide +kernel
theorem cursor_incoming_chunk_37 : cursorIncomingChunk 37 = true := by decide +kernel
theorem cursor_incoming_chunk_38 : cursorIncomingChunk 38 = true := by decide +kernel
theorem cursor_incoming_chunk_39 : cursorIncomingChunk 39 = true := by decide +kernel
theorem cursor_incoming_chunk_40 : cursorIncomingChunk 40 = true := by decide +kernel
theorem cursor_incoming_chunk_41 : cursorIncomingChunk 41 = true := by decide +kernel

end SDscan.Split.Line
