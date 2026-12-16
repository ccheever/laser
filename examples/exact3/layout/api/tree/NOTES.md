## Child cursor and buffer layout

The tree child cursor uses a u32 slice with
two header words and three per frame. Use a five-word inline array for
measured walks. Keep a nine-word u64 text checkpoint only for raw walks.
A request returns 0 for done, 5 for own text or 6 for child lookup, and
writes the key and child ordinal. Step returns 1 for progress, 2 for
a child, 3 for anonymous text and 4 for a retry with more capacity.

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
lends typed views and formats BoxStyle and TextStyle through Debug.
See BLOCKERS.md for the lifetime and formatting constraints.

## For the lead — session handoff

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

## For the lead — audit follow-up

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

The group check on 3214567e imports shared/tree.lsrk and uses the
published LaTreeSlot on both the packed and integrated paths. The
group's session.lsrk replaces portable.lsrk for that build. The current
parent oracle/groups.py names() resolves calls only against declarations
in SOURCES and disallows paths outside each group's directory. It does
not stage the published modules next to combined.lsrk. The single-body
join keeps the existing private slot operations in portable.lsrk for now.

For the combined build please add tree/provider.lsrk and tree/journal.lsrk.
Use tree/session.lsrk in place of
tree/portable.lsrk. Stage shared/tree.lsrk, shared/styles.lsrk,
shared/leaves.lsrk and shared/fields.lsrk as siblings, resolve their public declarations in
names(), and collect the import directives before the body, once per
sibling. Keep the 24-word header and 56-word row layout. The integrated
slot owner needs a paged form of la_slot_insert, la_slot_take and
la_slot_restore for the full u32 index range. One u32-length word loan
holds only floor((2^32-1-24)/56) rows.

For style.rs the missing CalcTable and CalcValue service must preserve
the comparison program and referenced expression and grid spans through
shared style insertion, replacement and rollback. The current Rust
views still supply nested BoxStyle, TextStyle and their dependencies.
The opaque measurement callback and borrowed NodeInfo require the same
job-owned provider when these values cross a suspension.

The tree library now links shared/styles.lsrk. The old 16-word transaction
codec carries six payload words but no tree identity or original turn.
It needs both, or a retained LaStyleHold, in the journal entry for
independent validation. The integrated adapter carries the complete
ticket. It moves displaced typed views on demand. A u32 LaStyleHold
length cannot represent more than 4 GiB minus one byte. Please publish
a paged StoredText handle with a u64 length for that case. The stock
adapter keeps the full typed view and lends the first page for its ID.

For the integrated job the provider imports shared/leaves.lsrk. Its
K stack owns member depth and returns the transfer or retire action to
the typed provider. The provider lends each saved source a slot at its
undo ordinal. Dynamic MeasureLeaf objects still require a Rust view.
The stock journal exposes only the membership bit for absence. A
persistent LaLeafSave on the txn side is needed to validate the original
depth of an absent ticket independently of that journal's exclusivity.

State writing now needs full typed BoxStyle and TextStyle debug fields,
including optional nested grid, column, calc, flex and typography values
with Rust-compatible floating point output. The other nested fields have
K formatters. See la_tree_state_nested and la_tree_state_string.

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

AncestorUndo remains open in SEAMS.tsv. Please publish one resumable
record carrying the pending bitmap edit with its parent and child,
the old and new refusal, dependency, hint and keyword contributions,
and each walk's next key. The job must lend it to tree and txn without
reconstructing Rust walks after the field or row exchange. For the
linked job, the typed child vector, refusal bitmap, cached anonymous
style and displaced Rc values still need a shared view provider. The
style-change classifier also needs the full calc and grid structures.
The parent compiler receipt now matches the group compiler.
