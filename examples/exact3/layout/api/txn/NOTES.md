## For the lead

### src/incremental.rs

The group join now consumes the lead's shared K modules through
owners/SOURCES. The flat SOURCES stays usable in the frozen API join.
For the module build stage the sibling files unchanged, as in oracle/loans.py.
Include journal.lsrk for the job, slot and session checks.

The live Rust tests use the lead's AcceptedRoots and HeldCounts bridges
on the same job. All four dirty writes go through la_saved_dirty. The
adapter currently lends one bookmark at a time. It keeps the ordered
overlay index. Patch capture uses la_patch_snapshot and posting uses
la_patch_publish. The fragment hold and typed vector still cross the
TxnUndo boundary. The standalone operations exercise the actual
page, cache, memo, tree, style, leaf and counted-link owners.

To remove those conversions the job needs to lend the *same* page
handles and arenas across calls, including the bookmark overlay token,
cache clock and graph holds, the isolated pair and both patch handles.
The published operations take Arena parameters. The Rust job bridge
cannot pass those arenas through its generated slice ABI. It currently
exposes the accepted-root triple via core/accepted.lsrk, separate from
the shared page slots. A persistent K job entry must resolve those
handles on both sides of suspension. Also needed are NodeFieldsSnapshot
and RemovedNode, the journal payload for TxnUndo and Chunked, the
CalcValue owner and the leaf provider's retained source IDs. The
typed solver and pending tree/ancestor work still belong to the host.
No completion claim is made for a temporary ABI loan.

### src/incremental/rollback.rs

The runtime now passes at most 64 parents to la_txn_move_links.
Counter growth returns the completed prefix so it cannot count a link
twice. The tail debit and saved-head restore use shared/patches.lsrk
and the job’s actual counter buffers. The inserted bookmark is taken
once and its overlay is returned for retirement.

The missing persistent handles above also affect rollback. The live
job still stores the Vec of typed parents in PatchedLive and TxnUndo.
A shared patch slot must survive across all budget returns and until
the last graph hold is released. The tree bridge needs a RemovedNode
loan (56 words plus orphan progress and parent edge), the exact grew
key and the AncestorUndo cursor. Cache exchange returns both planes.
A producer must release the displaced graph and observation references
before recycling that handle. The shared style and LeafTable undo runs
against K heaps in replay. Wiring it into the job needs the matching
heap, undo depth, source ID reference counts and memo slot across polls.

### src/incremental/revalidate.rs

The review adapter borrows the 74 observation words from observe, the
accepted triple from the K page adapter, and the typed live patch. It
uses the K view for root comparison, parent routing, question flags
and patch presence. Isolated completion checks the suspended session,
generation and job before delivering the answer. Layout proof and
intrinsic limits travel through LaChildResult. Replay also covers
the cold retry and 25-word scene cursor with both graph holds.

To keep those objects across the actual Rust await, provide the job’s
persistent LaFrameOwner and provider continuation arena in the same
K session as the cache and the live patch handles. The Rust future
still holds HeldAnswers, HeldFragment, HeldMarks and the validation
heap. The scene bridge must lend the consumed keys, operation chunks,
pending pages, heap and stack for each diff, with its two graph holds
and the same cursor on resume. An isolated 25-word image carries
indices into those objects. LayoutCheckpoints still polls in Rust.

Please disambiguate lists/child_list.lsrk's private la_child_empty
from shared/frames.lsrk’s public la_child_empty. The three-arm test
link exports both symbols. We take the empty answer initialized by
la_frame_owner and test frames in a separate entry. Release native
and Wasm builds use one production join.

### Earlier session work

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

### Shared inputs at 513a16a27

The transaction group has no vendored base files. The lead table and
lengths math sources now match 006. The text group's vendor/base/text.lsrk
and tree's vendor/base/002/text.lsrk still match 001 and 002. Please
refresh both in their owner groups. Only the text group's copy appears
in the production manifest. The transaction code uses base_map64 from
the lead's table. The transaction join now uses oracle/run.py's unit
product and the shared base check, with a digest catalog for detached
API copies. The parent pin now matches compiler update 5.
The root-key loan is one u64 per key in caller order. The new eviction
command takes a patched flag. Only the transaction bridge calls it.
The session journal and shared root directory formats are unchanged.

The rollback row is partial. Integrating the five replay-only restore
helpers needs a producer loan for tree rows, slot identities, child
vectors, field snapshots and the same pending ancestor walk used by
the live job. The Rust job still owns these objects.
