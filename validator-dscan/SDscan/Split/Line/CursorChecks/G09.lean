import SDscan.Split.Line.CursorChecks.G08

-- @ref LLP 0002.003#34-producers — check incoming cursor-monitor edges in bounded regions.
namespace SDscan.Split.Line
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem cursor_incoming_chunk_63 : cursorIncomingChunk 63 = true := by decide +kernel
theorem cursor_incoming_chunk_64 : cursorIncomingChunk 64 = true := by decide +kernel
theorem cursor_incoming_chunk_65 : cursorIncomingChunk 65 = true := by decide +kernel
theorem cursor_incoming_chunk_66 : cursorIncomingChunk 66 = true := by decide +kernel
theorem cursor_incoming_chunk_67 : cursorIncomingChunk 67 = true := by decide +kernel
theorem cursor_incoming_chunk_68 : cursorIncomingChunk 68 = true := by decide +kernel
theorem cursor_incoming_chunk_69 : cursorIncomingChunk 69 = true := by decide +kernel

end SDscan.Split.Line
