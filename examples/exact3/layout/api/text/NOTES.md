## For the lead

No shared changes requested. Paragraph IDs are scoped to a session.
A line lookup takes an explicit non-recycled u64 arena identity.

Text vendors base snapshot 002 text.lsrk for UTF-8. Include that file
only once if another group also vendors this snapshot in its SOURCES.
Glyph storage uses five words in shared field order and the two safety
maps use one byte per bool. Paragraph IDs are offsets in a directory of
three-word slots. Pass the session byte store with every request.
