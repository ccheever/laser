# exact-layout in Laser K

The [plan](PLAN.md) assigns all files and defines the ownership transfers. This
index is the intended K interface at Exact3 fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f.
[Core coverage](coverage.csv) records the five lead files. [The inventory](oracle/scope.tsv) lists every Rust file.
Counts use the brief's newline split, including the final empty segment.
Shipping and all unported behavior stay in Rust.

## Landed group coverage

At 2eb275736a all 12 groups report coverage. Each writer records only
its own paths. The joined build checks the assignments, rejects duplicate
claims and reports all 61 paths in combined.reported_coverage. The
inventory counts the final empty segment in each file. Some group ledgers
use newline counts. The report uses the inventory totals throughout.

| Highest rung | Complete | Partial | Replayed | Untouched |
|---|---:|---:|---:|---:|
| 3 | 35 | 9 | 9 | 0 |
| 2 | 0 | 4 | 2 | 0 |
| 1 | 0 | 0 | 0 | 0 |
| 0 | 0 | 2 | 0 | 0 |

Of 26,366 lines, 11,939 are complete, 11,457 partial and 2,970 replayed.
Core, [text](text/coverage.csv), [lists](lists/coverage.csv),
[tree](tree/coverage.csv),
[jobs](jobs/coverage.csv) and [txn](txn/coverage.csv) retain partial
rows. [Lengths](lengths/coverage.csv), [graph](graph/coverage.csv),
[scene](scene/coverage.csv),
[views](views/coverage.csv), [leaf](leaf/coverage.csv) and
[observe](observe/coverage.csv) report complete sources and any
assigned tests as replayed. See LEAD-NOTES.md
for integration failures. The checked-in evidence names the exact production snapshot and
records which suites ran. A group claim does not imply a passing
combined rerun.

## Lead delivery

