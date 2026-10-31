import SDscan.Split.Line.CursorChecks.G05

-- @ref LLP 0002.003#34-producers — check incoming cursor-monitor edges in bounded regions.
namespace SDscan.Split.Line
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem cursor_incoming_chunk_42 : cursorIncomingChunk 42 = true := by decide +kernel
theorem cursor_incoming_chunk_43 : cursorIncomingChunk 43 = true := by decide +kernel
theorem cursor_incoming_chunk_44 : cursorIncomingChunk 44 = true := by decide +kernel
theorem cursor_incoming_chunk_45 : cursorIncomingChunk 45 = true := by decide +kernel
theorem cursor_incoming_chunk_46 : cursorIncomingChunk 46 = true := by decide +kernel
theorem cursor_incoming_chunk_47 : cursorIncomingChunk 47 = true := by decide +kernel
theorem cursor_incoming_chunk_48 : cursorIncomingChunk 48 = true := by decide +kernel

end SDscan.Split.Line
