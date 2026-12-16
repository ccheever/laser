## Child cursor and buffer layout

The tree child cursor uses a u32 slice with
two header words and three per frame. Use a five-word inline array for
measured walks. Keep a nine-word u64 text checkpoint only for raw walks.
A request returns 0 for done, 5 for own text or 6 for child lookup, and
writes the key and child ordinal. Step returns 1 for progress, 2 for
a child, 3 for anonymous text and 4 for a retry with more capacity.

For arbitrary borrowed LayoutTree lists use windows.lsrk. Store two
u64 words per frame, the packed key and absolute next position. Raw
frames start at 0xffffffffffffffff. Inline measured walks end at
0xffffffff. For nested walks 0xffffffff is a child position. Open one
frame into eight u32 words, perform request and step as above, and
apply the zero, one or two replacements from la_tree_frame_finish.
A request for an edge uses the frame's absolute position. The compact
word is relative to that single edge. Only a push writes the new key
and initial position in the two spare result words.

Join vendor/base/002/text.lsrk once if other groups later request the same
base validator. K stores edit state in m (header and rows) and h (word
allocator), both Slice[u64]. la_simple_tree_new initializes the pair.
Use at least 24 + 56 * slot_capacity words for m. Set m[11] to zero after
consuming crossed and m[7] to zero after draining removed. The caller
must preserve both prefixes until consumed. Pass local=true for the
Rust _local forms. Size the crossed loan for the old prefix plus twice
the current slot count. Prepare and freeze side tables in h first.

## Session protocol

Fields in job_tree.lsrk specify the exact header and row layout.
Caller loans preserve their contents when grown. The heap counts u64
words, starts at two words, and never moves a live immutable object.
Allocate grid forests in preorder, including both MinMax subtrees. Side
tables must stay immutable while installed or snapshotted. A call to
la_tree_share_style returns one hold. Pass it by borrow to insert_shared
or set_shared_style and release the original once with la_tree_drop.
The tree stores 205 words of style and eight words of dependencies.
A full heap returns absence, false or style change code 3. Retry after
growing the loan. The caller must discard an unpublished job after a trap.

Build expressions with la_calc_table_insert or the lengths program
builder on the same seven-word rows. Freeze the descriptor via
la_tree_import_calc before acquiring the first style. Retain the
original rows for la_calc_table_resolve. Querying the tree returns
the LaCalcTable descriptor. Heap dependency reads use a packed copy.

Check la_layout_tree_contains before borrowing a node. Read projections
expire at the next edit. A text span gives a heap word index and byte
length. Use la_tree_copy_text for a bounded copy. The session identity
must outlive outstanding scan checkpoints and cannot be recycled.

A successful snapshot owns the payloads until restore or discard.
For measured slots the transaction must also save the leaf table entry
before editing. Retry a leaf capacity request before changing tree state.
On rollback read the old contributions, restore the fields, put back
the leaf source and retire the displaced holds. Refresh the summaries
and advance the returned walk until idle. Undo reparent status 1 asks for a completed
detach walk before the second call. Status 2 refuses. Captured removal
orphans up to 64 children per call. Restore each batch before returning
the removed node. See the executable handoff in oracle/rollback.lsrk.

During retirement poll la_layout_tree_retire_request. Remove a source
when requested and consume the slot with la_layout_tree_retire_slot.
Once slots are gone, send LA_LEAF_RETIRE until the saved stack is empty.
Return drained=true at that point. All loans can then be released.

The combined build receives its text module from the text group.
Keep it ahead of tree and include it once in the join.

## Integrated test handoff

The standalone gate now uses the leaf undo loan on every edit and tests
a failed save followed by retry. It also joins the graph lifetime and
transaction journal services for a text edit and one-credit restore
during an interrupted scan. See oracle/limits.py for the source list.
The stock Rust suites still need the same session owner to service both
the high-level job writes and the rollback path. The current Rust adapter
lends typed views and provides Debug bytes for unsupported fields.
See BLOCKERS.md for the lifetime and formatting constraints.

## Session handoff

The remaining request is a job service that resolves a tree token in
the same active session for writes, snapshots, rollback and retirement.
A slot number alone aliases other sessions and reused keys. Preserve the
tree identity, slot generation and a held payload ID across suspension.
On capture, acquire the payloads and the leaf undo entry before returning
the log entry. On restore, supply the old contribution before exchanging the row,
return the leaf hold and drain the ancestor walk. On
commit or cancellation discard the saved payloads once. The integrated
job stores K tickets and keeps typed views until their last hold ends.
The observation service in observation.lsrk and the txn tree journal
both remain necessary for live job writes.

## Checked host sizes

The integrated adapter passes the original reparent index to K as
u64. Check every ancestor first, read the current parent, then call
la_tree_position_allowed before converting the destination. Use
la_tree_count_fits before converting a host count to a u32 slot or
length. la_tree_mutations_removed_nodes returns the full u64 length
of the subscribed journal. An append must compare that length to the
current loan before indexing it. The scratch report for this group
is layout-tree/evidence.json under CARGO_TARGET_DIR. For a combined
check the lead can still collect a fresh file in its disposable copy.

## Earlier audit follow-up

The existing vendor/base/002/text.lsrk path now contains the bytes of
snapshot 007. Keep it at that path for the leaf and graph consumers.
The root build at 57a646087 reported an old text group copy. The
merge at 8962c013c1 brought in the group's refresh. Both text files
match both 006 and 007.
The tree check validates its own text file, the parent table and the
lengths math files against BASE_SNAPSHOTS or the published snapshots
in a full checkout. The full parent join uses the text group's copy.

