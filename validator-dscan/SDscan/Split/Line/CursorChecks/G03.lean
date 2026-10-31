import SDscan.Split.Line.CursorChecks.G02

-- @ref LLP 0002.003#34-producers — check incoming cursor-monitor edges in bounded regions.
namespace SDscan.Split.Line
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem cursor_incoming_chunk_21 : cursorIncomingChunk 21 = true := by decide +kernel
theorem cursor_incoming_chunk_22 : cursorIncomingChunk 22 = true := by decide +kernel
theorem cursor_incoming_chunk_23 : cursorIncomingChunk 23 = true := by decide +kernel
theorem cursor_incoming_chunk_24 : cursorIncomingChunk 24 = true := by decide +kernel
theorem cursor_incoming_chunk_25 : cursorIncomingChunk 25 = true := by decide +kernel
theorem cursor_incoming_chunk_26 : cursorIncomingChunk 26 = true := by decide +kernel
theorem cursor_incoming_chunk_27 : cursorIncomingChunk 27 = true := by decide +kernel

end SDscan.Split.Line
