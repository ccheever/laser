## For the lead

The graph test joins lists before graph. Paragraph IDs are scoped to a session.
A line lookup takes an explicit non-recycled u64 arena identity.

Text vendors base snapshot 007 text.lsrk for UTF-8. Include that file
only once if another group also vendors this snapshot in its SOURCES.
Glyph storage uses five words in shared field order and the two safety
maps use one byte per bool. Paragraph IDs are offsets in a directory of
three-word slots. Pass the session byte store with every request.

### Lines after aa4e82d684

The runtime now takes the writer from shared/glyph_hash.lsrk,
the cache service from shared/inline_cache.lsrk and the graph holds
and reader tokens from shared/line_holds.lsrk. The K owner retains
the cache descriptor. It uses one isolated session per Rust slot.
The named writer returns the exact six typed writes for a host Hasher.
The group gate includes the lead's three shared test files.

Three Rust boundaries still need a shared consumer change.

* LineTable::records returns Rc<Vec<LineRecord>>. A LaLineView has no
  way to observe the last clone of this Rc. To delete the view directory,
  let the graph accept the move-only view and explicitly call view_end
  on the last reader. Keep the queue slot and Steps handoff with graph.
* InlineCacheTable::as_any_mut may project a different object per call.
  A closed provider needs the concrete K payload, projection, initializer,
  visit and close operations of each caller. A future Rust FnOnce with
  arbitrary captures and return type cannot be represented by a named
  K operation. The host still owns that object and its checked borrow.
* An arbitrary generic Hasher needs a foreign writer with a borrowed
  context. The named K writer handles the fixed stream. Rust still
  forwards it to the caller's write, write_usize and write_i32 methods.

### Shaping after aa4e82d684

The runtime imports postings.lsrk and the generated exchange.lsrk.
The shared shape_dispatch operations issue and dispose of the input,
collect the row ID, acknowledge the batch, dispatch the named provider
and read the stored run. The deterministic Rust method is synchronous.
Its K posting has one row per window and keeps the paragraph reference
until disposal returns 2. ID zero belongs to that isolated loan.
The long-lived host posting directory in job.rs belongs to jobs.

The published signatures leave these cases open.

* A borrowed Rust str returned by ShapeParagraph::as_str, AsRef and
  Deref must remain valid beyond the owner call. The lead would need
  a stable read loan tied to the owner's lifetime to remove the Rust
  String view. ShapeParagraph::ptr_eq and the graph also expose Rc
  allocation identity.
* Public ShapedRun owns Box<[Glyph]> and two optional Vec<bool> maps.
  Removing the typed return buffers needs consumers to take the shared
  run and the retained glyph and flag pages through their final use.
* The named shaper and collector support known K providers. The Rust
  API still accepts new implementations of Shaper and returns arbitrary
  borrowed dyn CollectShapes objects. It needs a provider-specific K
  implementation or an open foreign callback with that lifetime.
* The posting path validates the font size, context and glyph advances.
  Direct deterministic shape accepts nonfinite advances, invalid font
  sizes and context endpoints inside a scalar. These cases use the
  original K shape entry. Preserve a direct operation for this contract.

### Long paragraphs in the native overlay

Keep the original text and paragraph slot for the full request.
The private native bridge borrows a valid str. It passes endpoint
bytes to K with u64 offsets. For paragraphs over 1 MiB K selects
the next scalar-aligned page in visual order. A posting on that
page uses page-local ranges, a page-local digest and a temporary
slot. The original source stays borrowed throughout. Before the
adapter materializes any glyphs K checks and restores their absolute
cluster offsets. Public run validation requires target.end to fit
u32. Direct shape checks each emitted cluster instead. An empty
target beyond the cluster limit remains a valid direct shape.

The shared job wire still uses LaRange and LaSpan. These native
exports do not widen persisted job ranges. A consumer needing
longer persisted inputs would need page identity and 64-bit offsets
on the shared wire. The text group has kept SOURCES unchanged.

## Graph handoff

The session initializes two zeroed u32 loans. Pass an index of at least
five words and a separate block store. Preserve offsets on growth. A fresh
index can fit one live list in eleven words, then eighteen more per list.
The first store word is the high-water mark. Offers use
la_line_offer(store, data, count) and return a nonzero block or zero on
refusal. See lines.lsrk and oracle/pack.rs for field order. Every payload
is immutable after preparation. Inactive extension words may be zero.

Call la_line_intern_of(block) or la_line_intern_new(block, hash). The
session keeps the job across la_interned_lines_poll calls. Poll status 0
yields, 1 transfers the offer, 2 finds an equal list and leaves the
offer with the lookup. A foreign arena takes priority over credit. In the original arena a
zero-credit poll yields before the finished-cursor check. Status 3 identifies a foreign arena, 4 a finished
cursor, 5 a short index loan and 6 exhaustion. On 5 grow and retry.
Cancellation and a redundant offer go to la_line_intern_drop. Unpolled
offers can be taken back through la_line_intern_into_records.

la_interned_lines_records is a temporary view. Use la_interned_lines_read
and la_interned_lines_end_read to keep a block across release. A graph
install needs la_interned_lines_retain before publication. Undo that
hold if insertion fails. Send the fragment's Lines request to
la_interned_lines_release. A result of LA_LINE_NONE means unknown ID.
Zero means there is no queued work. Any other block is an Items cursor.
Reserve queue room before detaching the owner. See oracle/graph.lsrk for
the handoff to la_graph_complete.

Read records from a live span with la_line_record_read at the current
word offset and advance with la_line_end. The glyph, text_range and
atomic accessors take a zero-based element number. No step is queued for
a list of eight records or fewer. For longer lists, requeue after every
false result from la_line_retire_step. A true result means the iterator
was empty at entry and its block has been released.


## Storage after the independent audits

The low bit of word 9 remains the forced flag. Bit 31 signals a second
plane of equal length with the upper words of native source indices.
The shared typed accessors still return u32 ranges. For a full native
index use la_line_native_index with the record offset and the absolute
offset of the lower word. Advance with la_line_end in either format.

Keep the paragraph directory zeroed on creation and append zeroed
slots when growing it. The last unused slot can cache a contiguous
allocation prefix. Release and extension invalidate that cache.
Offer allocation appends at the high-water mark, reclaims the last
block on free, and merges interior holes under pressure. No live
block moves. Isolated holes between live records can still require a
larger loan.

## Retained native storage

The normal SOURCES list is unchanged. For the Rust suite overlay,
oracle/owner.py builds a separate LaTextStorage owner. It substitutes
whole Arena loans for the store and tree parameters in the same index,
line, and intern bodies. That build exposes only session methods.
The K index maps each live ID to a reusable slot. Native users keep
an optional typed Rc at that slot to meet LineTable's return contract.
No Rust map participates in lookup. A paragraph holds its UTF-8 bytes
and rolling hash in one K session per page. Each fresh owner resumes
the previous page's hash. Rust stores the session handles in order. A stable Rust String view holds
the bytes K copies out at construction, followed by any suffix K emits.
The owner cannot lend a borrowed reference across the return boundary.

The owner finish operation disposes of a packed block in constant
time once it has been unlinked. It returns 0 to keep a view, 1 to
return it for the graph's normal retirement, or 2 to detach it with
an outside reader. The graph still owns each original typed value.
Portable callers keep using the queue protocol above.

The native ABI also uses oracle/adapter_ops.lsrk for record equality,
hash credit, wide request ordering and validation. These exports do
not change the shared declarations or the SOURCES order.
