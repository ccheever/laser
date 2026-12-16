# Stable K modules for layout API consumers

Copy each module and its named imports as siblings. Import the records
you name directly from their defining file. A changed record layout will
get a new name. The files ending in `_tests.lsrk` are consumers only.

## External consumers

Counts are the requesting owners' overlapping line totals in SEAMS.tsv.
For each sibling importing exchange.lsrk vendor the public record closure
generated from shared.lsrk by oracle/imports.py. Use a single exchange
module for all siblings. The examples below use original, session-local
IDs. The caller must pass the same backing arenas on every access.

| Consumer | Lines | Type or operation | Files to vendor |
|---|---:|---|---|
| text/engine | 9,909 | TextStyle, FontStyle, FontId, Direction, VerticalAlign | shared/resolved_text.lsrk, exchange.lsrk |
| text/engine | 9,172 | ShapeParagraph | shared/paragraph_loans.lsrk, exchange.lsrk, text/paragraph.lsrk |
| text/engine | 8,007 | Shaper, ShapeRequest, ShapeTicket, ShaperCapabilities, ShapeFailure | shared/engine_shaping.lsrk, shared/postings.lsrk, shared/shape_dispatch.lsrk, exchange.lsrk |
| text/engine | 6,468 | Glyph, FontMetrics, ShapedRun | shared/run_pages.lsrk, shared/postings.lsrk, shared/resolved_text.lsrk, exchange.lsrk |
| layout/corpus | 6,184 | BoxStyle, TextStyle, CalcTable, AuthoredPercentage | shared/corpus_style.lsrk, shared/calculations.lsrk, shared/calc_values.lsrk, shared/paragraph_loans.lsrk, exchange.lsrk |
| text/engine | 5,540 | NodeKey, LineSelectionExtension, LineTextRange, LineGlyph, LineAtomic, LineRecord | shared/line_publication.lsrk, exchange.lsrk |
| gpu/metal | 4,188 | Binding, PipelineDesc, ComputePipelineDesc, TextureDesc, PassDesc, IndexFormat | shared/metal_device.lsrk |
| text/engine | 4,053 | FragmentArena, Budget | shared/release_batches.lsrk, shared/grid_fragments.lsrk, exchange.lsrk, graph/SOURCES |
| layout/grid | 3,731 | ChildList | shared/grid_children.lsrk, lists/SOURCES |
| gpu/metal | 3,340 | BakedMetalVariant, MetalStageSlots, MetalTarget | shared/metal_manifest.lsrk |
| layout/grid | 3,231 | BoxChildren, NodeKey | tree/children.lsrk, shared.lsrk, tree/windows.lsrk for wide cursors |
| layout/grid | 3,026 | ConstraintSpace, QuestionKind | shared/grid_questions.lsrk, lists/store.lsrk, lists/space.lsrk |
| layout/grid | 2,821 | FragmentArena, FragmentId | shared/grid_fragments.lsrk, graph/SOURCES |
| layout/grid | 2,527 | LaneCheckpoint | shared/grid_checkpoint.lsrk, shared/grid_children.lsrk |
| layout/grid | 2,502 | OutOfFlow | shared/grid_flow.lsrk, projection.lsrk |
| layout/corpus | 2,417 | FragmentId, ScrollGeometry, LineRecord, ShapeRequest, ShapedRun | shared/corpus_views.lsrk, shared/layout_walk.lsrk, shared/line_publication.lsrk, shared/engine_shaping.lsrk, shared/run_pages.lsrk |
| layout/corpus | 2,383 | SimpleTree, LayoutTree, NodeKey | shared/corpus_views.lsrk, shared/corpus_style.lsrk, shared/paragraph_loans.lsrk, shared/grid_tree.lsrk |
| layout/corpus | 2,111 | LayoutJob, LayoutReleases, SolverRegistry, SolverFactory, LayoutSession | shared/corpus_session.lsrk, shared/layout_job.lsrk, shared/factories.lsrk, shared/frames.lsrk, shared/solvers.lsrk, shared/layout_walk.lsrk, shared/release_batches.lsrk |
| layout/grid | 1,808 | LayoutTree, TextScan | shared/grid_tree.lsrk, tree/SOURCES |
| apple | 864 | FontId, Shaper, LayoutUnit, TextStyle | shared/resolved_text.lsrk, shared/shape_dispatch.lsrk, vendor/layout/unit/lib.lsrk |
| layout/flex | 0 | OutOfFlow | shared.lsrk, projection.lsrk |
| layout/flex | 0 | BoxChildren | shared.lsrk, tree/children.lsrk |

### Read-only text and face tables

Vendor shared/resolved_text.lsrk as a sibling. Use a fresh u64 owner
for each pair of append-only arenas. Call la_face_publish with the
provider's live host ID, exact sized LaFontInstance and LaFontMetrics.
Use the previous arena length as the ID on successful publication.
The host holds both resources while this face is live. A background
task or Apple positioning pass takes la_face_retain before the original
owner can leave. la_face_release returns 0 for refusal, 1 while pinned
and 2 exactly once for the provider to release the font and shaper.

Pass the style's own LaTextProperties arena and the tree's default
properties to la_text_resolve. Match both the face index and the
binary32 bits of the computed font size. The style retains its
authored font instance and vertical-align length. la_text_resolved
checks owner, row and live face before a read through rows.at(id).
Keep a face hold for the entire read. Direction is 0 for LTR and 1
for RTL. The six white-space modes follow Rust declaration order.
height is the used optional raw LayoutUnit in 1/64 pixels. A numeric
line height is multiplied by the current font size in f64 and truncated
once. The explicit line height is used when the number is absent.
See shared/resolved_text_tests.lsrk for boundary and expiry cases.

### Pending paragraphs

Vendor shared/paragraph_loans.lsrk and exchange.lsrk. Start with one
live LaShapeParagraph from text/paragraph.lsrk. On successful
la_paragraph_publish move that reference to the new row. The row ID
is the old rows.len. Freeze the same UTF-8 bytes and slot through
final release. Keep one non-recycled owner per directory. The table
does not reuse IDs when the allocator recycles text offsets.

la_paragraph_retain gives a suspended task its own hold. Borrow the
immutable source after la_paragraph_live. la_paragraph_range returns
an absolute LaSpan for a relative half-open byte range and checks
u64 endpoints before narrowing. la_paragraph_read copies exactly the
requested bytes or refuses before writing. A byte range may split a
scalar. Use the existing shape request validator for string ranges.
la_paragraph_release returns 0 on refusal, 1 while pinned and 2 once
for the provider to retire the underlying reference. At 2 pass the
stored source to la_shape_paragraph_release. Individual paragraph
storage remains bounded by a u32 byte loan.

### Host operations and batches

Vendor shared/engine_shaping.lsrk and shared/postings.lsrk as siblings
of exchange.lsrk. Start a sealed LaPosting with the operations below.
Move it into la_engine_batch once. LaShapeProvider carries the host
ID, opaque caller context, fallback window limit, edit locality and
LaShaperCapabilities. Keep that pair unique until the provider has
acknowledged any cancellation. la_engine_issue binds the range and
la_engine_resume with ready=false preserves it across polls.

