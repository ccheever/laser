# Save interfaces

Use the lead's base compression and digest, delivery's GDReader, codec and
shape, and events' pending input validation once in the joined library.
History is pending. The saves manifest excludes these prerequisites.

## For the lead

The base/data.join change supplies all requested definitions. Archives owns gc_compact_save and gc_assemble_autosave.

The parser exposes gc_saves_parse and gc_saves_inspect. On code 0,
three u32 offsets per entry select the header, end of header and body
length prefix in the original save. Rows are columns then resources then
capabilities. Code 12 requests additional triples and 13 needs more
shape scratch. Discard all scratch after an error. Arguments and event
spans point to a length prefix. The writer contracts are in write.lsrk.
