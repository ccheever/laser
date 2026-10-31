import SDscan.Split.Line.CursorChecks.G07

-- @ref LLP 0002.003#34-producers — check incoming cursor-monitor edges in bounded regions.
namespace SDscan.Split.Line
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem cursor_incoming_chunk_56 : cursorIncomingChunk 56 = true := by decide +kernel
theorem cursor_incoming_chunk_57 : cursorIncomingChunk 57 = true := by decide +kernel
theorem cursor_incoming_chunk_58 : cursorIncomingChunk 58 = true := by decide +kernel
theorem cursor_incoming_chunk_59 : cursorIncomingChunk 59 = true := by decide +kernel
theorem cursor_incoming_chunk_60 : cursorIncomingChunk 60 = true := by decide +kernel
theorem cursor_incoming_chunk_61 : cursorIncomingChunk 61 = true := by decide +kernel
theorem cursor_incoming_chunk_62 : cursorIncomingChunk 62 = true := by decide +kernel

end SDscan.Split.Line