Use la_engine_query with a full LaShapeTicket. Operation 0 requests
shaping, 1 fallback over an absolute UTF-8 window, 2 paragraph word
boundaries and 3 face metrics. Pass the original byte store. The
returned LaHostQuery identifies the host, context, posting row and
target. Read the row's LaShapeInput for language, size, features,
metric revision and surrounding context. Dispatch to the named host
with these IDs. Return fallback ranges relative to the window and
LaSegmentation offsets relative to the paragraph. Host implementations
own those response buffers. The dispatcher supplies no platform fonts.

After ready=true, la_engine_receive accepts each success or failure
once. Failure values 0, 1 and 2 mean unavailable, session closed and
invalid reply. Run the existing posting checker and la_post_finish
before any read. la_engine_cancel invalidates the batch immediately.
Stop the host and give each remaining original posting hold to the
release queue. Already retained runs stay live until their last drop.
A terminal batch cannot be resumed or cancelled again.

### Checked runs and glyph pages

Vendor shared/run_pages.lsrk with shared/postings.lsrk,
shared/resolved_text.lsrk and their common exchange.lsrk. Bind a
LaRunKey to the exact ticket, posting row, host and resolved face.
Hold the returned face at the request size on behalf of this run.
A fallback may substitute the catalogue index. Keep the provider's
five-word glyph store and safety bytes immutable until retirement.

la_run_live rejects stale tickets, failed or unchecked replies and
closed faces. It permits reading rows.at(key.id).run and
faces.at(key.face).metrics while a hold is live. la_run_retain
takes another posting reference before a yield. la_run_read
checks both page lengths before copying a LaRunSample. It returns
the original cluster, binary32 advance and offsets, all seven
metrics and each safety flag as absent (0), safe (1) or unsafe (2).
Use la_shape_dispose once per hold. On its final 2, retire the pages
and call la_face_release. One publication or cancellation consumes
the outstanding request through the batch protocol above.

### Corpus declarations and authored math

Vendor shared/corpus_style.lsrk and shared/calculations.lsrk beside
exchange.lsrk. Start LaCorpusStyle at revision zero for a fresh slot,
or copy the live row before a change. la_corpus_inherit checks the
parent revision, copies the inherited text style and writing context,
and preserves the child's box and source. Apply property overrides
to that value, then call la_corpus_declare with the track arena.
It checks both spans, rejects stale revisions and publishes the
complete new row. Check la_corpus_style_has before reading a view.
Access the provider's source through shared/paragraph_loans.lsrk.

Use la_corpus_literal to preserve both authored coefficient halves,
the signed exponent and both floating-point encodings. Pass its
LaCalcBits to la_calcs_linear or as a LaCalcInstruction literal to
la_calcs_encode. Use shared/calc_values.lsrk and the lengths module
for comparisons and resolution. A grid span names LaGridTrackSize
values, including the pair of indices for minmax. Freeze referenced
tables throughout a borrow. A declaration cannot replace a row
while an older borrowed view remains in use.

### Reversible line publication

Vendor shared/line_publication.lsrk and exchange.lsrk. Start a
LaLineTransfer with la_line_transfer. Each generation slot is zero
for a vacancy or one plus the live generation as u64. la_line_stage
validates the source node, the three spans and each atomic node
before transferring the record to the pending directory. Keep the
generation directory and all backing pages frozen through finish.

On provider refusal call la_line_finish with accepted=false. It
restores the original transfer and marks the pending row withdrawn.
On acceptance the directory owns the record and its three page loans.
la_line_published checks owner, slot and final publication before the
consumer reads the complete row. Glyphs, text ranges and atomic bounds
keep the source ranges and the line carries its selection extension.
Never duplicate a transfer token.

### Charged cancellation and retirement

Vendor shared/release_batches.lsrk and exchange.lsrk. Start a
LaReleaseOwner with the non-recycled FragmentArena session. A
LaReleaseBatch names job, posting, paragraph, line or graph holds
(kinds 1 through 5) in the original owner's directory. Transfer
each nonempty range with la_release_defer. Success clears the
source count. Keep the owner available after its job disappears.

Use la_release_poll with the same owner and LaBudget. A successful
poll spends one unit, saturates spent and issues at most 256 records
from the head job. Keep queue.serial and the granted prefix across a
yield. Process only that prefix with the typed provider. For graph
holds use shared/grid_fragments.lsrk on the live graph queue. For a
cancelled shaping batch, stop the host before disposing of the
posting rows. Acknowledge only completed records with la_release_ack.
The caller advances its local span after a partial acknowledgement.
Resume the same grant until active reaches zero. No second poll can
claim it. Reentrant releases append behind the head. No payload
destructor runs during enqueue.

### Corpus tree and exact fragment visits

Vendor shared/corpus_views.lsrk and shared/layout_walk.lsrk beside
exchange.lsrk. Register one LaCorpusNode per slot with la_corpus_register
and its range in an ordered Arena[LaNodeKey]. Registration permits
forward edges. la_corpus_child checks both keys against the current
session and job before exposing a child. la_corpus_node permits a
read of the style ID and revision, paragraph and fragment options.
Use the style and paragraph checks above. Freeze the directories and
keep the named holds until the job and its last borrowed view close.

For each accepted LaLayoutFragment publish a matching LaRawFragment
at the same index with the full source key, overflow, optional scroll
geometry and line directory. Use la_layout_borrow to start a fresh
walk, then la_corpus_next with a separate Arena[LaRawVisit]. Results
0, 1 and 2 mean refusal, visit and end. The visit ID indexes both
arenas. Visits use signed raw 1/64 offsets in child order, once per
incoming edge, preserving release-mode i32 wrapping. The line
directory in turn leads to the typed line and run pages above.
Preserve the exact source even when it differs from the layout node.
The original float walk is unchanged.

### Corpus job and session

Register the owner's operation and captured service with la_factory_store
in slots 0 block, 1 flex, 2 grid and 3 measured leaf. Freeze that table
for the LaCorpusRegistry session and generation. Pass the original node
and frame arenas to la_layout_new, la_layout_start and la_corpus_dispatch.
A yield, a stale registry or a missing provider consumes no ticket.
Run the selected K provider with the returned offer, then call
la_layout_reply. The solver lanes supply those operations. Use
la_layout_deliver with the issuing ticket after a shaping pause and
la_layout_borrow for a published root. See shared/layout_job_tests.lsrk
and shared/corpus_session_tests.lsrk for both paths.

For cancellation or release, keep the job in its original slot and call
la_corpus_retire once. It closes the offer and moves the slot into the
session's release queue as kind 1. Phase 5 prevents further publication,
delivery and dispatch. Keep the slot pinned until la_release_poll grants
it. Drain the saved batch, answer and frame continuations with their
original providers, la_child_take and la_frame_unwind. Hold the grant
across a yield and acknowledge it with la_release_ack only after the
last hold has moved or been returned. Never reuse a job ID while loans
from that job exist.

