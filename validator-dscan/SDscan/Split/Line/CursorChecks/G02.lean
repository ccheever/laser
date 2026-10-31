import SDscan.Split.Line.CursorChecks.G01

-- @ref LLP 0002.003#34-producers — check incoming cursor-monitor edges in bounded regions.
namespace SDscan.Split.Line
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem cursor_incoming_chunk_14 : cursorIncomingChunk 14 = true := by decide +kernel
theorem cursor_incoming_chunk_15 : cursorIncomingChunk 15 = true := by decide +kernel
theorem cursor_incoming_chunk_16 : cursorIncomingChunk 16 = true := by decide +kernel
theorem cursor_incoming_chunk_17 : cursorIncomingChunk 17 = true := by decide +kernel
theorem cursor_incoming_chunk_18 : cursorIncomingChunk 18 = true := by decide +kernel
theorem cursor_incoming_chunk_19 : cursorIncomingChunk 19 = true := by decide +kernel
theorem cursor_incoming_chunk_20 : cursorIncomingChunk 20 = true := by decide +kernel

end SDscan.Split.Line
