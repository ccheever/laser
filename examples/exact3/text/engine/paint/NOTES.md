## For the lead

The paint runtime links the published implementations through the
native TeInkBank owner. The portable library still exposes individual
steps over caller slices. Please include ink.lsrk with session.lsrk in
the joined owner build. Both are listed in native.txt. The native
owner compiler accepts sibling records but needs executable functions
in the entry, so oracle/ink.py assembles the existing shared sources
by content. No local fork of a shared definition is needed.

* **PaintJob and Ends.** The owner starts te_paint_trim before
  te_end_open. It publishes fit, places and hyphen once, or cancels an
  unconsumed trim on drop. Please expose the actual PreparedCore slot
  and shared session to all readers along with a final release hook.
  TeCoreLease currently scopes the paint projection. The PreparedCore
  data belongs to the caller. The end walk only borrows requested rows.
* **Flow and bidi.** Please expose a loan of the prepared slots,
  columns, original and resolved classes and levels with a window
  origin. TeCellColumn requires a zero byte origin. The current
  candidate rebases each projected window. Compacted classes have
  no original payload to lend. Paint reads levels only.
* **Shaping and discretionary text.** Please expose a constructor
  for a requested IsolatedShape with target, selection and Edges.
  IsolatedShape::new is private to shaping.rs. Today a cache miss
  still goes through CachedRun::line_source to get that payload.
  TeShapeWait needs typed completion and failure payload handles.
  Also expose prepared discretionary rows once per paragraph with a
  cell-key lookup alongside the end-key lookup.
* **Cached lines.** Please lend prepared run ranges, frozen glyphs,
  cluster keys and safety words behind each run ID. A candidate
  stores only visited runs and requested safety words. It cannot
  borrow an entire paragraph through suspension.
* **Alignment.** The shared group map supplies box offsets. Please
  expose frozen box fonts, edge values and style links plus an exact
  layout resolver for Calc and authored percentages. TeBoxRange only
  links the payload ID. TePaintExtent supplies numeric fields the
  unchanged walker reads. TeExtent has above_bits and below_bits.
* **Pieces and publication.** The runtime allocates a TePieceKey
  arena for member IDs and one for each member with descendants.
  Please publish a retirement API accepting the owned piece,
  fragment and run blocks with acknowledgement from FragmentArena.
  TePlacement has an ID but the published Line buffers still need a
  payload owner and transfer into the layout queue.

The earlier bidi inventory mismatch is resolved in the lead's current
checker. All six paint rows can now use physical Rust line counts.

At merge 82f30fecaf the common inventory accepted all rows, but the
joined source check reported `production sources missing from joined
program: ['itemize/buffer.lsrk']`. Please add TeItemizeBuffer to the
lead's owners list. For this exact error our optional joined check adds
that owner to the input list and repeats the full source check. This
leaves the shared checkout and itemize manifest unchanged.