## LayoutJob for contract/cli

Vendor `shared/layout_job.lsrk`, `shared/layout_walk.lsrk`,
`shared/frames.lsrk` and `shared/solvers.lsrk` as siblings of the K
entry. Include `shared/layout_callbacks.lsrk` in the entry that defines
`cli_layout_measure`. The current compiler specializes a named function
parameter in the module that defines its targets. The private callback
helper therefore travels as source. See the imports in
`shared/layout_job_tests.lsrk` and the executable consumer in
`oracle/storage/layout_cli_tests.lsrk`.

| K file | Stable records and operations |
| --- | --- |
| `layout_job.lsrk` | `LaLayoutJobState`, `LaLayoutNode`, `LaLayoutOffer`. Create with `la_layout_new`. Add lowered rows with `la_layout_node` in slot order and validate a packed key with `la_layout_has`. `la_layout_start` uses `la_layout_solver` to select the root provider. |
| `layout_job.lsrk` | Initialize `la_layout_offer`, then use `la_layout_poll`, `la_layout_reply` and `la_layout_deliver` for one outstanding step or shaping batch. `la_layout_borrow` opens a walk only on an accepted root. |
| `layout_callbacks.lsrk` | `LaLayoutMeasure`, `la_layout_measure_blank` and `la_layout_measure_with`. Pass the CLI's 40-byte request and a named operation with signature `fn(s: Slice[u8], edit d: Slice[u8]) -> i64`. Only a complete 44-byte result with valid sizes, constraints, contributions and ratio replaces the previous measurement. |
| `layout_walk.lsrk` | `LaLayoutEdge`, `LaLayoutFragment`, `LaLayoutWalk`, `LaLayoutVisit`. Append child placements with `la_layout_place` and publish a completed fragment with `la_layout_publish`. Initialize `la_layout_walk` and `la_layout_visit`. Advance with `la_layout_next`. |

A session and job serial identify one run. Keep one arena each of
LaLayoutNode, LaFramePayload, LaLayoutFragment and LaLayoutEdge with it.
Node keys are generation above index. Keep lowered style, space,
measurement source and continuation indices stable in their own K
tables. Initial space and questions use the caller's normalized handles.
Offer operations 0, 1, 2 and 3 select block, flex, grid and measured leaf.
The originating crate supplies each concrete solver. Set the answer
proof to one plus the HeightProof tag. Fragment ID zero is valid.
The publish failure sentinel is u32::MAX.

Phases are 0 new, 1 running, 2 accepted, 3 refused and 4 needs shaping.
A zero budget yields before opening a loan. After polling, call
`la_layout_reply` with that offer, the provider's LaSolverReply,
continuation index and remaining units. On Shape, keep the request
batch and result ranges as count above start. Deliver the results in
order against the session, job and issued ticket. On refusal inspect
the retained LaChildResult. The caller owns all of the run's arenas
until the last walk finishes.

Keep fragments and edges immutable during a walk. Supply a separate
Arena[LaLayoutVisit] per walk. Return 1 lends one preorder visit, 2
ends it and 0 rejects a stale or invalid loan. Width, height and edge
offsets enter as signed raw 1/64 units. Visits give absolute f32
coordinates in points, rounded at each edge. Map the full node key to
the view in the consumer. Repeated edges produce repeated visits.

## shared/pages.lsrk

`LaPageSlot(lo: u64, hi: u64, start: u32, width: u32, live: u32)`
owns a range in a second K arena of u64 words. Start both arenas empty.
Keep one pair per value type and use it within one invocation. The
page directory selects a zero-based slot. Its key is the full 128-bit
PageKey, with generation above index in the low word for NodeKey.

| Operation | Contract |
| --- | --- |
| `la_value_grow(edit slots:, edit words:, width:)` | Reserve one more slot before changing the directory. Use one fixed positive width in words. A failed growth may leave zeroed spare words for retry. |
| `la_value_find(slots:, slot:, lo:, hi:)` | Check presence and both halves of the key. An out-of-range slot misses. |
| `la_value_read(slots:, words:, slot:, lo:, hi:, edit dst:)` | Copy into a nonempty exact-width loan. False leaves the loan alone. The read acquires no references. |
| `la_value_exchange(edit slots:, edit words:, slot:, lo:, hi:, take:, edit value:)` | Supply a nonempty exact-width loan. Zero refuses without editing. One inserts into a free slot and returns zero words. Two transfers the old payload on replacement or removal. Use take for removal. |

Keep both arenas together. Hold the old directory token through a
removal and finish the transfer before recycling it. Nested allocations
belong to their own K owners. The slot stores a payload or their handles.
A borrowed arena cannot be held across separate host calls.

## shared/bookmarks.lsrk

Copy pages.lsrk alongside it. `LaSavedBookmark(fragment: u32,
serial: u64, first: u64, end: u64, overlay: u32)` holds a non-owning
fragment, its run, two dirty endpoints and an owning overlay token.
Zero means no overlay. Keep one five-word page table per job.

| Operation | Contract |
| --- | --- |
| `la_saved_new` | Start at (u64::MAX, 0) with no overlay. |
| `la_saved_reserve` | Reserve a slot with la_value_grow. |
| `la_saved_find` | Copy a borrowed snapshot only for a live slot matching the packed node and generation. |
| `la_saved_exchange` | Use the page exchange result codes. On two the caller now owns the displaced overlay. On zero the original mark remains with the caller. |
| `la_saved_changed`, `la_saved_dirty` | Union endpoints independently, on a private record or in a live slot respectively. A dirty edit preserves the overlay hold. |

`LaOverlayCursor(next: u64, child: u64, done: u32)` borrows the
observe radix index. Start with `la_overlay_begin()`. Pass the result
of `la_obs_lower_leaf(t: index, key: cursor.next)` to `la_overlay_next`.
A result of two supplies child, including u64::MAX, one ends iteration
and zero refuses a malformed or backwards leaf. Stop after the last
child if done is set. Keep the index unchanged during the borrow.

## shared/cache.lsrk

Use alongside pages.lsrk. Keep the corresponding page pair and
`LaCacheClock(session: u64, generation: u64, serial: u64)` together for
the job. `LaCacheLease(session: u64, generation: u64, node: u64,
slot: u32, version: u64, observed: u32)` identifies a particular
incarnation and marks whether an observation is present.

* Start with `la_cache_clock` and `la_cache_reserve`. Each reservation
  adds one page payload with a four-word header, 132 graph words and
  74 observation words. Keep the two loans at these exact lengths.
* `la_cache_lease` gives a fresh lookup or insert request. On a hit,
  `la_cache_find` returns the version and copies both loans. A subsequent
  lookup with that lease requires the same incarnation. Copies are borrows.
* `la_cache_exchange` installs a draft whose references the caller has
  acquired, or takes a row back. Zero refuses without publication.
  One installs a new value. Two and three return the displaced graph
  without and with an observation respectively. The caller must release
  those prior holds. A take consumes the lease. A version at the u64
  limit still permits removal. Never restart a clock over a live table.

