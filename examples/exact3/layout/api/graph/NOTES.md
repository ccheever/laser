# Joining graph

Use [SOURCES](SOURCES) in order after the lead's shared, unit and core
join and the lists group. Graph calls la_constraint_space_normalize_for,
la_node_key_page_key_slot and the page get-or-insert and insert operations.
The ABI in oracle/adapter is test scaffolding and stays out of that join.

## Session loans

Start a session with la_fragment_arena_default and a distinct u64 session
identity. For capacity N lend 4 + 5N u32 slot words and 26N u64 fragment
words. Initialize a FIFO with at least one header word plus one u64 per
available task. The slot header needs at least four words even for a
zero-capacity session. On growth preserve the old slot and row words,
zero the extension and call la_graph_reindex. For FIFO growth call
la_graph_grow_queue with a disjoint fresh buffer. Use the same session's
buffers for every operation. No table loan survives a call.

* Reserve the list and value services before inserting. la_graph_holds
  writes up to six (tag, id) u64 requests in order, including duplicates.
  A transferred space already owns its own reference. Its outgoing edges
  still need separate holds. Pass newly acquired child IDs once, or an
  empty slice when the list transfers its held edges. On refusal cancel
  the reservations with their producers. On success transfer them once.
  A copied fragment or cache hit is borrowed. Check contains before get.
* la_release_queue_drain consumes the internal prefix. Service the next
  request only if it is nonzero and the call did not refuse. One completed
  request spends one additional step. For inline children return their
  IDs in order to la_graph_retire. For a chunk give the current child
  and optional continuation. For Children return a chunk when the last
  owner left and the remaining list or directory to la_graph_complete.
  For space return both outgoing holds. For lines return optional steps.
  For Items suspend, drop the loan, step the owner and resume. Keep a
  refused cursor and retry resume after growth without stepping twice.
* Cache storage uses 132 u64 words per node. The four layout and four
  measure slots start at 0 and 12. Intrinsic groups start at 24 and 60.
  A finished store requires a reserved frame-space release. Give the
  frame's exclusion and token IDs to the operation, then consume the
  frame-space hold at the producer on success. Before dropping a node
  cache, transfer its observation to observe for release.
* Flags use three words per node. The column directory uses five words
  per node. Initialize both with zeros. Keep immutable column payloads
  and their piece arrays alive while any reader holds the record. Pass
  the exact previous ID sequence from that record to replacement. The
  first element is content. Retirement transfers the cursor to Items.
  Lend a zeroed pair of u32 words to la_graph_column_step. Each poll
  takes the number of columns and current piece count, zero after the
  last column. A high word of 1 releases the piece in the low word,
  2 drops that column and 3 releases content. Zero ends the cursor.

## For the lead

No shared changes requested. Graph uses the production manifests for
lengths, text, lists and tree with core and the shared vendor snapshots.
The graph check joins peer ABI helpers only under oracle. The Cargo
mirror delegates page operations, interning, child chunks and line
storage to K. The independent graph trace uses stock peers so its
observation boundary remains identical to the reference.

The calculation call in the reparent case now uses an independent
LaCalcTable and a seven-word row, then la_tree_import_calc. The runtime
fixture uses the same API. The expression and assertions were retained.