The original types in [shared.lsrk](shared.lsrk) remain as frozen at
3f127761. Commit 58e0944f appends three storage records.
The first core slice owns types.rs, ratio.rs and host.rs. The lead also
owns pages.rs and lib.rs under [the new assignments](GROUPS.tsv). It also supplies
Budget::new and charge to jobs and LeafMetrics::fixed and valid to leaf.
Other tables describe the interfaces reserved for the remaining writers.
Core owns streaming hasher state, page key packing, the radix mark
tree and its grow, refusal and reclamation decisions. Callers provide word
buffers and honor return codes as described in LEAD-NOTES.md. Pages uses a caller-owned index and a separate slot pool. K allocates
page and radix entries, publishes handles only after successful reservation,
tracks free lists, compacts the directory, and walks retirement from the
last page. The accepted root table uses a K slice of LaAcceptedRoot.
For [patch counts](core/counters.lsrk) the slot contains the count
itself. There is no separate token, value vector or free list for that
payload. A count of one disappears on subtraction. Missing keys make
subtraction a no-op. Growth and directory trims follow the same rules
as the generic table. A saturated count refuses addition without an edit.
For arbitrary V the adapter still supplies typed storage and the arena queue.
A drain releases handle storage and retains at most one partial dense
chunk of the pool. The K-backed map adapter covers operations used here
and by block layout. The [fragment ownership comparison](core/owners.lsrk)
stores FragmentId in each token's full hash word and its usize count
in a separate numeric loan. K counts holds, takes reported entries
and returns remaining pairs. The state writer still sorts the remaining
pairs for display. Other key types still call Rust for hashing and equality.
DefaultHasher uses K. Each map token needs four bucket words. The
last growth step can request 1,073,741,823 tokens, subject to the
host's available memory. Hashbrown's broader API and exact bucket order
remain outside this partial claim.
Declarations alone earn no port credit. See [the gate](#reproduction) and
[the evidence](evidence.json) for the distinction between an implemented
operation and a passing test in an otherwise Rust subsystem.

* The core takes physical dimensions in signed raw units. It tags generations,
  preserves sibling counts and node-local flags, handles all writing directions,
  aligns static boxes and translates forwarded containing blocks. The only
  budget writer is la_budget_charge. A refusal leaves both counters unchanged.
* The ratio constructor keeps both binary32 payloads. Validate with
  la_aspect_ratio_preferred before passing a present ratio to transfer. The
  integer quotient is truncated once. No libm or Rust calculation runs in K.
* A host service performs the unconstrained measurement requested by K. Pass
  the immutable reply once. K validates it and publishes a block only on
  success. The tree supplies only requested styles. The lengths service
  supplies scalar resolutions and diagnostics. K selects the slots and bases,
  chooses fallback insets and caps, and commits the edited LaHostStyle
  projection on request 0. Request 9 refuses it. Stop before the next
  completion to cancel. All unmentioned style fields stay with the caller.
  In the adapter Rust lends a calculation table and style fields. The K
  lengths group resolves every request. The tree and leaf callbacks still
  come from Rust. A joined test also runs the K scroll projection.

### Isolated answers in the full join

[boundary.lsrk](boundary.lsrk) coordinates jobs, graph, lists, observe
and txn for non-root layout, measure and intrinsic answers. For n questions lend
2n u64 words. The first n store the answer kind and fragment ID, and the
second n hold a presence bit above the space ID. la_session_box borrows
the provider's live fragment and canonical old and new summary slices.
It compares through observe, validates the node, space and epoch through
jobs, and takes its own hold. On equality it retains the observation's
space plus both optional edges before handing the result to txn. A failed
retain leaves the cursor and references unchanged.

For an intrinsic question, la_session_intrinsic compares the two signed
sizes against the saved observation. Kind 2 uses the second word for
the full new epoch. The rest of the input stays in the observation.
These answers need no reference counts or FIFO space on cancellation.

On mismatch the newest answer must be released first. The earlier
accepted answers follow in their original order. la_session_cancel
also handles a refusal while awaiting diff or publication. When txn
requests release, call la_session_release until the action changes.
If the FIFO is full, grow it and retry. The session reserves all needed
entries before releasing the space edges and the fragment. On install
la_session_transfer hands the receiver two words per answer, fragment
then space for a box, kind then epoch for an intrinsic. The receiver owns the box references. Action zero means the
transfer is complete. No second transfer or cancellation can succeed.

[projection.lsrk](projection.lsrk) prepares the comparison inputs.
la_session_style projects the four style words. la_session_store_flow
fills 17 words per placement. la_session_summary reads a live graph
fragment and its placements, returning the exact size of the compact
summary. It returns zero on missing data and leaves short output alone.
The 26 fixed words and variable placement records exclude inactive
payloads. The joined replay reconstructs physical storage from 205
recorded Rust observation pairs and checks each word and comparison.

[observation.lsrk](observation.lsrk) owns the retained observation
snapshots for existing nodes. Call la_session_save before changing
an observation, including when adding its first row. The txn service
writes a 16-word entry. Only present observations consume a 74-word
slot in the saved directory. Start used at zero and pass it with the
same directory to each save and finish. A result of 0 skips
a new or already saved node, 1 publishes and 2 leaves the loans unchanged.
A clone keeps standing and transient answers and resets pending matches.
If any hold fails, the session undoes its entire acquisition prefix.

At the top of the log, la_session_finish_save either restores the saved
observation and its presence on rollback or releases its holds on commit.
A header rollback restores the epoch and run. The session checks the
key including generation and reserves space for the complete ordered
release batch. The last physical fragment hold belongs to the queue.
Reacquiring and giving back the same ID before draining needs only
one queue entry. On failure keep the loans and retry. The caller still
routes the appropriate undo action and supplies the current observation.

After journaling, la_session_install can consume answers directly into
the same active row. It validates the question kinds, spaces and final
layout IDs. It releases transient questions before standing questions,
preserves the standing count and replaces the separate accepted hold.
The intrinsic input takes its new epoch. If any graph reservation fails,
the row and answer loans both remain available. On success no second
transfer is allowed.

## Resuming isolated work

[work.lsrk](work.lsrk) combines the jobs frame stack and txn cursor.
Start an active job with an empty stack. A call to la_session_begin
takes the work slot, root question handle, full node key, bookmark
index and grid-lane status. The session lends one u64 sequence to all
its polls. Keep it across slot reuse. The provider keeps the typed
solver objects and supplies the same tree, arena and stack on resume.

| la_session_poll | Caller action |
|---|---|
| 0 | Supply another budget slice. |
| 1 | Resolve ticket.request and acknowledge with la_session_asked. |
| 2 or 6 | Transfer the answer or refusal once with la_session_take. Retire a refused stack through jobs. |
| 3 | Read the saved continuation. Return step zero with no additional spend. |
| 4 | Run the solver at ticket.handle and report its step and actual spend with la_session_stepped. |
| 7 | Reject a stale owner or a short stack. |
| 8 | Publish the pending effects for this node with la_session_publish. |
| 9 | The sequence would wrap or go backwards. Keep the work and investigate the session counter. |

Return the exact ticket for each acknowledgement. An outstanding poll
does not charge twice. An immediate bookmark ask has zero credit.
The provider reserves cache and observation work before acknowledging
a finished frame. The session returns the txn finish flags, height proof
and provisional revision. It propagates the revision to a parent and
retains a dirty memo even on a refusal. A nonzero run serial permits
the finished_children callback for a completed box. Pass keep=true only
when that solver calls CompletedChildren::keep. The default callback
keeps nothing. The compact bookmark in the completion flags carries
only the new fragment and serial into publication.

Start with zero used slots and a zeroed observation index. Lend eight
u64 index words and six u64 data words per slot. Pass the whole index
to begin, retaining the high-water extent across removals. Each leaf
holds a one-based position in the dense data. Each row stores the full
node key, borrowed fragment, serial, dirty start, dirty end and packed
overlay offset and count. On a short loan, grow it and retry publication
with the same ticket. Replacement still works in a full directory.

Initialize retired with la_session_new_mark(fragment: 0, serial: 0).
Replacement and la_session_forget transfer the displaced overlay index
to this record. Retire its storage and clear the record before the next
transfer. Removal moves the last row and repairs its directory position.
Bookmarks borrow fragments and never acquire a hold.

For la_session_overlay lend a separate zeroed observation index for
each set. Pass its starting word offset and only that set's storage,
including any free capacity. Reserve eight u64 words per child. Children
and both endpoints passed to la_session_dirty use all 64 bits.
la_session_placements checks the accepted fragment, run and space and
starts a nine-word cursor. Pass it and the same set to la_obs_poll.
On 2, resolve child cursor[5] minus one. On 1, yield and retain all
nine words. Zero ends the scan and 3 reports a short cursor. Discard
the unfinished list if resolution refuses.

The private tests use real K cursors and supplied solver replies. The
Rust provider still owns recursive solver calls, typed shaping data,
the live directory and the loans that let one callback borrow the tree,
graph, cache and journal together. No additional Rust row is claimed.

## Draining cold solver records

[cold.lsrk](cold.lsrk) drains one staged result from jobs. The provider
keeps the active job and a single mutable cursor. Call
la_session_cold_begin once per result and keep the original eight-word
records and three-word bookmark rows intact through la_session_cold_end.
When the last serial is zero, a layout result takes the next nonzero
serial. Measurement keeps zero. Neither drains the staged vectors.

| la_session_cold_poll | Caller action |
|---|---|
| 0 | Restore the correct job and complete loans. |
| 1 | Pass the matching child, graph and node cache to la_session_cold_cache. |
| 2 | Supply the normalized intrinsic input to la_session_cold_observe. |
| 3 | Lend the interned measure offer to the same operation. Release the temporary hold after success. |
| 4 | Record the layout with its original space and optional child run. |
| 5 | Transfer the next bookmark through la_session_cold_mark. Retire a displaced index before reuse. |
| 6 | Call la_session_cold_end and return the result serial. |

Use the same session serial, transaction, graph, tree projection and
observation directory throughout. The provider supplies the parent
epoch, display, position, previous answers and measured leaf status.
The session determines whether the journal needs a save. On refusal
retry the same action. A completed save belongs to the transaction
even when the subsequent graph reservation fails. The next attempt
uses that entry. A failed reservation publishes no row or counters.
The provider still owns recursive solver access and the normalized
offers. The transaction remains responsible for commit or rollback.

## Tree field journal

[journal.lsrk](journal.lsrk) ties a transaction field entry to a
live job and tree. It covers existing writable nodes. The transaction
already owns the final fields of nodes inserted during this transaction.
Use the same session, job serial, generation, tree and arena handles,
slot and tree source identity throughout the edit. The provider lends
the same intact tree, heap, leaf table, undo and transaction loans.
Keep a nonrecycled u64 sequence for the session and a zeroed u64
owner word per journal entry. Retain the returned token with the job.

1. Bind with la_session_tree_bind. Pass the tree's full source identity
   and node including generation.
2. Call la_session_tree_capture. It rejects a full journal before saving
   the leaf. On success it acquires all three field payloads, installs
   the 16-word txn entry and publishes the sequence. A zero return
   means success. On a leaf growth request grow the indicated loan
   and retry. A saved source occupies token.depth in the leaf undo
   stack. Use the leaf reply to clone the host's opaque object there.
3. Apply text through la_session_tree_text. The top token authorizes
   a local write and the txn dirty set update. Invalid text leaves
   the turn unchanged. The caller still routes other field writes and
   the matching changes to the measured leaf table.
4. Finish the top field record with la_session_tree_finish. Use
   commit=true to retire a snapshot that will never be restored,
   including a cancelled unused capture. Use false for rollback.
   It consumes the transaction's remaining record and ancestor
   allowances first. A zero return requests more budget. Return 2
   means the leaf reply already transferred and an ancestor walk
   remains. Keep the token and resume. Return 1 consumes the entry.
   A continuation clears the leaf reply. Process a reply only on 1
   or 2. Stale tokens return LA_SESSION_TREE_BAD. Grow a short leaf
   loan before retrying. Continue the transaction scheduler for
   earlier entries, dirty keys, observations and final retirement.

## Insertion and reparenting

The same job can insert a child or change a node's parent while a
field token is outstanding. Give each edit its own token. Use the same
nonrecycled sequence and owner directory for every kind of edit.

1. For la_session_tree_insert bind the parent key, or an empty key for
   a root. Pass the original parent option and the new style. Success
   replaces the key in this token with the inserted node and generation.
   For la_session_tree_move bind the child and pass the new parent and
   ordinal. The transaction records the former ordinal and epochs.
2. Lend the actual tree slots, child vectors, heap, undo rows, dirty
   set and crossed keys. Provide one owner word per undo row. A false
   result publishes no token. Check capacity and tree identity before
   retrying. Keep both the job and its frame slot alive.
3. At commit or rollback process the top token with
   la_session_tree_finish_edit. Retire cache and leaf state before
   undoing insertion. Return 0 needs more budget, 2 keeps the token
   live, and 1 releases the token. Reject LA_SESSION_TREE_BAD. Commit
   keeps the topology. A rollback across parents first detaches the
   child, finishes that ancestor walk, and then restores the original
   ordinal. The last walk for an undone insert can outlive the slot.
   The owner sequence protects the journal until that walk finishes.

The Rust provider still owns simultaneous access to the live stores
and the actual opaque leaf object. These tests exercise isolated K
transfers. They add no coverage credit for the provider.

## Publishing a root

The live adapter for job.rs:549 uses [the typed table](core/accepted.lsrk).
Each row occupies 12 bytes. K reads and writes space, solver and fragment
together. A miss is distinct from a triple of zeros. The Rust caller lends
buffers, grows them to the requested lengths, translates solver tags and
performs its existing retain and release calls. Reads return a copy.
Replacement, removal and pop transfer the old value to the caller. A
failed reservation leaves the incoming row intact for retry. The audit
driver compares two fills and drains with stock Pages, including high
generations, removal, replacement, restoration and node iteration.

[roots.lsrk](roots.lsrk) installs one completed layout in the
directory entry borrowed from the provider. LaSessionRoot owns the
fragment and its interned space. A present fragment can have ID zero.
Only single-root sessions also replace the separate legacy hold.

1. Call la_session_root_begin with the old entry, legacy value, new
   solver and fragment key. Supply a live answer to la_session_root_box.
   It verifies the fragment, retains it and advances revalidation
   counters. Keep the publication across the scene diff and patch
   walk. To abort, call la_session_root_cancel once. Grow a short
   release queue before retrying.
2. During a transaction call la_session_root_save for the entry and
   again with save_legacy for a single root. Call la_session_save for
   the observation. Each returns 1 for a new snapshot, 0 when none
   was needed and 2 for a failed save. A root snapshot retains the
   space and both dependent edges as well as the fragment.
3. After consuming the patches call la_session_root_publish. Lend
   the cache's four words (bookmark, serial, isolated ID, serial),
   the observation flag and 74 words, the live space and the receipt
   output with two words available. IDs use bit 32 for presence.
   Publication checks that the directory still matches the snapshot.
   The answer transfers to the root. Legacy and observation holds
   are independent. If the release queue cannot fit, K undoes its
   new space and edge retains and leaves the answer ready for retry.
4. Dispatch journal entries in reverse order. Use la_session_finish_save
   for an observation and la_session_root_finish_save for a root or
   legacy entry. Commit releases the snapshot. Rollback releases the
   replacement and transfers the saved entry back.

The provider still schedules the diff, walks roots, runs callbacks,
selects the top journal entry and lends live stores. The joined
tests exercise K publication with supplied answers and receipts.

## Shaping replies

[shaping.lsrk](shaping.lsrk) binds a job's pending table to owned input
and run handles. The pending slot becomes reusable on delivery. The
payload can outlive that slot through multiple glyph checks. Initialize
LaSessionShapes with la_session_shapes and the tree's full identity.
Keep it across job serials for late replies. Lend these arrays together.

| Loan | Contents |
|---|---|
| pending | The jobs ticket directory with three header words and nine u64 words per slot. Call la_job_rehash after growing. |
| bindings | One u32 payload ID per pending slot. Preserve the old prefix on growth. |
| rows | Twelve u64 words per outstanding payload, including the deferred checks. |
| answers | The top frame's shaping span in a u64 array. Zero means awaiting a reply. Tag 1 holds the run ID and tag 2 the failure code. |

1. Issue with la_job_ticket. When the batch reaches the caller, use
   la_session_shape_post in run index order. Pass the original input
   handle and the destination index within the frame. Grow a short
   loan before retrying the same unpublished ticket.
2. la_session_shape_receive consumes a known ticket once. Return 2
   means live and 1 means stale. Both transfer the result. Return 0
   leaves an unknown ticket with the caller. On 3 restore the loans
   or complete the synchronous reply first. Only live replies increase
   the received count.
3. Read la_session_shape_loan. Stage 3 means no work. At stage 0 lend
   the original request, paragraph bytes, font size and the run's
   glyph words to la_session_shape_check. Each call checks up to 1,024
   glyphs. A return of 1 suspends. Return 0 requires the correct loan.
   Short replies finish before the next deferred check.
4. Stage 1 is eligible for caching, even after the job changes. Stage 2
   carries the failure and any rejected run to retire. Reserve cache
   and retirement work before calling la_session_shape_finish. Return
   0 keeps the payload for retry. Return 1 consumes it without touching
   a stale frame. Return 2 installs it and marks a failed frame
   provisional. Transfer the handles once on either successful return.
5. On session close detach the ticket table and bindings. Poll
   la_session_shape_retire until zero. Return 1 skips a previously
   transferred row. Return 2 supplies an input and optional run.
   Supply two output words and the full row storage on retry after 3.

The host still supplies the typed payloads, synchronous shaper and
cache storage. The checks use real K tree, frame and ticket operations
with supplied glyph data. They add no Rust file claim.

## State and publication

The group on each table heading is the writer of that code. A method extending
another group's receiver works on the receiver owner's loan. No method owns a
second copy of the session. A returned plain value belongs to the caller.

| State | Writer, publication and release |
|---|---|
| Keys, geometry, budgets, metric replies | Core operates on stack values. The caller passes the budget exclusively and consumes replies only on success. A host supplies one immutable measurement at a time. |
| Page indices and maps | Core owns growth, search and removal. The containing session table owns payloads through remove or shutdown. |
| Decimal terms and calculations | Lengths builds the tree's calculation table. The tree freezes it for layout. Host sizing commits a complete edit after resolving the requested terms. |
| Text, fonts and inline output | Text owns paragraph and run buffers and line lookups. A completed lookup transfers one hold to its caller. The job drops unconsumed requests. |
| Space keys, bytes and exclusion rectangles | Lists interns per arena, retaining dependencies through last release. Lists owns child directories, arena-specific chunk references and optional lane records. |
| Nodes and admission | Tree installs immutable style and measurement sources, validates generations and owns snapshots until transfer to the undo journal. |
| Fragment pages, references, caches and FIFO | Graph reserves before insertion, retains outgoing edges, releases overwritten slots and drains final holds. A read borrows. No lookup implicitly acquires a hold. |
| Canonical tables, receipts, interim roots | Scene owns walk stacks, operation buffers and interim holds. The caller owns a returned snapshot. Apply checks the base. Views projects published geometry without retaining it. |
| Leaf replies and proofs | Leaf validates the host source and memoizes by question. Edits invalidate memo entries. Observe owns retained answers, with non-owning child cursors. |
| Frames, pending tickets and publication | Jobs owns one session. Delivery checks identity. Finish transfers an answer, cancellation discards drafts and retirement drains all retained state. |
| Turns, isolated runs and boundary patches | Txn journals displaced holds before editing. Commit retires them. Rollback restores them in reverse and retires speculative state. |
| Fixtures and product builds | Txn owns test sessions and example registrations. No fixture implements a production service. |

## Reading the index

The rows include macro expansions, public tuple elements, explicit trait
implementations and debug-only counters. Fields follow their Rust names unless
expanded into ordered components or a handle in shared.lsrk. Tuple elements use
positional order. Ellipses in LA constants expand to the upper snake case of each
listed variant, in order from zero. K sums keep variant names. Value copies,
construction, equality, ordering, hashing and defaults implied by derives apply
fieldwise, respecting Rust's declared defaults. Storage owners handle clone and
release explicitly. A trait names a dispatch contract, with borrowed arguments
valid for one call. An associated type names the corresponding return value.
Reexports refer to the same entry as the definition.

| Rust namespace or reexport | K counterpart and owner |
|---|---|
| exact_layout | Joined la_ functions and La types under the session |
| types, child_list, fragment, incremental, interim, job, lanes, leaf, receipt, shaper, space, style | Same-named source tables below, with nested modules identified by path |
| no_std_collections::{HashMap, HashSet, DefaultHasher} | la_map_* with metadata and bucket loans, shared/entries.lsrk for named Hash and Eq and K key/value handles, and LaDefaultHasher in core. |
| exact_layout_unit::{SCALE, FIT_ALLOWANCE, fits} | LU_SCALE, LU_FIT_ALLOWANCE, lu_fits from unit |
| LayoutUnit::{SCALE, ZERO, MIN, MAX, from_raw, raw, add, sub, from_f32, from_f64, saturating_from_f64, to_f64} | Raw i32, LU_SCALE, 0, i32 bounds, identity, lu_add/sub, lu_quantize32, lu_quantize, lu_saturating, lu_pixels |
| LayoutSum::{ZERO, from_raw, raw, add_unit, sub_unit, saturate_to_unit}, LayoutPos::{from_raw, raw} | Raw i64, LU_SUM_ZERO, identity, lu_sum and lu_narrow |
| LayoutSize, LayoutPoint, LayoutRect, LayoutSides, Available | LaLayoutSize, LaLayoutPoint, LaLayoutRect, LaLayoutSides, LaAvailable by value |
| Rounding, UnitDiagnostic, DistributionRule | LU_ mode and error tags. Distribution rules reserved to unit |
| ConversionSite, CONVERSION_TABLE, FlexItem | LuConversionSite, lu_conversion and the unit group's flexible item interface |
| mul_div, resolve_percent, percent_px, eval_calc_f64, snap_edge, snap_span, distribute_phase, resolve_flexible_lengths | lu_mul_div, lu_resolve, lu_percent, lu_eval_calc, lu_snap_edge, lu_snap. Distribution and flex remain with the unit writer. |
| examples/common::{registry, run}, tests/support/pair::Pair | la_example_registry, la_example_run and LaPair in txn and jobs respectively |

### src/types.rs · core

| Rust item and public members | K interface |
|---|---|
| `NodeKey { index, generation }` | `LaNodeKey` |
| `NodeKey::ANONYMOUS_TEXT` | `LA_NODE_KEY_ANONYMOUS_TEXT` |
| `NodeKey::anonymous_text` | `la_node_key_anonymous_text` |
| `NodeKey::is_anonymous_text` | `la_node_key_is_anonymous_text` |
| `NodeKey::owner` | `la_node_key_owner` |
| `BreakRules { 0 }` | `u32` |
| `BreakTokenId { 0 }` | `u32` |
| `Definite { 0 }` | `bool` |
| `EnvRevision { 0 }` | `u64` |
| `Epoch { 0 }` | `u64` |
| `EstimateRevision { 0 }` | `u64` |
| `ExclusionSpaceId { 0 }` | `u32` |
| `FragmentId { 0 }` | `u32` |
| `LinesId { 0 }` | `u32` |
| `SpaceId { 0 }` | `u32` |
| `WritingMode { HorizontalTb, VerticalRl, VerticalLr, SidewaysRl, SidewaysLr }` | `u32 LA_WRITING_MODE_…` |
| `WritingMode::is_vertical` | `la_writing_mode_is_vertical` |
| `WritingMode::is_unsupported` | `la_writing_mode_is_unsupported` |
| `Direction { Ltr, Rtl }` | `u32 LA_DIRECTION_…` |
| `Writing { mode, direction }` | `LaWriting` |
| `MarginStrut { positive, negative }` | `LaMarginStrut` |
| `Fragmentainer { available_block, break_rules }` | `LaFragmentainer` |
| `BreakRules::COLUMN` | `LA_BREAK_RULES_COLUMN` |
| `BreakRules::COLUMN_CONTENT` | `LA_BREAK_RULES_COLUMN_CONTENT` |
| `ColumnBreak { Auto, Avoid, Force }` | `u32 LA_COLUMN_BREAK_…` |
| `HeightProof { Definite, Measured, Unproved }` | `u32 LA_HEIGHT_PROOF_…` |
| `Baselines { first, last }` | `LaBaselines` |
| `Baselines::for_alignment` | `la_baselines_for_alignment` |
| `Baselines::horizontal` | `la_baselines_horizontal` |
| `OutOfFlow { node, static_position, static_writing, static_rect, containing_block }` | `LaOutOfFlow` |
| `StaticAlignment { Near, Far, Center, SafeCenterNear, SafeCenterFar, SafeFar, SafeNear, SpaceCenter, SpaceEnd, SafeSpaceCenter, SafeSpaceEnd, SafeSpaceStart }` | `u32 LA_STATIC_ALIGNMENT_…` |
| `StaticPositionRect { size, align }` | `LaStaticPositionRect` |
| `PositioningContainer { padding_box, writing }` | `LaPositioningContainer` |
| `Writing::reversed_physical_axes` | `la_writing_reversed_physical_axes` |
| `OutOfFlow::static_offset` | `la_out_of_flow_static_offset` |
| `OutOfFlow::static_offer` | `la_out_of_flow_static_offer` |
| `OutOfFlow::forwarded` | `la_out_of_flow_forwarded` |
| `SubtreeDeps { percentage, calc, available_block, viewport, clearance, nan_lengths }` | `LaSubtreeDeps` |
| `SubtreeHints { unproven_natural_height, intrinsic_depends_on_block, node_flags }` | `LaSubtreeHints` |
| `SubtreeHints::NODE_NO_OWN_INLINE_BASIS` | `LA_SUBTREE_HINTS_NODE_NO_OWN_INLINE_BASIS` |
| `SubtreeHints::NODE_FIXED_PX_INLINE` | `LA_SUBTREE_HINTS_NODE_FIXED_PX_INLINE` |
| `SubtreeHints::UNPROVEN` | `la_subtree_hints_unproven()` |
| `SubtreeHints::node_no_own_inline_basis` | `la_subtree_hints_node_no_own_inline_basis` |
| `SubtreeHints::node_fixed_px_inline` | `la_subtree_hints_node_fixed_px_inline` |

### src/ratio.rs · core

| Rust item and public members | K interface |
|---|---|
| `AspectRatio` | `LaAspectRatio` |
| `AspectRatio::new` | `la_aspect_ratio_new` |
| `AspectRatio::preferred` | `la_aspect_ratio_preferred` |
| `AspectRatio::transfer` | `la_aspect_ratio_transfer` |

### src/host.rs · core

| Rust item and public members | K interface |
|---|---|
| `HostAxis { Definite, Maximum, Fit }` | `u32 LA_HOST_AXIS_…` |
| `HostBlock` | `LaHostBlock` |
| `HostBlock::measure` | `la_host_block_measure` |
| `HostBlock::offer` | `la_host_block_offer` |
| `HostBlock::top_layer_style` | `la_host_block_top_layer_style` |
| `HostBlock::root_style` | `la_host_block_root_style` |
| `HostBlock::used` | `la_host_block_used` |

### src/pages.rs · core

| Rust item and public members | K interface |
|---|---|
| `PageKey` | `LaPageKey dispatch` |
| `PageKey::slot` | `la_page_key_slot` |
| `u32<PageKey>::slot` | `la_u32_page_key_slot` |
| `FragmentId<PageKey>::slot` | `la_fragment_id_page_key_slot` |
| `NodeKey<PageKey>::slot` | `la_node_key_page_key_slot` |
| `SceneKey<PageKey>::slot` | `la_scene_key_page_key_slot` |
| `Pages` | paired index and pool loans initialized by `la_pages_default` |
| `Pages<Default>::default` | `la_pages_default` |
| `Pages::get` | `la_pages_get` |
| `Pages::get_mut` | `la_pages_get_mut` |
| `Pages::find` | `la_pages_find` |
| `Pages::find_mut` | `la_pages_find_mut` |
| `Pages::get_or_insert_with` | `la_pages_get_or_insert_with` and `la_page_make_with` for fixed-width slots |
| `Pages::contains_key` | `la_pages_contains_key` |
| `Pages::insert` | `la_pages_insert` |
| `Pages::remove` | `la_pages_remove` |
| `Pages::pop` | `la_pages_pop` |
| `Pages::iter` | `la_pages_iter` |
| `Pages::nodes` | `la_pages_nodes` |
| `Pages::len` | `la_pages_len` |
| `Pages::is_empty` | `la_pages_is_empty` |
| `NodeMarks` | `LaNodeMarks` |
| `NodeMarks::insert` | `la_node_marks_insert` |
| `NodeMarks::contains` | `la_node_marks_contains` |
| `NodeMarks::len` | `la_node_marks_len` |
| `NodeMarks::is_empty` | `la_node_marks_is_empty` |
| `NodeMarks::clear` | `la_node_marks_clear` |
| `NodeMarks::reclaim` | `la_node_marks_reclaim` |
| `Pages::retire` | `la_pages_retire` |

### src/lib.rs · core

| Rust item and public members | K interface |
|---|---|
| `DefaultHasher` | `LaDefaultHasher` |
| `DefaultHasher::new` | `la_default_hasher_new` |
| `DefaultHasher<Default>::default` | `la_default_hasher_default` |
| `DefaultHasher<Hasher>::finish` | `la_default_hasher_hasher_finish` |
| `DefaultHasher<Hasher>::write` | `la_default_hasher_hasher_write` |

### src/percentage.rs · lengths

| Rust item and public members | K interface |
|---|---|
| `AuthoredPercentage` | `LaAuthoredPercentage` |
| `AuthoredPercentage<FromStr>::Err` | `LaAuthoredPercentageErr` |
| `AuthoredPercentage<FromStr>::from_str` | `la_authored_percentage_from_str` |
| `AuthoredPercentage::from_basis_points` | `la_authored_percentage_from_basis_points` |
| `AuthoredPercentage::fraction` | `la_authored_percentage_fraction` |
| `AuthoredPercentage::is_zero` | `la_authored_percentage_is_zero` |
| `AuthoredPercentage::checked_add` | `la_authored_percentage_checked_add` |
| `AuthoredPercentage::negated` | `la_authored_percentage_negated` |
| `AuthoredPercentage::sum_against` | `la_authored_percentage_sum_against` |

### src/calculation.rs · lengths

| Rust item and public members | K interface |
|---|---|
| `CalcValue { Linear, Number, Compare }` | `LaCalcValue.Linear / .Number / .Compare` |
| `CalcValue<From CalcExpression>::from` | `la_calc_value_from_calc_expression` |
| `CalcFunction { Min, Max, Clamp }` | `u32 LA_CALC_FUNCTION_…` |
| `CalcOperator { Add, Subtract, Multiply, Divide }` | `u32 LA_CALC_OPERATOR_…` |
| `CalcComparison` | `LaCalcComparison` |
| `CalcValue::compare` | `la_calc_value_compare` |
| `CalcValue::binary` | `la_calc_value_binary` |
| `CalcValue::reads_basis` | `la_calc_value_reads_basis` |
| `CalcTable::insert_length` | `la_calc_table_insert_length` |
| `CalcTable::insert_value` | `la_calc_table_insert_value` |
| `CalcTable::upper_bound` | `la_calc_table_upper_bound` |

### src/style/resolve.rs · lengths

| Rust item and public members | K interface |
|---|---|
| `resolve_stretch` | `la_resolve_stretch` |
| `resolve_length` | `la_resolve_length` |
| `resolve_lengths` | `la_resolve_lengths` |
| `resolve_nonneg_edges` | `la_resolve_nonneg_edges` |
| `resolve_margins` | `la_resolve_margins` |
| `resolve_signed_edges` | `la_resolve_signed_edges` |

### src/style_forms.rs · lengths

| Rust item and public members | K interface |
|---|---|
| `SizeKeyword { MinContent, MaxContent, FitContent, Stretch, Content }` | `u32 LA_SIZE_KEYWORD_…` |
| `SizeKeyword::name` | `la_size_keyword_name` |
| `SizeKeyword::is_intrinsic` | `la_size_keyword_is_intrinsic` |
| `SizeKeyword::evaluate` | `la_size_keyword_evaluate` |
| `TextIndent { amount, hanging, each_line }` | `LaTextIndent` |
| `TextIndent<Default>::default` | `la_text_indent_default` |
| `TabSize { Spaces, Length }` | `LaTabSize with LA_TAB_SIZE_…` |
| `TabSize<Default>::default` | `la_tab_size_default` |
| `TextCase { None, Uppercase, Lowercase, Capitalize, MathAuto }` | `u32 LA_TEXT_CASE_…` |
| `TextTransform { case, full_width, full_size_kana }` | `LaTextTransform` |
| `TextProperties { indent, tab_size, transform, line_height_number }` | `LaTextProperties` |
| `SharedTextProperties` | `LaSharedTextProperties` |
| `SharedTextProperties<From TextProperties>::from` | `la_shared_text_properties_from_text_properties` |
| `SharedTextProperties<Deref>::Target` | `LaSharedTextPropertiesTarget` |
| `SharedTextProperties<Deref>::deref` | `la_shared_text_properties_deref` |
| `SharedTextProperties<Debug>::fmt` | `la_shared_text_properties_debug_fmt` |
| `SharedTextProperties<PartialEq>::eq` | `la_shared_text_properties_partial_eq` |
| `SharedTextProperties::unsupported` | `la_shared_text_properties_unsupported` |
| `SharedTextProperties::unsupported_measurement` | `la_shared_text_properties_unsupported_measurement` |
| `TextProperties::resolve_indent` | `la_text_properties_resolve_indent` |
| `LineHeightValue { Normal, Number, Length }` | `LaLineHeightValue with LA_LINE_HEIGHT_VALUE_…` |
| `TextStyle::properties_mut` | `la_text_style_properties_mut` |
| `TextStyle::set_line_height` | `la_text_style_set_line_height` |
| `TextStyle::used_line_height` | `la_text_style_used_line_height` |
| `TextStyle::font_size_unit` | `la_text_style_font_size_unit` |

### src/positioned.rs · lengths

| Rust item and public members | K interface |
|---|---|
| `relative_offset` | `la_relative_offset` |
| `abspos_self_alignment` | `la_abspos_self_alignment` |

### src/shaper.rs · text

| Rust item and public members | K interface |
|---|---|
| `BidiLevel { 0 }` | `u8` |
| `FeatureSetId { 0 }` | `u32` |
| `Lang { 0 }` | `u32` |
| `Script { 0 }` | `u32` |
| `FontInstance { 0 }` | `LaFontInstance` |
| `FontId` | `LaFontInstance` |
| `FontId` | `la_font_id` |
| `FontInstance<Default>::default` | `la_font_instance_default` |
| `FontInstance::CUSTOM_STACK_BASE` | `LA_FONT_INSTANCE_CUSTOM_STACK_BASE` |
| `FontInstance::GENERIC_BASE` | `LA_FONT_INSTANCE_GENERIC_BASE` |
| `FontInstance::generic` | `la_font_instance_generic` |
| `FontInstance::custom_stack` | `la_font_instance_custom_stack` |
| `FontInstance::generic_spec` | `la_font_instance_generic_spec` |
| `FontInstance::custom_stack_spec` | `la_font_instance_custom_stack_spec` |
| `FontInstance::at_size` | `la_font_instance_at_size` |
| `FontInstance::size` | `la_font_instance_size` |
| `Glyph { id, advance, x_offset, y_offset, cluster }` | `LaGlyph` |
| `FontMetrics { ascent, descent, line_gap, x_height, alphabetic_baseline, ideographic_baseline, hanging_baseline }` | `LaFontMetrics` |
| `ShapeParagraph` | `LaShapeParagraph` |
| `ShapeParagraph::with_capacity` | `la_shape_paragraph_with_capacity` |
| `ShapeParagraph::push` | `la_shape_paragraph_push` |
| `ShapeParagraph::ptr_eq` | `la_shape_paragraph_ptr_eq` |
| `ShapeParagraph::hash` | `la_shape_paragraph_hash` |
| `ShapeParagraph::as_str` | `la_shape_paragraph_as_str` |
| `ShapeParagraph<Default>::default` | `la_shape_paragraph_default` |
| `ShapeParagraph<From ref_str>::from` | `la_shape_paragraph_from_ref_str` |
| `ShapeParagraph<From String>::from` | `la_shape_paragraph_from_string` |
| `ShapeParagraph<Debug>::fmt` | `la_shape_paragraph_debug_fmt` |
| `ShapeParagraph<AsRef>::as_ref` | `la_shape_paragraph_as_ref` |
| `ShapeParagraph<Deref>::Target` | `LaShapeParagraphTarget` |
| `ShapeParagraph<Deref>::deref` | `la_shape_paragraph_deref` |
| `ShapeParagraph<PartialEq>::eq` | `la_shape_paragraph_partial_eq` |
| `ShapeParagraph<PartialEq ref_str>::eq` | `la_shape_paragraph_partial_eq_ref_str_eq` |
| `ShapeParagraph<Hash>::hash` | `la_shape_paragraph_write_hash` |
| `ShapeRequest { paragraph, shared, target, context, font, features, level, script, lang }` | `LaShapeRequest` |
| `BitSet` | `LaSpan of bits` |
| `ShapedRun { glyphs, font, unsafe_to_break, unsafe_to_concat }` | `LaShapedRun` |
| `ShaperCapabilities { range_in_context, unsafe_to_break, unsafe_to_concat }` | `LaShaperCapabilities` |
| `Segmentation { boundaries, provider, version }` | `LaSegmentation` |
| `ShapeTicket { session, generation, job_id, node, epoch, run_index }` | `LaShapeTicket` |
| `ShapeInput { paragraph, target, context, font, features, level, script, lang, metric_revision }` | `LaShapeInput` |
| `ShapeInput<Ord>::cmp` | `la_shape_input_ord_cmp` |
| `ShapeInput<PartialOrd>::partial_cmp` | `la_shape_input_partial_ord_partial_cmp` |
| `ShapeInput::request` | `la_shape_input_request` |
| `ShapeRequest::is_valid` | `la_shape_request_is_valid` |
| `ShapeRequest::accepts` | `la_shape_request_accepts` |
| `ShapeRequest::accepts_glyph` | `la_shape_request_accepts_glyph` |
| `ShapeBatch { requests }` | `LaShapeBatch` |
| `CollectShapes` | `LaCollectShapes dispatch` |
| `CollectShapes::reserve` | `la_collect_shapes_reserve` |
| `CollectShapes::collect` | `la_collect_shapes_collect` |
| `CollectShapes::poll_batch` | `la_collect_shapes_poll_batch` |
| `FALLBACK_BYTES_PER_POLL` | `LA_FALLBACK_BYTES_PER_POLL` |
| `Shaper` | `LaShaper dispatch` |
| `Shaper::collector` | `la_shaper_collector` |
| `Shaper::shape` | `la_shaper_shape` |
| `Shaper::poll_shape` | `la_shaper_poll_shape` |
| `Shaper::poll_text` | `la_shaper_poll_text` |
| `Shaper::metrics` | `la_shaper_metrics` |
| `Shaper::fallback` | `la_shaper_fallback` |
| `Shaper::fallback_window_limit` | `la_shaper_fallback_window_limit` |
| `Shaper::fallback_is_edit_local` | `la_shaper_fallback_is_edit_local` |
| `Shaper::fallback_window` | `la_shaper_fallback_window` |
| `Shaper::word_boundaries` | `la_shaper_word_boundaries` |
| `Shaper::capabilities` | `la_shaper_capabilities` |
| `DeterministicShaper { em }` | `LaDeterministicShaper` |
| `DeterministicShaper<Default>::default` | `la_deterministic_shaper_default` |
| `DeterministicShaper<Shaper>::fallback_is_edit_local` | `la_deterministic_shaper_shaper_fallback_is_edit_local` |
| `DeterministicShaper<Shaper>::shape` | `la_deterministic_shaper_shaper_shape` |
| `DeterministicShaper<Shaper>::metrics` | `la_deterministic_shaper_shaper_metrics` |
| `DeterministicShaper<Shaper>::fallback` | `la_deterministic_shaper_shaper_fallback` |
| `DeterministicShaper<Shaper>::word_boundaries` | `la_deterministic_shaper_shaper_word_boundaries` |
| `DeterministicShaper<Shaper>::capabilities` | `la_deterministic_shaper_shaper_capabilities` |

### src/lines.rs · text

| Rust item and public members | K interface |
|---|---|
| `LineRecord { bytes, source, origin, height, baseline, used, forced, glyphs, text_ranges, selection_extension, inline_extent, atomics }` | `LaLineRecord` |
| `LineRecord::bounds` | `la_line_record_bounds` |
| `LineSelectionExtension { source, advance }` | `LaLineSelectionExtension` |
| `LineTextRange { character, source, position, width }` | `LaLineTextRange` |
| `LineGlyph { glyph, face, source, position }` | `LaLineGlyph` |
| `LineGlyph<PartialEq>::eq` | `la_line_glyph_partial_eq` |
| `LineGlyph<Hash>::hash` | `la_line_glyph_hash` |
| `LineAtomic { node, source, bounds }` | `LaLineAtomic` |
| `LinesHash` | `LaLinesHash` |
| `LinesHash::of` | `la_lines_hash_of` |
| `LinesHash::add_glyphs` | `la_lines_hash_add_glyphs` |
| `LinesHash::add_part` | `la_lines_hash_add_part` |
| `LinesHash::lines` | `la_lines_hash_lines` |
| `LinesHash::is_empty` | `la_lines_hash_is_empty` |
| `LinesHash::finish` | `la_lines_hash_finish` |
| `LineIntern` | `LaLineIntern` |
| `LineIntern::new` | `la_line_intern_new` |
| `LineIntern::of` | `la_line_intern_of` |
| `LineIntern::into_records` | `la_line_intern_into_records` |
| `LineIntern<Drop>::drop` | `la_line_intern_drop` |
| `LinesId<PageKey>::slot` | `la_lines_id_page_key_slot` |
| `InlineCacheTable` | `LaInlineCacheTable dispatch` |
| `InlineCacheTable::as_any_mut` | `la_inline_cache_table_as_any_mut` |
| `InlineCacheTable::close` | `la_inline_cache_table_close` |
| `InlineCacheSlot` | `LaInlineCacheSlot` |
| `InlineCacheSlot::with_if_present` | `la_inline_cache_slot_with_if_present` |
| `InlineCacheSlot::with_or_init` | `la_inline_cache_slot_with_or_init` |

### src/space.rs · lists

| Rust item and public members | K interface |
|---|---|
| `ConstraintSpace { available, fixed, percent_basis, ignore_own_size, ignore_own_bounds, layout_root, new_formatting_context, margin_strut, bfc_offset, clearance_floor, exclusions, fragmentainer, incoming_break, writing, env }` | `LaConstraintSpace` |
| `ConstraintSpace::normalize` | `la_constraint_space_normalize` |
| `ConstraintSpace::normalize_for` | `la_constraint_space_normalize_for` |
| `ConstraintSpace<PartialEq>::eq` | `la_constraint_space_partial_eq` |
| `ConstraintSpace<Hash>::hash` | `la_constraint_space_hash` |
| `ExclusionRect { rect, side }` | `LaExclusionRect` |
| `ExclusionSpace { rects }` | `LaExclusionSpace` |
| `SpaceInterner` | `LaSpaceInterner` |
| `SpaceInterner<Default>::default` | `la_space_interner_default` |
| `SpaceInterner::lookup_hashed` | `la_space_interner_lookup_hashed` |
| `SpaceInterner::intern` | `la_space_interner_intern` |
| `SpaceInterner::intern_for` | `la_space_interner_intern_for` |
| `SpaceInterner::intern_hashed` | `la_space_interner_intern_hashed` |
| `SpaceInterner::get` | `la_space_interner_get` |
| `SpaceInterner::retain` | `la_space_interner_retain` |
| `SpaceInterner::release` | `la_space_interner_release` |
| `SpaceInterner::release_edges` | `la_space_interner_release_edges` |
| `ExclusionSpaceInterner` | `LaExclusionSpaceInterner` |
| `ExclusionSpaceInterner::intern` | `la_exclusion_space_interner_intern` |
| `ExclusionSpaceInterner::get` | `la_exclusion_space_interner_get` |
| `ExclusionSpaceInterner::retain` | `la_exclusion_space_interner_retain` |
| `ExclusionSpaceInterner::release` | `la_exclusion_space_interner_release` |

### src/child_list.rs · lists

| Rust item and public members | K interface |
|---|---|
| `CHUNK_SIZE` | `LA_CHUNK_SIZE` |
| `PlacedChild { offset, fragment }` | `LaPlacedChild` |
| `ChildList` | `LaChildList` |
| `ChildList<Default>::default` | `la_child_list_default` |
| `ChildList<Debug>::fmt` | `la_child_list_debug_fmt` |
| `ChildList<PartialEq>::eq` | `la_child_list_partial_eq` |
| `ChildList<Hash>::hash` | `la_child_list_hash` |
| `ChildList<Clone>::clone` | `la_child_list_clone` |
| `ChildList<Drop>::drop` | `la_child_list_drop` |
| `ChildIter` | `LaChildIter` |
| `ChildIter<Iterator>::Item` | `LaChildIterItem` |
| `ChildIter<Iterator>::next` | `la_child_iter_iterator_next` |
| `ChildList<FromIterator>::from_iter` | `la_child_list_from_iterator_from_iter` |
| `ChildList<From Vec>::from` | `la_child_list_from_vec` |
| `ChildList::with_hint` | `la_child_list_with_hint` |
| `ChildList::len` | `la_child_list_len` |
| `ChildList::is_empty` | `la_child_list_is_empty` |
| `ChildList::get` | `la_child_list_get` |
| `ChildList::iter` | `la_child_list_iter` |
| `ChildList::chunk_ptr_eq` | `la_child_list_chunk_ptr_eq` |
| `ChildList::replace` | `la_child_list_replace` |
| `ChildList::shift_y_from` | `la_child_list_shift_y_from` |
| `ChildList::push` | `la_child_list_push` |
| `ChildList::push_retained` | `la_child_list_push_retained` |
| `ChildList<Extend>::extend` | `la_child_list_extend` |
| `ChildList<Index>::Output` | `LaChildListOutput` |
| `ChildList<Index>::index` | `la_child_list_index` |
| `ChildList<IndexMut>::index_mut` | `la_child_list_index_mut` |
| `ChildList::clone_prefix` | `la_child_list_clone_prefix` |

### src/lanes.rs · lists

| Rust item and public members | K interface |
|---|---|
| `LANE_CHECKPOINT_STRIDE` | `LA_LANE_CHECKPOINT_STRIDE` |
| `LANE_CHUNK_SIZE` | `LA_LANE_CHUNK_SIZE` |
| `LaneItemRecord { start_lane, span, stack_start, outer_stack }` | `LaLaneItemRecord` |
| `LaneItemList` | `LaLaneItemList` |
| `LaneItemList::with_capacity` | `la_lane_item_list_with_capacity` |
| `LaneItemList::len` | `la_lane_item_list_len` |
| `LaneItemList::is_empty` | `la_lane_item_list_is_empty` |
| `LaneItemList::get` | `la_lane_item_list_get` |
| `LaneItemList::push` | `la_lane_item_list_push` |
| `LaneItemList::set` | `la_lane_item_list_set` |
| `LaneItemList::truncate` | `la_lane_item_list_truncate` |
| `LaneCheckpoint { item_idx, cursor, running_pos, has_item }` | `LaLaneCheckpoint` |
| `LanesRecord { fragment, space, run_serial, grid_axis, track_starts, track_sizes, equal_tracks, grid_gap, stack_gap, tolerance, tolerance_infinite, content_start, padding, border, justify_items, align_items, checkpoints, overflow_contained, tail_cursor, tail_running_pos, tail_has_item, items }` | `LaLanesRecord` |
| `FragmentArena::lanes_record` | `la_fragment_arena_lanes_record` |
| `FragmentArena::set_lanes_record` | `la_fragment_arena_set_lanes_record` |

### src/style.rs · tree

| Rust item and public members | K interface |
|---|---|
| `AlignContent { Normal, Stretch, Start, End, FlexStart, FlexEnd, Center, SpaceBetween, SpaceAround, SpaceEvenly, Baseline, LastBaseline }` | `u32 LA_ALIGN_CONTENT_…` |
| `AlignItems { Normal, Stretch, Start, End, FlexStart, FlexEnd, Center, Baseline, LastBaseline }` | `u32 LA_ALIGN_ITEMS_…` |
| `AlignSelf { Auto, Normal, Stretch, Start, End, FlexStart, FlexEnd, Center, Baseline, LastBaseline }` | `u32 LA_ALIGN_SELF_…` |
| `BoxSizing { ContentBox, BorderBox }` | `u32 LA_BOX_SIZING_…` |
| `ClearSide { None, Left, Right, Both, InlineStart, InlineEnd }` | `u32 LA_CLEAR_SIDE_…` |
| `Display { Inline, None, Block, FlowRoot, InlineBlock, Flex, InlineFlex, Grid, InlineGrid, GridLanes, InlineGridLanes, Table, TableRow, TableCell, Contents }` | `u32 LA_DISPLAY_…` |
| `FlexDirection { Row, RowReverse, Column, ColumnReverse }` | `u32 LA_FLEX_DIRECTION_…` |
| `FlexWrap { Nowrap, Wrap, WrapReverse }` | `u32 LA_FLEX_WRAP_…` |
| `FloatSide { None, Left, Right, InlineStart, InlineEnd }` | `u32 LA_FLOAT_SIDE_…` |
| `JustifyContent { Normal, FlexStart, FlexEnd, Start, End, Center, SpaceBetween, SpaceAround, SpaceEvenly, Stretch }` | `u32 LA_JUSTIFY_CONTENT_…` |
| `LineBreak { Auto, Loose, Normal, Strict, Anywhere }` | `u32 LA_LINE_BREAK_…` |
| `Overflow { Visible, Hidden, Clip, Scroll, Auto }` | `u32 LA_OVERFLOW_…` |
| `OverflowWrap { Normal, BreakWord, Anywhere }` | `u32 LA_OVERFLOW_WRAP_…` |
| `Position { Static, Relative, Absolute, Fixed, Sticky }` | `u32 LA_POSITION_…` |
| `TextAlign { Start, End, Left, Right, Center, Justify }` | `u32 LA_TEXT_ALIGN_…` |
| `TextWrap { Wrap, Nowrap, Balance }` | `u32 LA_TEXT_WRAP_…` |
| `UnicodeBidi { Normal, Embed, Isolate, BidiOverride, IsolateOverride, Plaintext }` | `u32 LA_UNICODE_BIDI_…` |
| `WhiteSpace { Normal, Nowrap, Pre, PreWrap, PreLine, BreakSpaces }` | `u32 LA_WHITE_SPACE_…` |
| `WordBreak { Normal, BreakAll, KeepAll, BreakWord }` | `u32 LA_WORD_BREAK_…` |
| `Display::is_grid_lanes` | `la_display_is_grid_lanes` |
| `Display::is_grid_like` | `la_display_is_grid_like` |
| `CalcId { 0 }` | `u32` |
| `LengthValue { Auto, Px, Percent, AuthoredPercent, Calc, Keyword }` | `LaLengthValue with LA_LENGTH_VALUE_…` |
| `LengthValue::is_percentage` | `la_length_value_is_percentage` |
| `LengthValue::is_zero_px` | `la_length_value_is_zero_px` |
| `LengthValue::is_nonneg_finite_px` | `la_length_value_is_nonneg_finite_px` |
| `LengthValue::is_non_basis` | `la_length_value_is_non_basis` |
| `LengthValue::is_intrinsic_keyword` | `la_length_value_is_intrinsic_keyword` |
| `LengthValue::intrinsic_keyword` | `la_length_value_intrinsic_keyword` |
| `LengthValue::is_stretch` | `la_length_value_is_stretch` |
| `LengthValue::is_auto_or_intrinsic` | `la_length_value_is_auto_or_intrinsic` |
| `LengthValue::reads_basis` | `la_length_value_reads_basis` |
| `LengthValue::is_percentage_in` | `la_length_value_is_percentage_in` |
| `VerticalAlign { Baseline, Sub, Super, Top, TextTop, Middle, Bottom, TextBottom, Length }` | `LaVerticalAlign with LA_VERTICAL_ALIGN_…` |
| `CalcExpression { px, fraction, percent }` | `LaCalcExpression` |
| `CalcExpression::at` | `la_calc_expression_at` |
| `CalcExpression::reads_basis` | `la_calc_expression_reads_basis` |
| `CalcTable` | `LaCalcTable` |
| `CalcTable::insert` | `la_calc_table_insert` |
| `CalcTable::get` | `la_calc_table_get` |
| `CalcTable::resolve` | `la_calc_table_resolve` |
| `GridTrackSize { Auto, MinContent, MaxContent, Length, Fr, MinMax, FitContent, MinLength }` | `LaGridTrackSize with LA_GRID_TRACK_SIZE_…` |
| `GridStyle { columns, rows }` | `LaGridStyle` |
| `GridFlowAxis { Row, Column }` | `u32 LA_GRID_FLOW_AXIS_…` |
| `GridPacking { Sparse, Dense }` | `u32 LA_GRID_PACKING_…` |
| `GridAutoFlow { axis, packing }` | `LaGridAutoFlow` |
| `GridLine { Auto, Line, Span }` | `LaGridLine with LA_GRID_LINE_…` |
| `GridAlignment { Standard, Safe, SelfStart, SelfEnd, Left, Right }` | `LaGridAlignment with LA_GRID_ALIGNMENT_…` |
| `GridAlignment<Default>::default` | `la_grid_alignment_default` |
| `GridFlowTolerance { Normal, Length, Infinite }` | `LaGridFlowTolerance with LA_GRID_FLOW_TOLERANCE_…` |
| `GridContainerStyle { auto_flow, auto_tracks, auto_repeat, justify_items, align_items, flow_tolerance, track_limit }` | `LaGridContainerStyle` |
| `GridAutoRepeat { at, tracks, fit }` | `LaGridAutoRepeat` |
| `GridItemStyle { placement, justify_self, align_self }` | `LaGridItemStyle` |
| `IntrinsicSizeKeyword { MinContent, MaxContent, FitContent }` | `u32 LA_INTRINSIC_SIZE_KEYWORD_…` |
| `FlexItemKeywords` | `LaFlexItemKeywords` |
| `FlexItemKeywords::preferred` | `la_flex_item_keywords_preferred` |
| `FlexItemKeywords::set_preferred` | `la_flex_item_keywords_set_preferred` |
| `FlexItemKeywords::basis` | `la_flex_item_keywords_basis` |
| `FlexItemKeywords::set_basis` | `la_flex_item_keywords_set_basis` |
| `FlexOutset { by, fixed }` | `LaFlexOutset` |
| `BoxStyle { display, writing, box_sizing, leaf_sizing, position, hypothetical_inline, size, min_size, max_size, margin, trimmed_margins, padding, border, inset, float, clear, overflow, scrollbar_gutter, flex_direction, flex_wrap, flex_grow, flex_shrink, flex_basis, flex_outset, flex_item_keywords, justify_content, align_items, align_self, align_content, gap, columns, order, aspect_ratio, aspect_ratio_content_box, grid, grid_container, grid_item, absolute_clearance, inset_credit, resolved_deps }` | `LaBoxStyle` |
| `BoxStyle<Default>::default` | `la_box_style_default` |
| `ColumnFill { Auto, Balance }` | `u32 LA_COLUMN_FILL_…` |
| `ColumnStyle { count, width, gap, fill, spans_all, avoid_inside, breaks, clone_decorations }` | `LaColumnStyle` |
| `ColumnStyle::INITIAL` | `LA_COLUMN_STYLE_INITIAL` |
| `ColumnStyle<Default>::default` | `la_column_style_default` |
| `BoxStyle::column_style` | `la_box_style_column_style` |
| `BoxStyle::column_style_mut` | `la_box_style_column_style_mut` |
| `BoxStyle::establishes_columns` | `la_box_style_establishes_columns` |
| `BoxStyle::ratio_box_sizing` | `la_box_style_ratio_box_sizing` |
| `BoxStyle::dependencies` | `la_box_style_dependencies` |
| `FontStyle { font, size, weight, features }` | `LaFontStyle` |
| `FontStyle<Default>::default` | `la_font_style_default` |
| `TextStyle { font, lang, white_space, line_break, word_break, overflow_wrap, text_wrap, text_align, vertical_align, unicode_bidi, letter_spacing, word_spacing, line_height, properties, orphans, widows }` | `LaTextStyle` |
| `LineCount { 0 }` | `nonzero u8` |
| `LineCount<Default>::default` | `la_line_count_default` |
| `NodeInfo { style, children, deps, hints, epoch, style_epoch, has_text, has_leaf }` | `LaNodeInfo` |
| `LayoutTree` | `LaLayoutTree dispatch` |
| `LayoutTree::retire_slot` | `la_layout_tree_retire_slot` |
| `LayoutTree::has_unread_keywords` | `la_layout_tree_has_unread_keywords` |
| `LayoutTree::contains` | `la_layout_tree_contains` |
| `LayoutTree::check_subtree` | `la_layout_tree_check_subtree` |
| `LayoutTree::has_leaf_storage` | `la_layout_tree_has_leaf_storage` |
| `LayoutTree::leaf_source` | `la_layout_tree_leaf_source` |
| `LayoutTree::mutations` | `la_layout_tree_mutations` |
| `LayoutTree::children` | `la_layout_tree_children` |
| `LayoutTree::parent` | `la_layout_tree_parent` |
| `LayoutTree::style` | `la_layout_tree_style` |
| `LayoutTree::has_measured_leaf` | `la_layout_tree_has_measured_leaf` |
| `LayoutTree::text_style` | `la_layout_tree_text_style` |
| `LayoutTree::text` | `la_layout_tree_text` |
| `LayoutTree::text_source` | `la_layout_tree_text_source` |
| `LayoutTree::paragraph_limit` | `la_layout_tree_paragraph_limit` |
| `LayoutTree::epoch` | `la_layout_tree_epoch` |
| `LayoutTree::style_epoch` | `la_layout_tree_style_epoch` |
| `LayoutTree::natural_gen` | `la_layout_tree_natural_gen` |
| `LayoutTree::deps` | `la_layout_tree_deps` |
| `LayoutTree::hints` | `la_layout_tree_hints` |
| `LayoutTree::calc_table` | `la_layout_tree_calc_table` |
| `LayoutTree::node_info` | `la_layout_tree_node_info` |
| `TextVersion { 0 }` | `LaTextVersion` |
| `TextSourceId` | `LaTextSourceId` |
| `TextSourceId<PartialEq>::eq` | `la_text_source_id_partial_eq` |
| `rendered_text` | `la_rendered_text` |
| `TextScan` | `LaTextScan` |
| `TextScan::step` | `la_text_scan_step` |
| `SimpleTree { calc }` | `LaSimpleTree` |
| `SimpleTree::turn` | `la_simple_tree_turn` |
| `SimpleTree::begin_turn` | `la_simple_tree_begin_turn` |
| `SimpleTree::touch_local` | `la_simple_tree_touch_local` |
| `SimpleTree::set_epoch` | `la_simple_tree_set_epoch` |
| `SimpleTree::contains` | `la_simple_tree_contains` |
| `SimpleTree::touch` | `la_simple_tree_touch` |
| `SimpleTree::insert` | `la_simple_tree_insert` |
| `SimpleTree::set_style` | `la_simple_tree_set_style` |
| `SimpleTree::set_paragraph_limit` | `la_simple_tree_set_paragraph_limit` |
| `SimpleTree::set_text` | `la_simple_tree_set_text` |
| `SimpleTree::set_text_style` | `la_simple_tree_set_text_style` |
| `SimpleTree::reparent` | `la_simple_tree_reparent` |
| `SimpleTree::remove` | `la_simple_tree_remove` |

### src/style/tree.rs · tree

| Rust item and public members | K interface |
|---|---|
| `SimpleTree<LayoutTree>::retire_slot` | `la_simple_tree_layout_tree_retire_slot` |
| `SimpleTree<LayoutTree>::has_unread_keywords` | `la_simple_tree_layout_tree_has_unread_keywords` |
| `SimpleTree<LayoutTree>::contains` | `la_simple_tree_layout_tree_contains` |
| `SimpleTree<LayoutTree>::check_subtree` | `la_simple_tree_layout_tree_check_subtree` |
| `SimpleTree<LayoutTree>::has_leaf_storage` | `la_simple_tree_layout_tree_has_leaf_storage` |
| `SimpleTree<LayoutTree>::leaf_source` | `la_simple_tree_layout_tree_leaf_source` |
| `SimpleTree<LayoutTree>::mutations` | `la_simple_tree_layout_tree_mutations` |
| `SimpleTree<LayoutTree>::has_measured_leaf` | `la_simple_tree_layout_tree_has_measured_leaf` |
| `SimpleTree<LayoutTree>::children` | `la_simple_tree_layout_tree_children` |
| `SimpleTree<LayoutTree>::parent` | `la_simple_tree_layout_tree_parent` |
| `SimpleTree<LayoutTree>::style` | `la_simple_tree_layout_tree_style` |
| `SimpleTree<LayoutTree>::text_style` | `la_simple_tree_layout_tree_text_style` |
| `SimpleTree<LayoutTree>::paragraph_limit` | `la_simple_tree_layout_tree_paragraph_limit` |
| `SimpleTree<LayoutTree>::text` | `la_simple_tree_layout_tree_text` |
| `SimpleTree<LayoutTree>::text_source` | `la_simple_tree_layout_tree_text_source` |
| `SimpleTree<LayoutTree>::epoch` | `la_simple_tree_layout_tree_epoch` |
| `SimpleTree<LayoutTree>::style_epoch` | `la_simple_tree_layout_tree_style_epoch` |
| `SimpleTree<LayoutTree>::natural_gen` | `la_simple_tree_layout_tree_natural_gen` |
| `SimpleTree<LayoutTree>::deps` | `la_simple_tree_layout_tree_deps` |
| `SimpleTree<LayoutTree>::hints` | `la_simple_tree_layout_tree_hints` |
| `SimpleTree<LayoutTree>::calc_table` | `la_simple_tree_layout_tree_calc_table` |
| `SimpleTree<LayoutTree>::node_info` | `la_simple_tree_layout_tree_node_info` |

### src/style/children.rs · tree

| Rust item and public members | K interface |
|---|---|
| `BoxChildren` | `LaBoxChildren` |
| `BoxChildren::new` | `la_box_children_new` |
| `BoxChildren::measured` | `la_box_children_measured` |
| `BoxChildren::restarted` | `la_box_children_restarted` |
| `BoxChildren::has_raw_text` | `la_box_children_has_raw_text` |
| `BoxChildren::scan_text` | `la_box_children_scan_text` |
| `BoxChildren::step` | `la_box_children_step` |

### src/style/admission.rs · tree

| Rust item and public members | K interface |
|---|---|
| `BoxStyle::layout_refusal` | `la_box_style_layout_refusal` |

### src/style/order.rs · tree

| Rust item and public members | K interface |
|---|---|
| `SimpleTree::child_index` | `la_simple_tree_child_index` |

### src/style/state.rs · tree

| Rust item and public members | K interface |
|---|---|
| `SimpleTree::state_text` | `la_simple_tree_state_text` |

### src/style/undo.rs · tree

| Rust item and public members | K interface |
|---|---|
| `SimpleTree::insert_local` | `la_simple_tree_insert_local` |
| `SimpleTree::set_style_local` | `la_simple_tree_set_style_local` |
| `SimpleTree::set_text_style_local` | `la_simple_tree_set_text_style_local` |
| `SimpleTree::set_paragraph_limit_local` | `la_simple_tree_set_paragraph_limit_local` |
| `SimpleTree::set_text_local` | `la_simple_tree_set_text_local` |
| `SimpleTree::reparent_local` | `la_simple_tree_reparent_local` |
| `SimpleTree::remove_one_local` | `la_simple_tree_remove_one_local` |

### src/job_tree.rs · tree

| Rust item and public members | K interface |
|---|---|
| `TreeMutations` | `LaTreeMutations dispatch` |
| `TreeMutations::removed_nodes` | `la_tree_mutations_removed_nodes` |
| `TreeMutations::begin_turn` | `la_tree_mutations_begin_turn` |
| `TreeMutations::turn` | `la_tree_mutations_turn` |
| `TreeMutations::touch_local` | `la_tree_mutations_touch_local` |
| `SimpleTree<TreeMutations>::removed_nodes` | `la_simple_tree_tree_mutations_removed_nodes` |
| `SimpleTree<TreeMutations>::begin_turn` | `la_simple_tree_tree_mutations_begin_turn` |
| `SimpleTree<TreeMutations>::turn` | `la_simple_tree_tree_mutations_turn` |
| `SimpleTree<TreeMutations>::touch_local` | `la_simple_tree_tree_mutations_touch_local` |

### src/fragment.rs · graph

| Rust item and public members | K interface |
|---|---|
| `Fragment { node, index, key, size, children, lines, overflow, scroll, baselines, padding, border, bfc_block_offset, self_collapsing, end_margin_strut, exclusions_out, break_token, out_of_flow, proof, provisional }` | `LaFragment` |
| `Fragment::overflow_for_parent` | `la_fragment_overflow_for_parent` |
| `IntrinsicInput { writing, epoch, env, percent_basis, definite_block, ignore_preferred_inline_size, ignore_inline_bounds }` | `LaIntrinsicInput` |
| `IntrinsicInput::normalize_for` | `la_intrinsic_input_normalize_for` |
| `MinMaxSizes { min_content, max_content }` | `LaMinMaxSizes` |
| `NO_LEAF_UNIT` | `LA_NO_LEAF_UNIT` |
| `LeafMemo { epoch, env, min_w, max_w, nat_h, nat_baseline, nat_block_cap, last_w, last_h, last_baseline, last_block_cap }` | `LaLeafMemo` |
| `LeafMemo::empty` | `la_leaf_memo_empty` |
| `ColumnRecord { node, content, column_width, block_size, columns }` | `LaColumnRecord` |
| `RecordedColumn { pieces, next, start, reach }` | `LaRecordedColumn` |
| `FragmentArena` | `LaFragmentArena` |
| `FragmentArena<Default>::default` | `la_fragment_arena_default` |
| `FragmentArena::insert` | `la_fragment_arena_insert` |
| `FragmentArena::insert_in_space` | `la_fragment_arena_insert_in_space` |
| `FragmentArena::insert_leaf_in_space` | `la_fragment_arena_insert_leaf_in_space` |
| `FragmentArena::get` | `la_fragment_arena_get` |
| `FragmentArena::with` | `la_fragment_arena_with` |
| `FragmentArena::prev_child_at` | `la_fragment_arena_prev_child_at` |
| `FragmentArena::reuse_child_if_matches` | `la_fragment_arena_reuse_child_if_matches` |
| `FragmentArena::fragment_count` | `la_fragment_arena_fragment_count` |
| `FragmentArena::contains` | `la_fragment_arena_contains` |
| `FragmentArena::retain` | `la_fragment_arena_retain` |
| `FragmentArena::release` | `la_fragment_arena_release` |
| `FragmentArena::retire_values` | `la_fragment_arena_retire_values` |
| `FragmentArena::retire_list` | `la_fragment_arena_retire_list` |
| `FragmentArena::release_queue` | `la_fragment_arena_release_queue` |
| `FragmentArena::intern_space` | `la_fragment_arena_intern_space` |
| `FragmentArena::intern_space_for` | `la_fragment_arena_intern_space_for` |
| `FragmentArena::space` | `la_fragment_arena_space` |
| `FragmentArena::release_space` | `la_fragment_arena_release_space` |
| `FragmentArena::intern_exclusions` | `la_fragment_arena_intern_exclusions` |
| `FragmentArena::exclusions` | `la_fragment_arena_exclusions` |
| `FragmentArena::release_exclusions` | `la_fragment_arena_release_exclusions` |
| `FragmentArena::poll_lines` | `la_fragment_arena_poll_lines` |
| `FragmentArena::lines` | `la_fragment_arena_lines` |
| `FragmentArena::with_lines` | `la_fragment_arena_with_lines` |
| `FragmentArena::release_lines` | `la_fragment_arena_release_lines` |
| `FragmentArena::intern_break` | `la_fragment_arena_intern_break` |
| `FragmentArena::column_record` | `la_fragment_arena_column_record` |
| `FragmentArena::set_column_record` | `la_fragment_arena_set_column_record` |
| `FragmentArena::natural_flag` | `la_fragment_arena_natural_flag` |
| `FragmentArena::set_natural_flag` | `la_fragment_arena_set_natural_flag` |
| `RELEASE_PER_CHARGE` | `LA_RELEASE_PER_CHARGE` |
| `ReleaseQueue` | `LaReleaseQueue` |
| `ReleaseQueue::is_empty` | `la_release_queue_is_empty` |
| `ReleaseQueue::drain` | `la_release_queue_drain` |
| `CacheKind { Layout, Measure }` | `u32 LA_CACHE_KIND_…` |
| `NodeCache` | `LaNodeCache` |
| `NodeCache::new` | `la_node_cache_new` |
| `NodeCache::store` | `la_node_cache_store` |
| `NodeCache::lookup` | `la_node_cache_lookup` |
| `NodeCache::store_intrinsic` | `la_node_cache_store_intrinsic` |
| `NodeCache::intrinsic` | `la_node_cache_intrinsic` |
| `NodeCache<Drop>::drop` | `la_node_cache_drop` |

### src/canonical.rs · scene

| Rust item and public members | K interface |
|---|---|
| `CanonicalTree { root, fragments, spaces, exclusions, lines, breaks }` | `LaCanonicalTree` |
| `canonicalize_fragment_tree` | `la_canonicalize_fragment_tree` |

### src/canonical_bytes.rs · scene

| Rust item and public members | K interface |
|---|---|
| `LineRecord::encode_into` | `la_line_record_encode_into` |
| `CanonicalTree::to_bytes` | `la_canonical_tree_to_bytes` |
| `LayoutReceipt::to_bytes` | `la_layout_receipt_to_bytes` |

### src/receipt.rs · scene

| Rust item and public members | K interface |
|---|---|
| `SceneKey` | `LaSceneKey` |
| `Geometry { size, overflow, scroll, padding, border, lines, baselines }` | `LaGeometry` |
| `Geometry<From ref_Fragment>::from` | `la_geometry_from_ref_fragment` |
| `Placement { parent, offset, ordinal }` | `LaPlacement` |
| `SceneRecord { geometry, placement }` | `LaSceneRecord` |
| `ReceiptOp { Insert, Update, Replace, Remove, Reorder }` | `LaReceiptOp.Insert / .Update / .Replace / .Remove / .Reorder` |
| `LayoutReceipt { base_root, new_root, ops }` | `LaLayoutReceipt` |
| `LayoutJob::published_child` | `la_layout_job_published_child` |
| `ReceiptDiffJob` | `LaReceiptDiffJob` |
| `ReceiptDiffJob::new` | `la_receipt_diff_job_new` |
| `ReceiptDiffJob::step` | `la_receipt_diff_job_step` |
| `ReceiptDiffJob<Drop>::drop` | `la_receipt_diff_job_drop` |
| `SceneModel { root, records }` | `LaSceneModel` |
| `SnapshotRequired` | `LaSnapshotRequired` |
| `apply_receipt` | `la_apply_receipt` |
| `fresh_walk` | `la_fresh_walk` |

### src/interim.rs · scene

| Rust item and public members | K interface |
|---|---|
| `ConstraintSpace::root` | `la_constraint_space_root` |
| `PublishedBox { fragment, origin, parent }` | `LaPublishedBox` |
| `InterimJob` | `LaInterimJob` |
| `InterimJob::new` | `la_interim_job_new` |
| `InterimJob::step` | `la_interim_job_step` |
| `InterimJob::cancel` | `la_interim_job_cancel` |
| `InterimJob<Drop>::drop` | `la_interim_job_drop` |
| `absolute_boxes` | `la_absolute_boxes` |
| `InterimJob<Job>::step` | `la_interim_job_job_step` |
| `InterimJob<Job>::deliver_shaping` | `la_interim_job_job_deliver_shaping` |
| `InterimJob<Job>::cancel` | `la_interim_job_job_cancel` |

### src/scroll.rs · views

| Rust item and public members | K interface |
|---|---|
| `Overflow::computed_pair` | `la_overflow_computed_pair` |
| `Overflow::is_scrollable` | `la_overflow_is_scrollable` |
| `BoxSizing::border_size` | `la_box_sizing_border_size` |
| `BoxStyle::is_scroll_container` | `la_box_style_is_scroll_container` |
| `BoxStyle::padding_edge_inset` | `la_box_style_padding_edge_inset` |
| `BoxStyle::gutter_extent` | `la_box_style_gutter_extent` |
| `BoxStyle::specified_border_size` | `la_box_style_specified_border_size` |
| `BoxStyle::transfer_sized` | `la_box_style_transfer_sized` |
| `BoxStyle::scrollport` | `la_box_style_scrollport` |
| `ScrollGeometry { port, overflow }` | `LaScrollGeometry` |
| `ScrollGeometry::border_overflow` | `la_scroll_geometry_border_overflow` |
| `ScrollContent` | `LaScrollContent` |
| `ScrollContent<Default>::default` | `la_scroll_content_default` |
| `has_scrollable_area` | `la_has_scrollable_area` |
| `ScrollContent::visits` | `la_scroll_content_visits` |
| `ScrollContent::border_overflow` | `la_scroll_content_border_overflow` |
| `ScrollContent::include` | `la_scroll_content_include` |
| `ScrollContent::include_in_flow` | `la_scroll_content_include_in_flow` |
| `ScrollContent::include_positioned` | `la_scroll_content_include_positioned` |
| `ScrollContent::include_flow` | `la_scroll_content_include_flow` |
| `ScrollContent::include_block_flow_end` | `la_scroll_content_include_block_flow_end` |
| `ScrollContent::shift_block` | `la_scroll_content_shift_block` |
| `ScrollContent::finish` | `la_scroll_content_finish` |

### src/paint.rs · views

| Rust item and public members | K interface |
|---|---|
| `PaintStyle { z_index, isolates }` | `LaPaintStyle` |
| `PaintFragment { node, index, bounds, visible_bounds }` | `LaPaintFragment` |
| `LayoutJob::paint_order` | `la_layout_job_paint_order` |

### src/sticky.rs · views

| Rust item and public members | K interface |
|---|---|
| `StickyConstraint { root, epoch, scroller, natural, limits, port, insets, writing }` | `LaStickyConstraint` |
| `StickyConstraint::offset` | `la_sticky_constraint_offset` |
| `LayoutJob::sticky_constraints` | `la_layout_job_sticky_constraints` |

### src/leaf.rs · leaf

| Rust item and public members | K interface |
|---|---|
| `LeafSizing { Intrinsic, Block, BlockText, Replaced, Button }` | `LaLeafSizing with LA_LEAF_SIZING_…` |
| `LeafSizing::is_replaced` | `la_leaf_sizing_is_replaced` |
| `LeafFailure { Unavailable, InvalidReply, HasChildren }` | `u32 LA_LEAF_FAILURE_…` |
| `LeafMetrics { size, has_natural_size, contributions, ratio, baseline }` | `LaLeafMetrics` |
| `MeasureLeaf` | `LaMeasureLeaf dispatch` |
| `MeasureLeaf::natural_block_is_final` | `la_measure_leaf_natural_block_is_final` |
| `MeasureLeaf::measure` | `la_measure_leaf_measure` |
| `LeafMetrics::fixed` | `la_leaf_metrics_fixed` |
| `LeafMetrics<MeasureLeaf>::measure` | `la_leaf_metrics_measure_leaf_measure` |
| `LeafSuperseded` | `LaLeafSuperseded` |
| `SimpleTree::set_measured_leaf` | `la_simple_tree_set_measured_leaf` |
| `SimpleTree::replace_measured_leaf_local` | `la_simple_tree_replace_measured_leaf_local` |
| `SimpleTree::measured_leaf` | `la_simple_tree_measured_leaf` |
| `measure_leaf_cached` | `la_measure_leaf_cached` |

### src/incremental/children.rs · observe

| Rust item and public members | K interface |
|---|---|
| `ChildResume { tree, arena, node, children, first, end }` | `LaChildResume` |
| `CompletedChildren` | `LaCompletedChildren` |
| `CompletedChildren::keep` | `la_completed_children_keep` |
| `ChildAnswers` | `LaChildAnswers` |
| `StepContext::previous_child` | `la_step_context_previous_child` |
| `SavedChildren` | `LaSavedChildren` |
| `SavedChildren::placements` | `la_saved_children_placements` |

### src/incremental/state.rs · observe

| Rust item and public members | K interface |
|---|---|
| `LayoutJob::state_text` | `la_layout_job_state_text` |

### src/incremental/state/compare.rs · observe

| Rust item and public members | K interface |
|---|---|
| `LayoutJob::accepted_child_layout` | `la_layout_job_accepted_child_layout` |
| `LayoutJob::compare_observations` | `la_layout_job_compare_observations` |

### src/job.rs · jobs

| Rust item and public members | K interface |
|---|---|
| `LayoutCheckpoints` | `LaLayoutCheckpoints` |
| `LayoutCheckpoints::poll` | `la_layout_checkpoints_poll` |
| `LayoutCheckpoints::charge` | `la_layout_checkpoints_charge` |
| `Budget { remaining, spent, flex_paths, layout_work }` | `LaBudget` |
| `Budget::new` | `la_budget_new` |
| `Budget::charge` | `la_budget_charge` |
| `FlexPathCounts { node, stack, general }` | `LaFlexPathCounts` |
| `LayoutWork { line_boxes, inline_pieces, grid_ratio_items, grid_limit_tracks, flex_items, flex_baseline_items, child_questions, cyclic_leaf_maxima, cyclic_leaf_preferred, aligned_block_records, scroll_rectangles, exclusion_visits, column_answers, column_placements, column_overflow_tracks, column_static_probes, column_static_anchors, column_position_probes, column_position_pieces, column_retained, positioned_place_reads }` | `LaLayoutWork` |
| `AcceptedLayout { root, receipt }` | `LaAcceptedLayout` |
| `Poll { Yielded, NeedsShaping, Done, Refused }` | `LaPoll.Yielded / .NeedsShaping / .Done / .Refused` |
| `QuestionKind { Layout, Measure, Intrinsic }` | `LaQuestionKind.Layout / .Measure / .Intrinsic` |
| `FrameAnswer { Layout, Intrinsic }` | `LaFrameAnswer.Layout / .Intrinsic` |
| `LayoutRefusal { UnlinkedSolver, UnsupportedSpace, UnsupportedFragmentation, Busy, UnknownNode, UnsupportedWritingMode, MisplacedFlexItemKeywords, GridTrackLimit, InvalidLength, Leaf }` | `LaLayoutRefusal.UnlinkedSolver / .UnsupportedSpace / .UnsupportedFragmentation / .Busy / .UnknownNode / .UnsupportedWritingMode / .MisplacedFlexItemKeywords / .GridTrackLimit / .InvalidLength / .Leaf` |
| `Solver { Block, Flex, Grid, Table, Sticky, Columns, Shapes, Balance }` | `u32 LA_SOLVER_…` |
| `Question { solver, node, kind }` | `LaQuestion` |
| `SolverFactory` | `LaSolverFactory` |
| `SolverRegistry { block, flex, grid, table, sticky, columns, shapes, balance }` | `LaSolverRegistry` |
| `SolverRegistry::new` | `la_solver_registry_new` |
| `SolverRegistry::with_configured_factory` | `la_solver_registry_with_configured_factory` |
| `SolverRegistry::register_measured_leaves` | `la_solver_registry_register_measured_leaves` |
| `SolverRegistry::factory` | `la_solver_registry_factory` |
| `LayoutRefusal<From UnitDiagnostic>::from` | `la_layout_refusal_from_unit_diagnostic` |
| `FrameStep<From UnitDiagnostic>::from` | `la_frame_step_from_unit_diagnostic` |
| `SolverFrame` | `LaSolverFrame dispatch` |
| `SolverFrame::finished_children` | `la_solver_frame_finished_children` |
| `SolverFrame::resume` | `la_solver_frame_resume` |
| `SolverFrame::prepare_for_pool` | `la_solver_frame_prepare_for_pool` |
| `SolverFrame::recycle` | `la_solver_frame_recycle` |
| `SolverFrame::try_answer_inline` | `la_solver_frame_try_answer_inline` |
| `SolverFrame::allows_cold_inline_dispatch` | `la_solver_frame_allows_cold_inline_dispatch` |
| `SolverFrame::try_answer_cold_inline` | `la_solver_frame_try_answer_cold_inline` |
| `SolverFrame::step` | `la_solver_frame_step` |
| `ShapeFailure { Unavailable, SessionClosed, InvalidReply }` | `u32 LA_SHAPE_FAILURE_…` |
| `ShapeResult` | `LaShapeResult` |
| `StepContext { prior, tree, arena, node, key, child, child_proof, provisional, shaping, inline_cache }` | `LaStepContext` |
| `FrameStep { Continue, Ask, Shape, Finish, Refuse }` | `LaFrameStep.Continue / .Ask / .Shape / .Finish / .Refuse` |
| `Stale` | `LaStale` |
| `WriteDisposition { Applied, Queued, ReadOnly }` | `u32 LA_WRITE_DISPOSITION_…` |
| `LayoutJob` | `LaLayoutJob` |
| `LayoutJob::arena` | `la_layout_job_arena` |
| `LayoutJob::tree` | `la_layout_job_tree` |
| `LayoutJob::accepted_root` | `la_layout_job_accepted_root` |
| `LayoutJob::consecutive_cancellations` | `la_layout_job_consecutive_cancellations` |
| `LayoutJob::start` | `la_layout_job_start` |
| `LayoutJob::cancel` | `la_layout_job_cancel` |
| `LayoutJob::write` | `la_layout_job_write` |
| `LayoutJob::queued_writes` | `la_layout_job_queued_writes` |
| `LayoutJob::drain_releases` | `la_layout_job_drain_releases` |
| `LayoutJob::step` | `la_layout_job_step` |
| `Job` | `LaJob dispatch` |
| `Job::step` | `la_job_step` |
| `Job::deliver_shaping` | `la_job_deliver_shaping` |
| `Job::cancel` | `la_job_cancel` |
| `ref_LayoutJob<Job>::step` | `la_ref_layout_job_job_step` |
| `ref_LayoutJob<Job>::deliver_shaping` | `la_ref_layout_job_job_deliver_shaping` |
| `ref_LayoutJob<Job>::cancel` | `la_ref_layout_job_job_cancel` |

### src/job/cold.rs · jobs

| Rust item and public members | K interface |
|---|---|
| `LayoutCheckpoints::run_to_completion` | `la_layout_checkpoints_run_to_completion` |
| `SolverRegistry::with_guarded_configured_factory` | `la_solver_registry_with_guarded_configured_factory` |
| `ColdObs { parent, parent_solver, parent_run, child, child_solver, child_run, fragment, space, ineligible, measure_unconstrained_block, intrinsic_sizes }` | `LaColdObs` |
| `ColdContext { leaf_memos, prev }` | `LaColdContext` |
| `ColdContext::bookmark_dirty` | `la_cold_context_bookmark_dirty` |
| `ColdContext::bookmark_overlays` | `la_cold_context_bookmark_overlays` |
| `ColdContext::patched_fragment` | `la_cold_context_patched_fragment` |
| `ColdContext::has_patched` | `la_cold_context_has_patched` |
| `ColdContext::recording_obs` | `la_cold_context_recording_obs` |
| `ColdContext::obs_mark` | `la_cold_context_obs_mark` |
| `ColdContext::truncate_obs` | `la_cold_context_truncate_obs` |
| `ColdContext::alloc_serial` | `la_cold_context_alloc_serial` |
| `ColdContext::set_last_serial` | `la_cold_context_set_last_serial` |
| `ColdContext::last_serial` | `la_cold_context_last_serial` |
| `ColdContext::record_obs` | `la_cold_context_record_obs` |
| `ColdContext::record_bookmark` | `la_cold_context_record_bookmark` |
| `ColdContext::prev_serial` | `la_cold_context_prev_serial` |
| `ColdContext::lookup_cached` | `la_cold_context_lookup_cached` |
| `ColdContext::is_declined` | `la_cold_context_is_declined` |
| `ColdContext::mark_declined` | `la_cold_context_mark_declined` |
| `ColdContext::mark_transient_decline` | `la_cold_context_mark_transient_decline` |
| `ColdContext::take_transient_decline` | `la_cold_context_take_transient_decline` |
| `ColdContext::has_builtin` | `la_cold_context_has_builtin` |
| `ColdContext::has_builtin_leaf` | `la_cold_context_has_builtin_leaf` |
| `ColdContext::try_answer` | `la_cold_context_try_answer` |

### src/job/shaping.rs · jobs

| Rust item and public members | K interface |
|---|---|
| `LayoutJob::set_shaper` | `la_layout_job_set_shaper` |
| `LayoutJob::with_lines` | `la_layout_job_with_lines` |
| `LayoutJob::deliver_shaping` | `la_layout_job_deliver_shaping` |

### src/retirement.rs · jobs

| Rust item and public members | K interface |
|---|---|
| `LayoutReleases` | `LaLayoutReleases` |
| `LayoutReleases<Default>::default` | `la_layout_releases_default` |
| `LayoutSession` | `LaLayoutSession` |
| `LiveJob` | `LaLiveJob` |
| `LayoutReleases::job` | `la_layout_releases_job` |
| `LayoutReleases::into_job` | `la_layout_releases_into_job` |
| `LayoutReleases::step` | `la_layout_releases_step` |
| `LayoutReleases<Drop>::drop` | `la_layout_releases_drop` |
| `LiveJob::releases` | `la_live_job_releases` |
| `LiveJob::retire` | `la_live_job_retire` |
| `LiveJob<Deref>::Target` | `LaLiveJobTarget` |
| `LiveJob<Deref>::deref` | `la_live_job_deref` |
| `LiveJob<DerefMut>::deref_mut` | `la_live_job_deref_mut` |
| `LiveJob<Drop>::drop` | `la_live_job_drop` |

### src/incremental.rs · txn

| Rust item and public members | K interface |
|---|---|
| `RevalidationResult { receipts, retired, full_roots, short_circuits, nodes_revalidated, spent, child_questions, measured_leaf_questions }` | `LaRevalidationResult` |
| `LayoutJob::intern_calc` | `la_layout_job_intern_calc` |
| `LayoutJob::intern_calc_value` | `la_layout_job_intern_calc_value` |
| `LayoutJob::begin_txn` | `la_layout_job_begin_txn` |
| `LayoutJob::txn_insert` | `la_layout_job_txn_insert` |
| `LayoutJob::txn_insert_shared` | `la_layout_job_txn_insert_shared` |
| `LayoutJob::txn_set_style` | `la_layout_job_txn_set_style` |
| `LayoutJob::txn_set_shared_style` | `la_layout_job_txn_set_shared_style` |
| `LayoutJob::txn_set_leaf` | `la_layout_job_txn_set_leaf` |
| `LayoutJob::txn_set_text_style` | `la_layout_job_txn_set_text_style` |
| `LayoutJob::txn_set_paragraph_limit` | `la_layout_job_txn_set_paragraph_limit` |
| `LayoutJob::txn_set_text` | `la_layout_job_txn_set_text` |
| `LayoutJob::txn_reparent` | `la_layout_job_txn_reparent` |
| `LayoutJob::txn_remove_begin` | `la_layout_job_txn_remove_begin` |
| `LayoutJob::txn_remove_step` | `la_layout_job_txn_remove_step` |
| `LayoutJob::mark_dirty` | `la_layout_job_mark_dirty` |
| `LayoutJob::accepted_fragment` | `la_layout_job_accepted_fragment` |

### src/incremental/revalidate.rs · txn

| Rust item and public members | K interface |
|---|---|
| `LayoutJob::txn_revalidate_roots` | `la_layout_job_txn_revalidate_roots` |

### src/incremental/rollback.rs · txn

| Rust item and public members | K interface |
|---|---|
| `LayoutJob::commit_txn` | `la_layout_job_commit_txn` |
| `LayoutJob::rollback_txn` | `la_layout_job_rollback_txn` |

## Reproduction

The root command checks each vendored base file against the numbered
directories under examples/exact3/base/snapshot. For a lane archive
it reads that directory in the lane checkout. Unknown copies and an
outdated lead table fail before compilation. Older published group
copies are reported for the owning writer. See LEAD-NOTES.md for
the outstanding text refreshes.


In a clean checkout use the pinned Laser and Lean binaries, Python 3,
Clang, llvm-ar, wasm-ld, Node, Bun and the Exact3 Rust toolchain including
wasm32-unknown-unknown. Set LASER, LASER_LEAN_CHECK, CARGO_TARGET_DIR,
LASER_CACHE_DIR and RUST_TREE to their absolute locations in the environment.
The shared environment also works alone. In that case the script uses
EXACT3_BASE, a fresh temporary build directory, a local cache and two
Cargo jobs. Cargo uses the preloaded registry in offline mode. The root sets LASER_WASM_CC to oracle/wasm-cc.sh. This passes
-mbulk-memory to the selected Clang so an overlapping copy in the jobs
group lowers to memory.copy. The joined Wasm needs bulk memory and the
check rejects any runtime imports. Before replay, Node instantiates
the linked module and checks both halves of lu_product on boundary
values and 65,536 seeded operand pairs. Run from this directory.

```bash
./check.sh
```

The aggregate writes shared public records to exchange.lsrk and the
private declarations and executable code to combined.lsrk. The
consumer imports the records it uses, including nested fields. See
[the module recipe](PLAN.md) for individual group builds. The core
adapter and independent group checks can still use their own single
source harnesses.

The tree provider binds and takes removed nodes. The journal in
tree/journal.lsrk moves child links and restores them on rewind.
The tree node wire transports the split transaction style once.
The joined replay runs six tree journal tests. They exercise rollback
with single-unit and full budgets, generation exhaustion and discard,
saved child rows, paged removal at the maximum slot index and the
transaction journal with three leaf states. The rollback and discard
cases call both la_tree_bind_removed and la_tree_take_removed from
tree/provider.lsrk through the production undo code.
Three more tree tests cover the [top frame](tree/windows.lsrk),
its spare words and anonymous styles. A nested walk can visit child
0xffffffff. Only the measured inline iterator treats that position
as its terminal marker. A push alone can write the second frame.
Only the independent consumer tests use the reference loops from
tree/undo.lsrk. The shared field journal keeps its published name
`fields.lsrk` in the same folder as the generated record module.

The module build includes [the live jobs consumers](jobs/CONSUMERS)
alongside [the jobs entry](jobs/SOURCES). The loader combines their
imports before emitting function bodies and stages the transitive
dependencies from shared/. Single-file callers of production("jobs")
continue to receive the original SOURCES manifest. The live join also
loads the text writers, the page and calculation clients, transaction
owners and [live transaction operations](txn/live/SOURCES). The 130
public records in exchange.lsrk serve both the entry and postings.

The [line reader](shared/line_holds.lsrk) pins the original records
for an independent cursor. Use la_line_view_share for another reader,
including after graph removal, and close each successful loan with
la_line_view_end. The [Rust probe](oracle/storage/line_views.rs)
compares both orders of sharing and graph release. The full check
regenerates its 12 rows, while the joined check replays the stored
rows. Unobserved Rust Rc clones still need the host view.

The [calculation reader](shared/paged_calcs.lsrk) accepts a frozen
table and a u32 CalcId. It requests rows by absolute u64 index and
copies at most 64 seven-word rows into caller storage. The
[stock replay](oracle/storage/calculations_tests.lsrk) resolves the
same min, max and clamp prefixes from a flat table and from one-row
pages crossing the u32 boundary. See [the group instructions](LEAD-NOTES.md)
for pinning and release. This interface covers reads only.

The full check runs the jobs suite unchanged, then tests
[the borrowed bookmark view](oracle/adapter/bookmark.py) on the generated
native binding. K owns the ordered index. The Rust return type stays
`Option<&BTreeSet<usize>>`. The conversion checks strict order before
building the borrowed view and discards it on insertion. To run these
probes separately, use `./jobs/check.sh build` then
`python3 -B oracle/adapter/bookmark.py` with the same CARGO_TARGET_DIR
and RUST_TREE pointing to the pinned workspace.

Use `./check.sh build` to verify and compile the joined K with Lean
for native64 and wasm32. It writes libcombined.a and combined.wasm
without running tests or invoking Rust. Use `./check.sh joined` to
also run the Wasm probes, shared consumer checks and the three-arm
replay with the checked-in stock inputs. Both commands record
groups_checked as false in combined.json. The replay flag distinguishes
the two modes. A successful run sets joined_passed after checking the
compiler pin. Only the full check can set passed. It checkpoints
the status after each group.
The full check also runs each landed group's check in GROUPS.tsv order
and tests the lead slice in isolation. The joined replay resolves all 1,024
host style inputs through la_lengths_host_root without supplied answers.
Another 1,320 stock cases include authored decimal percentages, linear
expressions, comparisons, invalid rows and sizing keywords. The adapter
joins core and lengths to exercise these together. The all-group replay
also checks the views inset against core, then uses the computed inset
for all 480 stock forwarding requests. [LEAD-NOTES.md](LEAD-NOTES.md)
describes the source manifest. Outputs go under CARGO_TARGET_DIR/layout-api.
The root writes evidence.json.
An audit build calls the same stock driver with one Rust binding
returning zero before entering K. Each omitted call must change the
result or trigger a Rust panic. The normal suites use unmodified
generated bindings. A failed group check keeps its exit code
and any fresh counts. The joined and full checks also run the scene
driver on combined.wasm. It compares all 123 canonical snapshots, 154
receipt diffs and 31 line encodings with the archived Rust vectors.
The full scene suite separately regenerates that archive.
The combined Wasm module runs the storage
boundary checks and replays all 1,914 rows of oracle/storage/typed.xz.
The first 1,620 use typed page and counter bindings. The last 294
use the fragment ownership map. The full gate regenerates these
rows from unmodified Rust Pages and HashMap and exercises
each seeded fault in a fresh Wasm build. The core run still executes after a successful joined
build. Check both `core_passed` and the overall `passed` result. The root
checks K_PIN or LASER_PIN against the current compiler and recorded pin. Standalone checkouts use the recorded pin in oracle/compiler-pin.
It inventories all 61 reference files, runs the stock suite, harvests fixture
calls on a copy, and regenerates the vectors against the unmodified package.
A separate observed build records the requested lengths and bases. The
private tree and metric calls carry their original answers. The test runner
checks every input word and output count against the stored corpus before K
replays it. Rerunning on a different Rust snapshot requires a new corpus.

The file oracle/vectors.xz contains consecutive little-endian records of 129
u32 words. Input occupies 64 words including the operation tag. One word
gives the output length. The 64 output words include a 0xdeadbeef tail.
Tags 1 and 12 exercise host measurement and style. Tags 2–5, 8–11 and 13
exercise types. Tag 6 charges three times on the same budget. Tag 7 uses
binary32 component bits. Tags 16 and 17 validate and construct leaf metrics. Tag 22 packs
keys and tag 23 resumes hash writes. The separate marks.xz corpus keeps
stateful operations in order. Each mark record carries five u32 words
for command, index, generation, result and count after the command. Each
table starts with a u32 operation count.

The digest in oracle/roots.sha256 covers the stock 149-word style records.
Words 0–90 describe the table mode, axes, extents and authored fields.
Words 91–125 hold five seven-word calculation rows. The last 23 words give
the top layer, diagnostic and edited fields or unchanged input on refusal.
The host receives no results from Rust during this replay. The projection
keeps the original authored payload for unchanged tags.

The separate maps.xz corpus starts each session with a u32 count. Each
command has eight u32 words for the operation, key identity, hash, input,
result tag, output, map size and set size. The observer retains the original
hashbrown lookup and hands each live key an owner-local identity. Absent
queries use zero. The stock generator replays those identities, assigns
sequential payloads and adds cases for equal hashes on distinct keys.
This checks the table protocol after the caller supplies hash and equality.
The adapter tests also use the original generic keys and values.
For consuming iteration K packs the remaining length above the last token.
la_map_pairs_next advances that state and returns zero after exhaustion.
For map equality la_map_equal checks the length and chooses the next key
to compare. Its caller reports the result of looking up that key and
comparing the typed value. Tags 15–17 test iteration, equality against a
changed clone and an unchanged clone. Pair digests ignore bucket order.

oracle/hash.rs links the unmodified Exact3 DefaultHasher and the native
K bindings. It compares a seeded stream of arbitrary bytes in one write
and in two writes with an empty continuation. Both Wasm builds consume
the stock outputs in hashes.bin. The generated inputs include invalid
UTF-8 and writes of length zero through 65,536 bytes.

The page corpus is regenerated by oracle/storage/session.rs. The checked
digest in pages.sha256 fixes all ten words per operation. They carry the
opcode, 128-bit key, input handle or release count, presence, output handle
or digest, callback count and resulting length. The reader runs every
operation on both targets and under ASan/UBSan. Pilot runs bounded sequences,
including runs of identical reads and empty pops encoded by count. Four
long histories restart from all preceding edits in original order. Only
prior immutable queries are omitted on restart. Evidence counts setup
operations separately. Owners 12, 14, 17 and 95 also run in consecutive three-arm
tests. Each verifies the entire directory and pool image used by the
next test. directory_with_continuations counts the union of those
tests and the bounded batches. directory_full adds a separate complete
three-arm replay for each long owner from an empty directory. It counts
a prefix once. Each such test has 200 million Pilot steps and requires
zero fuel exhaustion. The sanitizer uses up to 64 MiB of stack for the
largest fixed arrays. The harness raises the soft limit when possible
and restores it after each long test. See research.md
for the physical allocation and release differences.

The adapter uses extra tags for single-step calls. oracle/replay.py groups
consecutive affine rows losslessly for laser test. The native and Wasm
runners additionally check the untouched output tail.

oracle/run.py gives the join order. Its source function substitutes
[core/product.lsrk](core/product.lsrk) for lu_product in the unit
snapshot. This avoids an LLVM 22 call to __multi3 on Wasm. A digest
check prevents the substitution from silently replacing a newer
implementation. Lean counts for core include the joined unit code. Counts for layout also include the transport. Each executable mutation
must produce a different answer, trigger its expected trap or fail a private K test. The final
stage substitutes method bodies only in the scratch workspace. The original
tests and examples stay Rust. Five const functions become runtime calls in
that copy because the generated bindings use FFI. This adapter exercises
release behavior. It makes no claim about Rust const evaluation or debug
counters. The Flex Wasm fixture links a freestanding object built from
the compiler-generated C. Standalone K Wasm runs separately under Node.

The full gate runs the unmodified controls on every invocation. It keeps
successful core, typed storage, host, shared and session fault results in
`$CARGO_TARGET_DIR/layout-api/sweeps/`. Each record names the compiler
and Exact3 pins, host platform, source and fault hashes, and the inputs
read by that check. The session inputs include the focused entry and
every imported module, including transitive imports. The joined and
full checks reuse the shared fault results only for an identical
substitution program, witness names, imported modules and stock inputs.
The original shared consumer still runs on all targets. Only the map
reader uses maps.bin. The private K tests use no reader streams.

The gate checks the input hashes, fault names and result checksum
before reuse. A miss runs the corresponding sweep. A failed rerun
leaves no reusable result for that sweep. Evidence records which
results came from the cache. Use `LA_FORCE_SWEEPS=1 ./check.sh` for
a fresh run of these sweeps at freeze. Run
`python3 -B oracle/test_sweeps.py` to check cache invalidation.

Sweep changed K files or changed test inputs only. Keep the original
source, compiler pin, tests, replay scripts and joined dependency hashes
with the results. Run the fixed-vector check first and the full check
only on survivors. Use at most 40 faults and two jobs. For example,
the focused shared check assembles the actual producers and the tests
in the corresponding `_tests.lsrk` file.

```sh
export TMPDIR="$CARGO_TARGET_DIR/layout-api"
mkdir -p "$TMPDIR"
kmutate shared/grid_children.lsrk --root . --jobs 1 --max 40 --timeout 3600 \
  --fast './oracle/seam-sweep.sh grid_children' \
  --run './check.sh joined'
```

For a session source such as work.lsrk use
`--fast 'python3 -B oracle/audit.py session'`. This runs private work
cases and graph projections against the stock observation pairs.
For a core source use `--fast 'python3 -B oracle/audit.py typed'`
and `--run 'python3 -B oracle/audit.py'`. Set LA_FIXTURES to the
directory containing the four streams from the full check if it
differs from CARGO_TARGET_DIR/layout-api.

Run `./check.sh bench` for the one optional host workload. It prints raw
paired samples and writes CARGO_TARGET_DIR/layout-api/samples.csv.
The Rust driver also exports its original inputs and results after the
timed interval. The Wasm check reads the same record slice and compares
each row and the complete batch. See [research](research.md).

### Scaffolding excluded from coverage

| Files | Lines |
|---|---:|
| check.sh, oracle/wasm-cc.sh | 38 |
| oracle/*.rs excluding bench.rs | 1266 |
| oracle/*.py excluding bench.py | 2963 |
| oracle/*.lsrk and oracle/*.mjs excluding bench files | 2619 |
| oracle/adapter sources | 1758 |
| oracle/bench.rs, bench.py, bench.lsrk and bench.mjs | 218 |
| oracle/storage sources | 3266 |
| oracle/seam-sweep.sh | 183 |
| shared/*_tests.lsrk | 4157 |
| core/tests.lsrk | 638 |

Generated bindings, vectors and CSV samples are data or build outputs.
The 368 vendored unit lines belong to layout/unit. The temporary
product implementation belongs to the lead and carries no extra Rust credit. The 74 table
lines come from base snapshot 006. The adapter supplies the typed
payloads, generic hash and equality callbacks, storage backing,
transport and request dispatch. The suite also exercises Rust owners
outside this group. Group ledgers record standalone replay separately.