## shared/patches.lsrk

`LaPatchRow(node: u64, fragment: u32, head: u32, tail: u32,
count: u32, live: u32)` owns the chain at a page handle.
`LaPatchLink(node: u64, before: u32, after: u32)` uses one-based
links. `LaPatchPool(free: u32)` starts at zero and belongs to the job.
Keep the row and link arenas together until job retirement.

* `la_patch_empty` makes a vacant row. `la_patch_reserve` allocates
  one. `la_patch_find` checks the slot and the packed key.
* `la_patch_publish` takes a fragment hold. Zero refuses, one inserts,
  two preserves the existing chain and returns the displaced fragment.
  `la_patch_forget` returns the old fragment only after the chain is
  empty. Pass a nonempty reply loan to both calls.
* `la_patch_append` adds a parent at the tail. `la_patch_pop` checks
  the tail's key before removing and recycling the link.
* `la_patch_snapshot` duplicates the chain into a reserved, vacant
  journal slot. Acquire its fragment hold first. On refusal give back
  that hold. `la_patch_restore` moves the oldest remaining parent from
  that slot to a matching live slot. It allocates no links and changes
  no fragment holds. Keep a hold per live row until forget.

Use the transaction owner's 64-level charge schedule. Only yield after
a parent and its counter agree. Store the number of parents still
counted in the live row and the number left to restore in the saved row.

## shared/tree.lsrk

`LaTreeSlot(identity: u64, turn: u64, index: u32, generation: u32,
grew: u32)` addresses the existing tree/job_tree.lsrk layout. The
first 24 u64s are the header. Each slot spans 56 u64s. A key grants
access only while its tree, turn, slot, live bit and generation agree.
It cannot grant write access to an anonymous text node.

| Function | What it transfers |
| --- | --- |
| `la_slot_key`, `la_slot_writable` | Bind an ordinary key to its tree and turn, then check it against the current image. |
| `la_slot_insert` | Move a staged 56-word row into the next free slot or grow the directory. Fill the returned key, including whether the directory grew. |
| `la_slot_take` | Detach into an empty 56-word journal row. Normal removal advances generation. For undo of an insertion supply the original returned key to restore the previous free list and generation. |
| `la_slot_restore` | Move the journal row into the most recently freed slot, checking both generations. |

The tree controls parent edges, sibling order, heap holds, leaf saves
and ancestor updates. Reserve these before committing a slot operation.
A failed operation leaves both row loans and all directory words alone.

## shared/memos.lsrk

`LaMemoHeight(height: i32, baseline: i32, cap: i32)` stores a measured
height with its baseline and block limit. `LaMemoCell(node: u64,
epoch: u64, env: u64, minimum: i32, maximum: i32, natural: LaMemoHeight,
width: i32, last: LaMemoHeight, live: u32)` holds both measured sizes.
The cached hints own no fragment references.

Use `la_memo_new` to initialize the LeafMemo sentinels, and
`la_memo_reserve` before assigning a new page handle. `la_memo_find`
requires a matching node, epoch and environment. `la_memo_exchange`
checks node generation even on invalidation, which ignores the epoch.
One inserts, two displaces or takes and zero refuses without editing.

## shared/frames.lsrk

* `LaFrameOwner` binds a session, generation, job, tree and arena to a
  stack depth, call sequence and owned `LaChildResult`. Construct it
  with `la_frame_owner`. Child tags are 0 empty, 1 layout, 2 intrinsic,
  3 refusal. Proof is optional and uses one plus the HeightProof tag.
* `LaFramePayload` holds the packed key, solver, provider continuation,
  question kind and space or intrinsic handle, epoch, run, caller,
  shaping range and revision. Fill `la_frame_payload` before
  `la_frame_push`. The provider owns the continuation at that index.
* `LaFrameCall` is a one-step loan, initialized by `la_frame_blank`.
  `la_frame_begin` binds the child and budget to a live call.
  `la_frame_current` checks the ticket. `la_frame_end` closes it and
  debits a nonempty budget even when the provider charged nothing.
* `la_child_empty`, `la_child_supply` and `la_child_take` move answers
  through one slot. `la_frame_finish` pops the active frame, carries
  the maximum revision to the parent and transfers the answer.
  `la_frame_unwind` invalidates the ticket and returns one frame for
  retirement. Drain any answer separately. A layout carries one hold.

## shared/solvers.lsrk

Use `LaSolverTurn` from `la_solver_open` on a live LaFrameCall.
Modes are 0 step, 1 inline and 2 cold. A direct cold call needs both
caller permission and provider opt-in. If the returned turn is already
done, skip the provider. `LaSolverReply` from `la_solver_reply` uses tags
0 Continue, 1 Ask, 2 Shape, 3 Finish, 4 Refuse and 5 decline. Include
the question handle or shape span, or a full LaChildResult.
`la_solver_return` checks the open ticket, operation, result and debit.
Zero refuses without editing, one completes and two requests the cold
operation after an inline decline. Continue with the remaining budget.

## shared/styles.lsrk

`LaStyleHold` owns the three immutable blocks referenced by one tree
row. It contains the tree key, box and text style IDs, the byte block,
length, version, text class and a retirement flag. A zero box ID
indicates an empty hold. Use `la_style_empty` then `la_style_capture`
to retain all three from a live node. `la_style_exchange` swaps them
together with the live row, moving the displaced references to the
hold. Use `la_style_retire` until it returns zero, sending each
nonzero result once to the tree heap's drop operation. A partially
retired hold can only be drained. Keep a single owner of each hold.

## shared/factories.lsrk

Use an `Arena[LaFactoryBinding]` indexed by the existing jobs registry's
handles. `la_factory_binding` stores a named operation ID and a K service
index. Missing is `la_factory_absent`. `la_factory_store` and
`la_factory_load` support handle zero and distinguish missing entries.
`la_factory_default` permits fast paths in the absence of an active
override. `la_factory_begin` starts a `LaFactoryCall` with stages 0
unlinked, 1 configured, 2 ordinary and 3 measured leaf. Use
`la_factory_answer` with 0 for a configured decline, 1 for a created
continuation, or 2 for a refusal handle. Stage 4 transfers the frame
and stage 5 reports a refusal. Unlinked errors use the solver index
or 8 for a measured leaf.

## shared/receipts.lsrk

`LaDiffOwner` binds a session, job and fragment arena to the base,
root, acquisition phase and outstanding cursor. `la_diff_new` uses
u32::MAX for a missing base. Reserve the paired Arena[u64] with
`la_diff_reserve`. `la_diff_effect` returns the fragment in the low
word and the phase in the high word. Retain for phases 1 and 2,
release for 4 and 5, and call `la_diff_ack` only after success.
Phase 3 allows `la_diff_begin` with a 25-word scene image. Persist
with `la_diff_save` on that same owner and store, using the returned
ticket. `la_diff_close` cancels outstanding loans and schedules the
acquired references for release. Phase 6 ends ownership.

## shared/leaves.lsrk