The packed row width stays at 56. The order adapter now lends one
ordinal and one permutation word per sibling. A new child adds one
entry. Physical slot numbers are translated back only for changed
ordinals. The bitmap loan stays separate. The heap retains the two
header words and keeps free blocks in address order for coalescing.

The parent journal service at 8962c013c1 now connects the transaction
insert, move and finish operations on K test trees. Keep the same
job and owner token while detaching and attaching. An outstanding
ancestor walk can persist after the insertion is undone. In a live
job the provider must evict the cache and measured leaf before undo,
and supply saved removal payloads until release. This still requires
the shared job service above.

## For the lead

The tree group imports shared/calculations.lsrk and paged_tree.lsrk
and includes calc_values.lsrk and paged_text.lsrk with the lengths and
scan code. Please include tree/calcs.lsrk and tree/pages.lsrk in the
module build. Keep tree/pages.lsrk in the joined body, distinct from
the shared/pages.lsrk sibling. The calculation row loan still has a
u32 word length, so it cannot address 2^32 expressions at seven words
each. A page request for a seven-word row and a walker spanning pages
are needed for that range. The fixed record slice has no dynamic take.
The adapter encodes the bounded input with la_calcs_encode and passes
the used prefix to la_calc_install.

StoredText uses the original allocation, a complete LaPagedText ticket
and K writes for all pages. The style heap keeps a separate small view
ID. A direct LaPagedText reference on LaStyleHold is still needed for
packed consumers of oversized text. The linked style snapshot retains
the full ticket separately. Paged allocation, reuse and withdrawal no
longer need a full slot loan. The remaining style.rs obstacle is a
provider for borrowed nested BoxStyle, TextStyle and grid spans through
change detection and ancestor updates. The linked Rust job still runs
high-level structural changes and materializes these views.

For the integrated job the provider imports shared/leaves.lsrk. Its
K stack owns member depth and returns the transfer or retire action to
the typed provider. The provider lends each saved source a slot at its
undo ordinal. Dynamic MeasureLeaf objects still require a Rust view.
The linked field record now retains the complete LaLeafSave, even for
absence, and checks rollback depth against the live provider. Change
both saved.style accesses in shared/node_journal.lsrk to
saved.fields.styles to match txn/owners/capture.lsrk. The group join
applies those two member path changes in scratch. The linked K owner
uses one row per boxed field record, tied to the job heap identity,
transaction number, undo ordinal and serial. To enforce order across
all records the outer transaction must lend a shared journal arena
and its current count. Rust currently pops that stack. Commit drains
the provider separately after dropping the field records.

For actions 14 and 15 the linked job now calls shared/style_debug.lsrk
for every field. The remaining callback cases need K Debug for grid,
grid_container, grid_item, non-intrinsic leaf sizing, flex outset,
columns, aspect ratio, shared text properties, vertical lengths,
authored percentages and arbitrary f32 values. Supply a context with
the actual nested spans and Rust-compatible shortest float formatting.
The group adds writing, layout sides, overflow, margins, dependency
counts and length arrays with whole floats, calc IDs and keywords.

### Published field and removal saves

The tree library imports LaFieldSave and LaRemovedSave from
shared/fields.lsrk. The parent comparison in oracle/seams.py extracts
the original child loops by name from tree/undo.lsrk. Keep those as
independent reference code. For a module build use journal.lsrk in
place of those two loops. Its rewind needs an editable heap loan for
la_removed_child. In txn/restore.lsrk pass edit h: to
la_simple_tree_restore_children. The caller already has that loan.
The group check supplies this one argument marker at assembly.

Save the complete LaFieldSave beside LaLeafSave in TxnUndo::Fields.
The current txn/fields.lsrk log lacks the saved refusal, tree identity
and turn. The packed tree recomputes local admission at refresh.
The linked job keeps the original ticket, including the refusal handle.
TxnUndo::Remove should carry the full LaRemovedSave across calls.
The packed tree keeps identity, turn and packed key in reserved words
53..55 of the removed row, which it clears on recovery. Commit with only
a private heap cannot independently check an external tree identity.

The group joins shared/ancestors.lsrk with txn/rollback.lsrk.
The linked K cursor saves and resumes dependency and keyword walks one
typed page at a time. The shared owner checks the entire directory
count against a single slice. Please add absolute page requests for
the bitmap, refusal child, ordinal and parent and a persistent arena
across polls. The linked adapter still assembles these two walks,
classifies nested style changes and supplies typed views. A contiguous
LaRemovedSave also needs a paged child and rewind buffer for counts
above floor((2^32 - 1 - 68) / 5). Slot save and restore now use the
full index range independently of that child limit.

### Parent assembly on aa4e82d684

The parent now loads session.lsrk and provider.lsrk. The removed ticket
projection and its fields import live in provider.lsrk so those two
modules bring in both la_tree_bind_removed and la_tree_take_removed.
The group's assembled K entry stayed byte-identical across this move.

The unmodified parent build now stops at oracle/groups.py line 121,
which reserves fields.lsrk for the generated shared record preamble.
The published shared/fields.lsrk is imported by txn/owners/capture.lsrk
and tree/provider.lsrk. Stage the generated preamble as a distinct
sibling such as api_records.lsrk. Pass that filename to imports.consumer
using its module parameter, test for that reserved name in link, and
allow fields.lsrk through the existing shared dependency loop. Update
any compile and link lists that refer to the generated filename.
