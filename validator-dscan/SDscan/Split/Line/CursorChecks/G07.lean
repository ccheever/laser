import SDscan.Split.Line.CursorChecks.G06

-- @ref LLP 0002.003#34-producers — check incoming cursor-monitor edges in bounded regions.
namespace SDscan.Split.Line
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem cursor_incoming_chunk_49 : cursorIncomingChunk 49 = true := by decide +kernel
theorem cursor_incoming_chunk_50 : cursorIncomingChunk 50 = true := by decide +kernel
theorem cursor_incoming_chunk_51 : cursorIncomingChunk 51 = true := by decide +kernel
theorem cursor_incoming_chunk_52 : cursorIncomingChunk 52 = true := by decide +kernel
theorem cursor_incoming_chunk_53 : cursorIncomingChunk 53 = true := by decide +kernel
theorem cursor_incoming_chunk_54 : cursorIncomingChunk 54 = true := by decide +kernel
theorem cursor_incoming_chunk_55 : cursorIncomingChunk 55 = true := by decide +kernel

end SDscan.Split.Line