`LaLeafValue` stores state 0 absent, 1 awaiting, 2 posted or 3 final
and a source ID. `LaLeafSave` records tree, packed node, pre-save depth,
value and liveness. Use `la_source_empty`, `la_source_blank` and
`la_source_save` with the source table's reference counts. Query
`la_source_action` with the current depth for the corresponding leaf
table operation. Zero is invalid, 2 removes, 4 restores, 5 retires and
6 discards an absent ticket locally. After a successful table edit call
`la_source_finish` with that pre-edit depth to consume the ticket.

## shared/fields.lsrk

Vendor with tree.lsrk and styles.lsrk. Keep the tree identity and
transaction turn fixed while holding a journal entry. Import LaTreeSlot
and LaStyleHold from their defining files.

| Record | Operations |
| --- | --- |
| `LaFieldSave` | `la_fields_blank`, `la_fields_capture`, `la_fields_restore` |
| `LaRemovedSave` | `la_removed_blank`, `la_removed_bind`, `la_removed_child`, `la_removed_take` |

Capture owns the box, text style and bytes, leaf membership and source
index, height flag, paragraph limit, refusal and both epochs. The leaf
undo table holds the source itself. Restore updates the local refusal
count and moves the displaced styles into the saved entry. Retire
those holds with la_style_retire and la_tree_drop. Do the same for
the original holds if committing the edit without restoring it.

Bind transfers the removed tree row and its child journal. Preserve
the original ordinal and parent epoch through reattachment. Each
successful child operation advances once, or rewinds once in restore
mode. Stop after 64 children per batch. Only a drained restore or a
complete removal can take the row back. Zero means no transfer.
The caller still owns parent repair and heap disposal.

## shared/constructors.lsrk

Include in the consuming entry with the named operations. Import
`LaPageSlot`, `la_value_find` and `la_value_exchange` from pages.lsrk.
After reserving the directory handle and a matching fixed-width slot,
call `la_page_make_with` with that slot, the full key, fresh flag,
mutable state and exact-width staging loan. The operation has signature
`fn(lo: u64, hi: u64, edit env: Slice[u64], edit value: Slice[u64]) -> bool`.

| Code | Effect |
| --- | --- |
| 0 | No value published. Undo a newly reserved directory entry. A refusing operation must release any partial holds. |
| 1 | Constructed once and transferred into an empty slot. |
| 2 | Fresh replacement. The staging loan now owns the displaced value. |
| 3 | Existing key on get-or-insert. State and staging loan unchanged. |

Read or edit the live key through the slot operations. The state and
staging loans may change during an attempted construction. No callback
or mutable reference escapes.

## shared/entries.lsrk

Include the source in the entry that defines the named operations,
alongside core/map.lsrk and vendor/base/table.lsrk. Include each
file once. Start with zeroed metadata of 3*(capacity+1) u64 words,
4*capacity zeroed bucket words and one empty Arena[LaMapEntry].
Keys and values are scalar u64s or handles into the owner's K tables.
Using a dummy value implements a set. Hash and equality must agree
for the lifetime of every key.

* `la_key_with` calls `fn(key: u64, context: Slice[u64]) -> u64`
  and returns a `LaHashedKey` pairing the original key with its hash.
* `la_entry_with` takes that query, `LaMapEntry` as a value loan,
  the same context and `fn(left: u64, right: u64, context: Slice[u64]) -> bool`.
  Operations 0, 1, 2 and 3 read, upsert, insert if absent and remove.
  The query supplies the key. An upsert on a hit preserves the stored key.
* `la_entry_blank` starts an empty loan. `la_entry_next` borrows the
  next live pair after the supplied token. Start at zero and end at zero.
  Keep the table unchanged until the walk ends.

The high result word is 0 for a miss, 1 for an existing key, 2 for
an insertion, 3 to request growth and 4 for refusal. On a hit the
pair receives the stored key and previous value. Replacement transfers
the old value, removal transfers both fields, and reads only borrow.
Return 2 transfers the query key and input value to the table. The
low word is the one-based token on 1 or 2 and requested capacity on
3. Keep the entries arena, extend the metadata with zeros and call
la_map_rebuild with new zeroed buckets before retrying.

## shared/calculations.lsrk and shared/calc_values.lsrk

Use calculations.lsrk as a sibling. Import LaCalculationStore,
LaCalcBits, LaCalcInstruction and the la_calcs_ functions used by
the caller. Include calc_values.lsrk once with the private evaluator
in lengths/SOURCES through calculation.lsrk. That entry uses
LaCalculationStore, LaCalcInstruction and la_calcs_encode directly.
Keep the existing shared preamble and unit dependencies.

* Start with la_calcs_new(session) and a loan of seven u32 words
  per expression. The count bounds the live prefix. Grow the loan
  without changing that prefix. An id is a zero-based row index.
* la_calcs_zero returns a zero literal. Use the raw f64 encodings
  for px and fraction and the original decimal coefficient bits and
  signed exponent. la_calcs_linear appends, or first searches for
  identical bits when intern is true. Refusal returns 0xffffffff.
  la_calcs_read borrows a live row by id.
* la_calcs_put writes one LaCalcInstruction at a time in prefix
  order. Tags 0 and 1 are length and number literals. Tags 2, 3 and
  4 are min, max and clamp. Tags 5 through 8 are add, subtract,
  multiply and divide. Supply the arity on operations, zero on
  literals. la_calcs_install returns the lengths group's LaCalcResult.
  Set length for insert_length. The evaluator checks the whole tree
  before publishing its rows. la_calcs_view returns LaCalcTable.
* Store the count before a transaction. Each la_calcs_pop rolls back
  one row toward that checkpoint. Retain exclusive access during
  rollback. The comparison evaluator remains installed. Discard ids
  from the removed suffix before reusing its space.

## shared/postings.lsrk

This sibling takes the real public record definitions from the PLAN.md
generator. Place its generated fields module beside postings.lsrk **as
exchange.lsrk**. Use `consumer(body, fields, module="exchange.lsrk")`
to generate the entry import. Do not include a second copy of the
records. The field snapshot sibling shared/fields.lsrk is unrelated.

* Start one Arena[LaPostedShape] per session generation. Call la_post_new
  with session, generation, job serial, requested frame count and rows.len.
  Call la_post_add in frame order for each cache miss. The row owns its
  LaShapeInput and ticket. Leave the suffix exclusive until la_post_seal
  accepts the completed posting cursor. A cancelled unsealed post releases
  its inputs without issuing replies.
* The batch span names the contiguous pending requests. Use each row's
  index and its zero-based arena id as the frame index and input handle
  for la_session_shape_post. Publish the entire batch before returning to
  the host. A sealed batch stays available for late replies.
* la_post_find uses the run index to search this span and checks every
  ticket field. A miss returns 0xffffffff. Use the same id for a successful
  LaShapeResult.run. Failed results carry only 0, 1 or 2 for unavailable,
  session closed or invalid reply. Use la_post_failed and la_post_empty.
  On consumption in la_session_shape_receive call la_post_receive once.
  Lend the stored input and run to the existing checker until terminal.
  Use la_post_finish for the checked outcome, then la_session_shape_finish.
  Read frame words with la_post_answer. Zero remains pending.
