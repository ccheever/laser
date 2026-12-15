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

Migration report accumulation uses game/data/migration.lsrk verbatim.
Tree supplies index_types.lsrk and vendor/game/data/index.lsrk before
saves. The standalone join includes exactly those two Tree paths. This
group supplies the two migration record declarations from game/data and
no duplicate GDTree. Move that projection into the shared data join if
a second provider needs it.

For typed load, please expose the History owner's detached constructor,
rebuild and commit/discard operations for a loaded World. The load needs
schema-selected argument and resource codecs, capability load and closed
migration dispatch per game. No edit to the current frozen values is
required for the parser, report, writer and adoption decisions.

The aggregate join at 9a723f226 passed native64 and wasm32 Lean on
2f0700f0. The optional group ledger command stops before reaching saves
with `AssertionError: ('delivery', '378c10b84def2dd2baa2c8a5c6f9fd7d15c7f5fe')`.
The aggregate receipt has dc92ac9b. Please refresh the shared receipts.
The saves rows match GROUPS.tsv and the brief's newline convention.
