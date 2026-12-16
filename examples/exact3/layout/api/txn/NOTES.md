## For the lead

### Parent join at aa4e82d684

The unmodified parent command `../check.sh joined` stops at
`unresolved joined calls ['la_tree_bind_removed', 'la_tree_take_removed']`.
A disposable join with these changes passed `laser check` across
16 modules. The production loader needs all four changes.

* Add tree/journal.lsrk after the original tree implementation. In
  the generated entry qualify the older orphan_children and
  restore_children definitions in tree/undo.lsrk together with their
  callers in txn/incremental.lsrk and txn/restore.lsrk. The older
  restore takes read-only h. The journal restore takes edit h.
* Reserve exchange.lsrk for generated record declarations and pass
  module="exchange.lsrk" to consumer, as oracle/seams.py does.
  shared/fields.lsrk is the handwritten field journal. Keeping the
  original reservation fails the assertion at oracle/groups.py:121.
* Join jobs/CONSUMERS for the actual ordered view. Without it
  la_overlay_begin, la_overlay_next and LaOverlayCursor are unused.
* After txn/owners/SOURCES include shared/<name>.lsrk for each name
  in txn/live/SHARED, then txn/live/SOURCES. Keep the module imports
  in those files. The transaction harness uses this ordering today.

The scratch check tests compilation only. The parent loader and
all producer and shared sources remain unchanged.

### src/incremental.rs

The group join now consumes the lead's shared K modules through
owners/SOURCES. The flat SOURCES stays usable in the frozen API join.
For the module build stage the sibling files unchanged, as in oracle/loans.py.
Include journal.lsrk for the job, slot and session checks.

The changed-range ABI now takes a checked flag after same. Set it
from the same option as Rust overflow checking, independent of debug
assertions. Checked overflow leaves the bookmark untouched. Wrapping
arithmetic records the zero end and the undo entry before tree refusal.

The transaction join imports shared/fields.lsrk without changing its
records. The generated LaFieldSave and LaRemovedSave live in the actual
undo entries. Capture and discard share the tree group's session directory,
heap and leaf provider. The jobs group also supplies its ordered overlay
index. Rust lends a typed node, ordinal words and at most 64 child keys.
K allocates the row and child journal, transfers the slot, records the
parent epoch and ordinal and moves each child's link and epoch. The
original held views stay in the producer's heap until displaced or retired.

For the current transaction entry join tree/journal.lsrk and the
unchanged shared files named in live/SHARED before live/SOURCES.
The tree journal and tree/undo.lsrk both define orphan_children and
restore_children. Our generated join qualifies the older private pair.
The group now exposes the split style hold and finish_style expected
by shared/node_journal.lsrk. Field saves borrow the actual measured
provider stack. The single boxed row is addressed by a transaction
token and an outer undo ordinal. K takes its ticket before field exchange
or discard. Commit keeps the separate budgeted source drain.

Shared calculations now install both linear and general expressions in
the live table. The Rust projection serves get() by reference. A single
seven-word Vec and the provider's borrowed slice still need paged growth.
Each shared chunk owns up to 64 numeric records. Scalar undo variants
and dirty keys are reconstructed from K. For full ownership the lead
needs a persistent directory of K blocks across ABI calls and handles
for the actual observation, measured source, typed node, solver and
chain payloads in the same job. The supplied arena cannot be retained
across these calls. Each borrow reconstructs one bounded block and
Rust still holds any active last_mut loan and typed payloads. The
single-row journal cannot independently verify cross-box serial order.

### src/incremental/rollback.rs

The runtime now passes at most 64 parents to la_txn_move_links.
Counter growth returns the completed prefix so it cannot count a link
twice. The tail debit and saved-head restore use shared/patches.lsrk
and the job’s actual counter buffers. The inserted bookmark is taken
once and its overlay is returned for retirement.

The field and removal tickets now survive suspension in the live job.
The tree provider lends its slot directory, style heap and leaf journal.
K exchanges the immutable blocks, restores membership, both epochs,
the paragraph limit and the refusal count, and retires displaced holds.
It rewinds up to 64 children, checks the parent reservation, free head
and generation, and returns the exact ordinal and parent epoch once.
The typed provider retains the actual LayoutRefusal behind its presence
token and the Box<TreeNode> behind the removal slot. The transaction
test restores an interrupted prefix and compares the entire tree dump.

The live rollback uses shared/ancestors.lsrk to advance dependency
and keyword updates, save the full proofs on exhaustion and validate
tree identity and turn before resuming. The 130-parent fixture checks
seven separate one-unit polls. A Rust projection supplies no more than
64 rows per charge. The typed producer's bitmap is still a Vec of
words. The directory does not supply the K child heap address, child
capacity and bitmap extent at row offsets 17, 19 and 20. These must
identify the same live allocation as tree/bitmap.lsrk before K can
also advance edits and refusal flags. The adapter still calls those
two producer walks before lending the remaining levels. Rust also
reattaches child edges and supplies graph and cache payloads.