* Reserve a la_post_retain for each additional cached or frame reference
  to a successful run. la_post_release returns 0 for refusal, 1 with other
  holds and 2 for the last release. On 2 dispose the underlying paragraph,
  glyph and bitset holds, including a rejected run if present. The text
  store must keep the original backing ranges immutable while held.
  Directory indices stay unique until the owner drops its arena.

## shared/writes.lsrk

Include this file in the entry that defines the named edit. Use
la_write_owner with the current session, generation, tree handle and
SimpleTree identity. Start a fresh Arena[LaQueuedWrite] with the
owner. Its lifetime must include any queued writes and their captures.

1. Reserve with la_write_save. Pass a u32 operation and u64 scalar
   or capture handle. The result is a stable zero-based directory
   index for the job FIFO. A return of 0xffffffff leaves ownership
   with the caller. A full FIFO may retry the same live id. On a
   read-only disposition or abandonment use la_write_discard to take
   back the capture without calling it.
2. Respect la_job_apply_writes and begin the tree turn once. For
   each FIFO head use la_write_with with the header, heap, removals
   and provider state loans. The named operation has signature
   `fn(operation: u32, capture: u64, edit m: Slice[u64], edit h: Slice[u64], edit removed: Slice[u64], edit state: Slice[u64]) -> u32`.
3. On false no call ran. Keep the edit queued. On true the operation
   took the capture, even when the provider result reports failure.
   Acknowledge the invoked prefix with la_job_writes_applied. Apply
   the existing removed-node and cache invalidation protocol. Edits
   queued behind a snapshot wait for a later turn.

No mutable loan escapes the named call. An operation with additional
state must reserve its space before invocation. la_write_live rejects
consumed captures and different owner identities. Dispose the arena
after all references to its ids have been retired.

## shared/cold_context.lsrk

Include with jobs/cold.lsrk and the ordinary core, job and observation
dependencies. Keep one LaColdBorrow, Arena[LaColdCheckpoint] and
LaColdContext per active work item. Bind the real memo pages, decline
marks, frame pool, builtin flags and registry by handle in LaColdStores.
For caches, patched pages, bookmarks and the observation sink, use
zero for absence or bit 32 set above a u32 handle for presence.

* la_cold_borrow starts an empty stack. Check la_cold_bound against
  the job session, generation, serial, tree and arena before resuming.
  la_cold_open_context initializes the actual job cursor. Sink presence
  enables observation recording.
* la_cold_enter pushes the current pair of lengths and previous fragment.
  Zero means refusal. la_cold_current checks a live top token. Child
  calls reuse the same cursor. la_cold_stage preflights an eight-u64
  observation and an optional three-u64 bookmark before writing either.
  A zero serial suppresses the bookmark. For a single record or bookmark
  use the job's respective la_cold_context_record_* operation.
* la_cold_leave restores the previous fragment. On decline it truncates
  both ranges without reissuing serials. Keep the two loans unchanged
  while la_session_cold_begin, poll, cache, observe, mark and end drain
  them. la_cold_clear clears a closed stack's sink. Set reset to replace
  the pass serial too. la_cold_take_counts returns the accumulated
  question counts and clears them. The second count is debug-only.

## shared/inline_cache.lsrk

Include beside text/intern.lsrk and the provider's named operations.
Create one la_inline_new service from a LaInlineOwner containing
session, generation, fragment arena and slot. The service holds
the original LaInlineCacheSlot. A present handle may be zero.

Use la_inline_with with the current owner, full u64 kind, initialize
flag, byte request, table, event buffer, result and named visit.
The visit receives action and handle (u32), request, editable table
and editable events. On action 0 initialize once and return the new
handle in the low word and a storage request in the high word.
On action 1 use the handle and return the provider's u32 result.
The table stays under one exclusive loan for both actions.

| Status | Meaning |
| --- | --- |
| 0 | with_if_present found no matching table |
| 1 | The provider visited the table and set result |
| 2 | with_or_init found another type already installed |
| 3 | The owner identity differs |
| 4 | The constructor requested space in result. The slot is still empty |

Reserve retirement capacity first. la_inline_close checks the owner
and kind, takes the table once, then calls the provider with handle,
fragment arena, editable table and retirement buffer. Its u32 result
is the transferred count. See oracle/storage/inline_cache_tests.lsrk
for a binding to the block group's K operations.

## Child cursors for layout/grid and layout/flex

For BoxChildren and NodeKey vendor shared.lsrk and tree/children.lsrk.
Keep the original index and generation together. Start with
la_box_children_new for an ordinary cursor or la_box_children_measured
for a measured cursor. After la_box_children_request returns 5 supply
the node's raw text scan. On 6 resolve the requested ordinal against
the same job tree. Use la_box_children_step and retry an insufficient
loan with the same stack. The header is two u32 words and each frame
uses three. Use la_box_children_restarted for a fresh walk.

## OutOfFlow for layout/flex

Vendor shared.lsrk for LaOutOfFlow and projection.lsrk for
la_session_store_flow. Keep all 17 u64 words per slot and the nested
presence bits. Use the same graph, observation and tree dependencies
as the projection service in PLAN.md. Both flex requests already have
vendored copies. Their additional waiting line count is zero.

## Transaction journals

Include shared/chunks.lsrk with txn/control.lsrk. LaChunkStack owns
a live prefix of one Arena[LaTxnUndo] per session and role. Use tag 0
for dirty keys and 1 through 11 for TxnUndo. la_undo_load and
la_undo_store preserve all sixteen producer words. la_chunks_push
transfers the incoming holds on success. la_chunks_read and
la_chunks_last with pop false lend them. Pop and la_chunks_exchange
transfer the removed holds once to the caller. Use indices across
growth. la_chunks_settle returns 0 for refusal, 1 for reuse and 4
for disposal of the empty backing arena by its owner.

## Device descriptor loans for gpu/metal

Vendor shared/metal_device.lsrk as a sibling of the device consumer.
The exact-gpu-device owner supplies the decoded image and controls
gd_step, gd_inspect, gd_commit and gd_cancel. After a successful
native command step call la_metal_last with the same image and an
editable LaMetalDeviceRow initialized by la_metal_blank. Kinds 1/26
carry TextureDesc, 2/39 its view, 6 the Binding vector, 8 PipelineDesc,
31 ComputePipelineDesc, 12 PassDesc and 16 IndexFormat and buffer
range. Present index format zero differs from absent strip format.
A failed projection leaves the output unchanged.

Use la_metal_binding and la_metal_vertex for typed vector rows.
la_metal_at borrows an indexed child by word offset. Zero means
missing. Run gd_inspect op 7 with the same view handle before
la_metal_mips to resolve default ranges. The row preserves both
generation words for view and texture. All vector and descriptor
offsets expire on the next step, commit or cancellation. Entry byte
ranges refer to the current frame. No GPU table is duplicated here.

## ChildList for layout/grid

Include shared/grid_children.lsrk with shared.lsrk, unit, core/types.lsrk
and lists/SOURCES. Lend the original job store on each operation.
la_grid_child_lend moves the held LaChildList into a free slot of the
job's Arena[LaGridChildren]. Preserve the returned LaGridChildKey
(job, arena, slot, generation). Generation zero means refusal.
la_grid_child_push and la_grid_child_replace return LaChildEdit.
For la_grid_child_prefix reserve an empty destination in the same job
first. Apply the reported retain, release and detached chunk events
in order, including on an unwind. Status 1 requests room, 3 signals
the wrong loan, 4 signals bounds. la_grid_child_take moves the original
directory back into an empty list once. On cancellation take each list
and use the owner's drop or Released cursor. Keep this slot table across
directory reuse. Store growth preserves the entire allocated prefix.

## BakedMetalVariant for gpu/metal

Include shared/metal_manifest.lsrk in the gpu/manifest entry through
metal.lsrk, in the order in vendor/gpu/manifest/order. Include one
copy of base snapshot 007 text.lsrk first. Keep one
LaMetalVariant per retained, immutable record. The owner u64 identifies
that slot and backing bytes uniquely. la_metal_variant_open uses op 18
configuration, the original verifier and the same diagnostic convention.
Success is zero. MetalTarget uses the original 0 through 6 tag.
la_metal_find_stage checks the entire shader key, vertex layout digest,
entry and stage. LaMetalStageSlots holds the matching library byte
range, workgroup dimensions and slot metadata. Name, vertex slot,
binding and sizes field offsets point to the owner's u64 count prefix.
la_metal_find_slot returns a group and binding match. Optional byte
slots use 256 for absence. The array length keeps a separate presence
bit. Close using owner and generation before freeing bytes. Discard
views when la_metal_stage_current returns false. Never reuse an owner
with another slot that can still have outstanding views.

## ConstraintSpace and QuestionKind for layout/grid

Include shared/grid_questions.lsrk with shared.lsrk, unit, core/types.lsrk,
lists/store.lsrk and lists/space.lsrk. Keep LaGridQuestion on the job
frame. la_grid_ask checks the normalized LaConstraintSpace against its
interner and moves the existing LaOptionalId hold. Intrinsic uses its
LaIntrinsicInput without a space hold. Save slot.key on success.
la_grid_pending can be called across yields. la_grid_cancel_question
returns the hold once to an empty job destination. la_grid_reply does
the same and transfers the matching LaAnswer to the frame. Use
la_grid_take_answer once before asking again. On a refusal the caller
retains its own inputs. Keep the job and frame pair unique until stale
tickets have expired.

## FragmentArena and FragmentId for layout/grid

Include shared/grid_fragments.lsrk with shared.lsrk and the graph
owner's lifetime, values, payload and drain operations in graph/SOURCES.
Use the job's LaFragmentArena, la_fragment_arena_release_queue, slot
table, payload rows and FIFO throughout. Keep one LaGridHolds and one
Arena[LaGridFragment] per frame. la_grid_fragment pairs a real fragment
ID, including zero, with the graph session. la_grid_retain acquires a
hold. la_grid_release releases the last hold. la_grid_cancel_fragments
returns the number released in the requested budget. If stack.count
remains positive, grow or service the FIFO and resume. la_grid_retire
accepts only the matching Fragment head and delegates outgoing edges
to the graph. Supply the actual inline IDs in order. Continue through
the ordinary graph driver for space, chunk and other service requests.

## LaneCheckpoint for layout/grid

Include shared/grid_checkpoint.lsrk alongside shared/grid_children.lsrk.
la_grid_checkpoint_save checks the node, run, fragment and checkpoint
index in the host lanes table. It retains the actual lane slot and
moves the live child directory into a dedicated child loan. Its key
belongs exclusively to this checkpoint until finish. A replacement of
the table entry leaves the saved slot valid. la_grid_checkpoint_restore
takes an empty destination key for the prefix, a writable i64 slice
for running positions and the usual list event loan. Take cursor and
has_item from saved.checkpoint. la_grid_checkpoint_finish returns
the original list once and releases the lane slot. Call it for both
completion and cancellation. The restored prefix has its own holds.

## OutOfFlow for layout/grid

Include shared/grid_flow.lsrk with shared.lsrk and the 17-word flow
projection described under layout/flex. Use one job-owned
Arena[LaGridFlowSlot] in projection order. la_grid_flow_add installs
a placement and returns its index or 0xffffffff on refusal. On a
successful la_grid_flow_lend only the named frame may access it.
la_grid_flow_read preserves both option flags and their typed values.
la_grid_flow_return checks the original node, refreshes the projection
and returns ownership to the fragment. For cancellation return the
original value. A short projection publishes nothing and keeps the
loan live. Ignore payload words of absent options in the projection.

## LayoutTree and TextScan for layout/grid

Include shared/grid_tree.lsrk with the tree owner's child cursor,
scan, style, text copy and SimpleTree operations from tree/SOURCES.
Set LaGridTree to the job's tree identity and mutation turn. Pass the
same metadata and heap to la_grid_tree_step with a BoxChildren walk,
nine u64 scan words, up to 16,384 scratch bytes and two item words.
Each step handles one edge or one text page. The producer's codes
0 through 4 mean done, skip or suspended, item, anonymous text and
grow. Code 7 refuses stale identities, turns or keys. Keep the walk
and checkpoint on growth. A changed source, generation, length,
version or whitespace rule restarts the scan. Use the same retained
storage for a versionless source across polls. This binding uses the
packed SimpleTree loan. The underlying tree/scan.lsrk also accepts
u64 totals for paged text providers.

## Suspended AncestorUndo

Include shared/ancestors.lsrk alongside tree/SOURCES and
txn/rollback.lsrk. Start each transaction with la_ancestors_new,
la_tree_idle and an empty Arena[LaAncestorUndo]. Keep owner, arena
and LaTxnEnd with the job. Give the local cursor to the original tree
restore operations. When la_txn_next selects LA_TXN_ADVANCE, call
la_ancestors_advance with the same tree and heap. Return 0 refuses
without consuming work, 1 needs a new charge and 2 preserves the
remaining credit for the scheduler. la_ancestors_save moves a pending
walk on yield. A failed save keeps the local walk live. Resume once
with la_ancestors_resume. Use la_ancestors_finish only after the
scheduler has closed the transaction, then dispose of the empty box.

## Paged SimpleTree slots

Vendor shared/paged_tree.lsrk and its shared/tree.lsrk sibling. The
existing LaTreeSlot and header keep their layout. Supply the original
24 header words separately and a contiguous page of whole 56-word
rows. first is the absolute index of the page's first row. Obtain a
one-based u64 index from la_wide_slot_request before insertion. Zero
refuses. For an existing slot use its absolute key. la_wide_slot_insert,
la_wide_slot_writable, la_wide_slot_take and la_wide_slot_restore keep
the packed operations' transfer rules. A first index of 0xffffffff is
valid. Free link 0x100000000 denotes that row.

## Paged StoredText