Both rows also need a growth protocol beyond a single u32-length
Slice. The directory uses 24 header words and 56 words per slot, so
the current shared loan addresses at most 76,695,844 slots. A heap
allocation must hold the 56 + 4*n removed row and the n child keys in
the same address space as the style holds. A paged directory and heap
with stable references across growth would remove this limit. The
stress checks below that bound do not establish full R12 parity.

### src/incremental/revalidate.rs

The review poll now takes u64 counts and a two-u64 cursor. Borrow
packed keys in input order, stop at the first K hit and offset the
result by the start of its block. A duplicate straddling two blocks
must use the earlier solver. The live bridge uses 256-key blocks.

The review adapter borrows the 74 observation words from observe, the
accepted triple from the K page adapter, and the typed live patch. It
uses the K view for root comparison, parent routing, question flags
and patch presence. Isolated completion checks the suspended session,
generation and job before delivering the answer. Layout proof and
intrinsic limits travel through LaChildResult. Replay also covers
the cold retry and 25-word scene cursor with both graph holds.

The live adapter now parks up to six LaHeldAnswer records in K,
resumes their fragment and space IDs or intrinsic epochs before
publication and abandonment, and takes the isolated root through
la_held_root_take. The generated rows survive the Rust await.
The producer still requires an Rc intrinsic payload and a Solver
per row. la_held_root_drop and la_held_abandon require writable
graph slots, spaces and the FIFO from the same session. FragmentArena
currently exposes retain and release methods and no such loans. Rust
therefore still performs the actual graph release.

Queued and solved roots now use the K Patricia buffers. K owns
membership, heap ordering, checkpoint windows and both retirement
counts through la_validation_close. The close call projects only the
two headers. It does not advance the transaction. Full validation_poll
and resume need one persistent tree directory with current parent and
epoch columns, contiguous 16-word undo and two-word dirty prefixes,
a frozen four-word root table, sorted observation keys and graph and
diff loans. The live job supplies chunked undo with typed payloads and
lazy root and observation lookups. Converting the whole job per poll
would exceed its charge. Please provide a windowed validation cursor
with producer access to these same stores and the frame continuation.
The Rust future drives polling and awaits typed solver and scene
effects. The complete shared cursor remains a replay claim.

Please disambiguate lists/child_list.lsrk's private la_child_empty
from shared/frames.lsrk’s public la_child_empty. The three-arm test
link exports both symbols. The transaction harness now qualifies the
private lists constructor in its scratch join so jobs/driver.lsrk can
call the shared frame constructor. The two frame tests also keep their
own entry. The producer sources and shared modules stay unchanged.

## Earlier session work (historical)

The combined Rust adapter uses the jobs stack, scheduler, cold paths,
shape table and release owner from the integration at 513a16a27. It also uses
the observed row and summary bridge. The K transaction requests the
current frame by job and slot, and sends the result back to the same
producer. On escalation the unequal box is released first. HeldAnswers
then drains accepted answers in insertion order. The standalone K
boundary has the same order via the lead's la_session_order.

The lead now supplies work.lsrk, journal.lsrk and the root publication
service. The current blocker is wiring the live typed solver, leaf
clone, recursive callbacks and arena reservations to those services.
Keep the job identity, frame slot and snapshot token together. The
provider retains the real objects and commits to the same cache.
See repro/live_session.lsrk. The standalone validation cursor still
has no typed equivalent of the tree and journal loans in the adapter.

The journal still takes 16 words per row. Observation, root, legacy
and patch holds use the unused epoch word for the previous index root.
The newest hold is linked on the next append, after graph acquisition
has succeeded. Both la_session_save and la_session_root_save can
publish the cursor alone. Dirty and
root directories now use two words per entry. Preserve even words for
keys and odd words for child links. Immutable observation and patch
projections must be sorted by packed key. The ancestor counts use
base_map64 with four words per distinct live or displaced key.
The review cursor streams u64 question offsets. The observe producer
still applies the pinned eligibility policy when a seventh distinct
question arrives. Its retained projection remains 74 words.

The Linux product object now uses Clang function and data sections from
the unmodified txn.c. Keep the ordinary archive for the Rust adapter.
The three product link checks still require the driver and entry symbols,
reject all unrelated matches, and distinguish the seed from no_leaf.


The check now publishes the fresh report under
`$CARGO_TARGET_DIR/txn/evidence.json`. In the lead's disposable group
copy it also creates the missing group evidence file. Existing snapshots
are left untouched. The integrated test runs the original Rust suites
first, then tests the combined style and job bindings and the private
transaction fixtures. The adapter call list lives in
oracle/adapter/entries.txt. Each listed binding must fail its bypass test.

## Integration at 03cc742837

The current text, tree, math and table inputs match base snapshot 007.
The lead's compiler pin and the lane both use 3214567e. The joined
API check passed, including the shared tests and peer replay.