Include shared/paged_text.lsrk with shared.lsrk and tree's scan and
classification operations. Use one LaPagedText per backing object.
la_wide_text_begin takes a unique tree, storage, version triple and
u64 length. For nonempty strings, la_wide_text_page identifies the
16 KiB block at a u64 byte offset. Use la_wide_text_write in order
with the actual writable backing page. Freeze all installed bytes.
The first visible page ends classification. Every page must still
be placed before la_wide_text_retain or la_wide_text_scan. Keep the
original nine scan words. On release, 2 transfers the written prefix
for disposal, 1 keeps it live and 0 refuses. Empty text uses the tree's
existing absent-text case. Keep this hold alongside a style snapshot
when the packed length cannot represent the complete object.

## Node style and leaf journal

Include shared/node_journal.lsrk with txn/owners/SOURCES and its tree,
styles, fields and leaves siblings. Use one la_node_journal_new and an empty
Arena[LaNodeJournalRow] per job and transaction. Reserve space for
the undo record and leaf provider first. Call la_node_journal_push
with its increasing u64 ordinal and the depth before SAVE. Publish
the returned LaNodeTicket alongside that record. It identifies the
same style and source holds on every retry, even after an ordinal
is reused. An absent source saves its depth without a leaf SAVE.

Use la_node_journal_action to inspect the last live record before
unwinding. Zero refuses. la_node_journal_take moves both holds once
into a blank LaTxnNodeSave. Keep this value across provider retries.
Apply la_txn_finish_leaf once. Transfer saved.fields to the single
journal slot of la_txn_finish_fields and provide three view words.
On rollback, restore the epochs and dependency summary along with
the styles. Keep the saved turn while resolving the node. Finish both
holds before taking the preceding record. A failed push rolls back the style
retain and leaves the ticket and depth unchanged.

## LineGlyph hash callback

Include shared/glyph_hash.lsrk with shared.lsrk, core/lib.lsrk and
text/lines.lsrk. la_glyph_hash_with takes a LaLineGlyph and the high
words of its two native source indices. Supply the caller's u64 state
and a named writer. The six writes are length 6 (tag 0), 24 bytes
(tag 1), two u64 indices (tag 2), then two signed i32 bit patterns
(tag 3). The byte loan expires on return. A refusal stops at that
write and keeps the accepted prefix. la_glyph_fnv uses state[0] for
the text owner's native64 little-endian stream on both targets.

## LineRecord and interned list holds

Include shared/line_holds.lsrk alongside shared.lsrk, core budget,
lib and pages and text's lines, index and intern operations. Use the
original tree and store with the same non-recycled arena identity.
Begin with la_line_no_hold and the text owner's LaLineIntern.
la_line_hold_poll preserves the poll codes in text/NOTES.md. On 1
or 2 move the returned hold to its owner. On 2 send the remaining
duplicate offer to la_line_intern_drop. Use la_line_hold_share for
each additional graph edge. Pass reserved=true only with a queue
slot available. la_line_hold_release returns LA_LINE_NONE on refusal,
zero on success with no work or a block for la_line_retire_step.

Start a retained reader with la_line_no_view and la_line_view_begin.
Each nonzero la_line_view_next result is a record offset. Use it with
la_line_record_read and la_line_native_index, including after index
removal. All spans expire with la_line_view_end. Each hold and each
reader has one owner. Move the token on transfer.

## ShapeParagraph, ShapedRun, Shaper and CollectShapes

Include shared/shape_dispatch.lsrk alongside shared/postings.lsrk,
the exchange sibling and the text owner's base text, paragraph and
shaper files. The input and result use the published LaShapeParagraph,
LaShapeInput and LaShapedRun layouts. Use the same session's text slots,
byte store and posting rows. la_shape_issue retains the input before
posting it. A failed post gives the reference back. Preserve the
exclusive glyph and safety pages for each run.

For a sealed post use la_shape_collect for each requested ticket.
The collector receives row IDs in order. la_shape_batch_with calls a
named poll on that exact range. It returns 0 on invalid input, 1 while
the existing range is pending or 2 when the collector releases it.
For la_shape_poll_with the named shaper receives the row ID and a
single request. Use la_shape_request_from and la_shape_run_words inside
the callback. The 13 and 10 word slices expire at return. Status 0
refuses, 1 waits, 2 returns a run and 3 reports failure. The built-in
synchronous example is la_shape_deterministic. Keep using the posting
receiver and job checker for the returned run. la_shape_dispose replaces
la_post_release for these rows. On 2 it also releases the paragraph
and transfers the glyph and safety pages for disposal.

## HeldAnswers and HeldFragment

Include shared/held_answers.lsrk with shared/validation.lsrk, the
shared/grid_fragments.lsrk graph loan checks, the lists interner,
txn/revalidate.lsrk and boundary.lsrk. Start one la_held_answers
and an empty Arena[LaHeldAnswer] per boundary. la_held_park moves the
active LaTxnBoundary and its two planes into the owner. la_held_resume
requires an inactive destination and restores both planes exactly.
After resumption use la_session_transfer to install a complete answer
set or la_held_abandon to return one pair per call. Check q.answered
after success. On refusal keep the current boundary, both planes and
all remaining holds. Use la_held_root_take to move a full root result
from a LaOptionalId. la_held_root_drop releases it after the diff or
during cancellation.

## HeldMarks, heap and LayoutCheckpoints

Include shared/validation.lsrk with the normal tree, core, jobs and
txn operations. Use a unique LaValidationKey for each iteration of a
transaction. Start la_validation_begin with the tree identity and turn.
Keep the same tree, dirty journal, log, index, heap, queued and solved
loans, preserving their prefixes on growth. Keep roots and observations
immutable. la_validation_poll uses the transaction group's status codes.
Pass exhaustive=false for a one-unit window with automatic return of
unused credit. A repeated request stays current until la_validation_resume
receives the original node and escalation. Service the request with
the job's original frames and cache. Keep that state across every yield.

After completion or abandonment return any outstanding answers, then
call la_validation_close once. It returns the heap and two chunk counts
for queued and solved marks. A nonzero count transfers that mark loan
to the existing chunk retirement owner. A zero count permits reuse.

## SimpleTree field Debug callbacks

Include shared/style_debug.lsrk and the tree storage and state codecs.
For actions 14 and 15 of la_tree_state_step, use la_tree_write_box_style
or la_tree_write_text_style to lend the original 205 or 27 words.
Start field at zero. la_style_debug_with writes one field per call,
including the enclosing punctuation, and advances to 40 or 16. A
zero result publishes nothing and leaves the field current. Retry
with more output space or the required nested formatter.

The named render operation takes the tag, zero-based Rust field
ordinal, exact field words, the caller's context loan and a scratch
destination. It returns the number of bytes written, or zero to refuse.
Use la_debug_style_scalar for keywords, integer fields, simple
options, integral binary32 values and supported font fields. Nested
formatters can use context to resolve property and column handles.
The scalar operation refuses unsupported values. In particular it
does not format arbitrary fractional floats, grid and length records
or present references to dynamic properties.
