# Size index, sums and logical work

Run `./check.sh` from this directory after sourcing the lane environment.
For a separate checkout, set RUST_TREE to the pinned Exact3 workspace.
The command writes [evidence.json](evidence.json). It compares stock
and adapted Cargo outcomes by name, including known failures. Check
`integration_passed` before awarding rung 3. The parent ledger result
is recorded separately. The group validates its three paths, line
counts and K sources against the parent inventory.

* `./check.sh replay` rebuilds the pinned oracle, verifies both joins
  with Lean, runs the three native test arms and Wasm, then checks
  one million calls, one million loan inputs per reader and the adapter
  controls. It writes a separate
  replay-evidence.json and excludes mutations and Cargo integration.
* The full check adds the per-file sweep, targeted faults, the
  exact-core-plan suite and the direct dependent exact-core-cost.
  The [sweep](oracle/sweep.py) takes four faults per file and keys
  [the results](oracle/faults.json) by the compiler executable, its
  version, all joined sources, tests, generators and fixed vectors.
  It reruns when those bytes change. Additional regression tests
  exercise the surviving edits on every full check. Each [host fragment](host)
  has its own fault cache keyed by its joined program, harness and
  compiler. New sweeps use [targeted.py](oracle/targeted.py) with
  a fast Wasm stage before native replay, four seeds and two jobs.
* `./check.sh bench` records prefix and lifecycle comparisons in
  [baseline.json](baseline.json). The second includes construction,
  replacement, measurement and destruction. Both include the native
  bridge and compare result bits. See [research.md](research.md).

The [parent join](../oracle/trace.py) fixes fragment order. For the
group build [sources.py](oracle/sources.py) replaces the local
capacity helper with the shared reservation, work, anchor and view
definitions and [loans.lsrk](loans.lsrk). The [published join](oracle/published.py)
selects the shared reservation for allocation and the persistent
observer for op 52, then adds the anchor and duplicate projections,
handle tables, target min/max rule and fingerprint renderer. A second
build checks the unchanged lead join. Native byte loans still stop at
i32::MAX. The combined node arena has u32 indices. Rust can represent
larger inputs. See [NOTES.md](NOTES.md).

The lead supplies 1,305 lines of Rust vectors, 679 lines of probes,
a 624-line adapter and a 58-line benchmark. The group derives a
668-line Rust bridge in scratch. Its two hand-written Rust fragments
are in oracle/adapter. The overlay
removes both private Rust modules, replaces geometry and
preserves its inline test verbatim. No harness lines count as coverage.

## Rust interface and ownership

Numbers below are operations on CpSizeIndex.send. Each row names
the Rust items and the corresponding K entry or field. The owner
retains the arenas across calls. A consumer lends inputs and owns
its copied results. The host binds the observer to a thread, holds
original Rc objects, invokes open FnOnce closures and supplies primitive
str and f64 Debug spellings for test snapshots.

| Rust item | K counterpart | State and lifetime |
|---|---|---|
| IndexError, Display, Error | CpIndexError, status 1–7, cp_index_format_error | Caller retains status and rejected key |
| SizeIndex, new, Clone | CpSizeIndex, 0, cp_index_copy_committed, cp_index_copy_armed | One independent tree and journal per copy |
| arm, disarm, rollback | 1, 2, 3 | First checkpoint survives repeated arm, released on publish or undo |
| replace_keys, replace_keys_indexed, splice_keys | 4, 42, 9 | Owner publishes the key pool, buckets, rows and new generations together |
| push_back, push_front, pop_back, pop_front | 5–8 | Owner maintains head and end counts |
| len, position, height | 10, 11, 12 | Read live membership |
| key, shared_key, order | 48, 36, leases and bindings | K chooses original handle slots and pins them for undo |
| fingerprint | fingerprint, cp_index_fingerprint | Caller lends word buffer for sorted positions, rows, sums and minima |
| prefix, total_height, range_measured, row_at | 13–16 | Owner reads tree and charges visits |
| leading, trailing, item_gap, scroll_extent, set_leading, set_trailing | 47, 14, 23, 24 | Owner retains geometry through checkpoint |
| max_offset, padded_extent_definitely_fits, resize | 17, 19, 26 | Owner rebuilds on accepted resize |
| MeasurementToken, measurement_token_at, measurement_token, is_measured_at, is_measured | CpMeasurementToken, 12, 28 | Caller holds epoch and generation, owner checks both |
| MEASURE_NOISE, noise_at, denoised | cp_index_noise, 18, 49 | Read measured row in live epoch |
| set_measured_height_at, set_measured_height, invalidate_all, invalidate_row, spread_estimates | 20, 29, 21, 22, 25 | Owner journals row changes and updates ancestors |
| Anchor, END_SLACK, follows_end, capture_anchor, retarget_anchor, restore_anchor | CpAnchor, cp_size_index_capture_anchor, word 3, 30–32 | Caller holds anchor. K selects resolver calls |
| Window, offset, visible, overscan, segments, window, window_led | CpWindow, window, 33–34 | Caller copies ranges before next window. For window both leads equal viewport |
| SumTree, preview_heights, HeightPreview, set_height, total_height | CpIndexNode, CpPreviewPool, CpIndexPreview, 43–46 | Owner grants read loans. Release frees sparse paths |
| work, count, entries | cp_index_receive, cp_index_observe, word 9 and op 52 | A dedicated K owner stores the total. Rust binds the handle to the calling thread |
| Entries, get, Index, IndexMut, Deref, DerefMut, From, Clone, Positions | cp_index_read, cp_index_leaf, cp_index_copy_cost, cp_index_lookup and typed arena edits | Owner charges reads, slice lengths and clones at use sites. Mutable projections do not charge |

## Calling CpSizeIndex

The native owner is the final fragment in [the join](../oracle/trace.py).
For a caller in the same K source use cp_index_message with the state,
saved state, node, key byte, undo and segment arenas in that order. The
owner shows the initializers. The caller holding these stores has the
same publication and release responsibilities as the standalone owner.
Keep them private, including the saved checkpoint. Arguments are borrowed
for one call. Close the generated session to release the hosted store.

Send exactly ten u64 words. Start with zeroes, fill the inputs below, and
read only the documented result words on success. Numbers describing
lengths, positions and byte ends must fit u32. Store a height, viewport,
offset or shift as its f64 bit pattern. Missing means 0xffffffff. A band
packs two u32 words, start in the high half and exclusive end in the low
half. Field order starts at zero. Result word 9 counts this call's logical
work. The owner returns status 0 on success. Codes 1 through 7 match the
seven IndexError variants in declaration order. Code 8 rejects malformed
calls. Do not use data from an unsuccessful call as a published change.
Rollback an armed turn on refusal. A trap invalidates the owner.

| Op | Inputs | Successful result |
|---|---|---|
| 0 | Estimated height, once per owner | Empty index |
| 1 | None | First checkpoint retained, repeated arm is idempotent |
| 2 | None | Current index published and checkpoint discarded |
| 3 | None | Restore first checkpoint if present |
| 4 | Concatenated key bytes, exclusive ends, anchor fields or word 0 missing | Retargeted anchor if supplied. Duplicate reports the second occurrence in word 8 |
| 5, 6 | One UTF-8 key | Append, prepend respectively |
| 7, 8 | None | Whether a prior append or prepend was popped from the chosen end |
| 9 | Start, end. Middle key bytes. Pairs of exclusive byte end and old position or missing | Spliced order. Duplicate reports the offending middle index in word 8 |
| 10 | None | Length |
| 11 | Key bytes | Position or missing |
| 12 | Position | Presence, height, epoch, generation, measured epoch or 0, byte count, internal byte offset, current measurement flag. Only presence is defined if absent |
| 13 | Exclusive end | Presence and prefix if present |
| 14 | None | Total height, leading, trailing, scroll extent, item gap, epoch, last generation, tree base and head |
| 15 | Start, end | Whether every row of a nonempty valid band is measured |
| 16 | Offset | Position of first bottom strictly past offset or missing |
| 17 | Viewport | Maximum scroll offset |
| 18 | Position, proposed size | Noise flag and denoised size |
| 19 | Maximum leaf or padding | Sufficient padded extent fit flag |
| 20 | Position, token epoch, generation, new height | Accepted, including idempotent measurement |
| 21 | None | Advance epoch |
| 22 | Key bytes | New measurement token epoch and generation |
| 23, 24 | Extent | Set leading, trailing respectively |
| 25 | Start, end, delta | Distribute over unmeasured estimates |
| 26 | Estimate, gap. Sorted retained positions in ends | Updated tree and measurements |
| 27 | Positions in ends, one little-endian f64 payload per position in the byte slice | Raw total of a preview with the original tree held read-only |
| 28 | Key bytes | Presence, epoch, generation, current measurement flag if present |
| 29 | Key bytes. Unused word 0, token epoch, generation, new height | Accepted flag |
| 30 | Raw offset, viewport, follow flag | Anchor in CpAnchor field order |
| 31 | Anchor and survivor position or missing | Retargeted anchor |
| 32 | Anchor, viewport and resolved position or missing | Restored offset and row shift |
| 33 | Raw offset, viewport, before and after leads, two resolved pin positions or missing | Clamped offset, visible band, overscan band, segment count |
| 34 | Segment index after 33 | Packed band. Copy segments before issuing another window |
| 35 | Raw node number | Sum and minimum epoch for testing |
| 36 | None | Total live key bytes and number of keys |
| 42 | UTF-8 bytes and pairs of exclusive byte end and target position | Indexed replacement in target order, without retargeting an anchor |
| 43 | None | Native preview token |
| 44 | Token, row position, height bits | Replace one preview leaf |
| 45 | Token | Raw root bits, without gap adjustment |
| 46 | Token | Release preview and all edited paths |
| 47 | None | Leading, trailing and item gap, without reading the tree |
| 48 | Row number | Presence of a shared key, charging one read if present |
| 49 | Row number and candidate height | Same as 18 with the work of denoised rather than noise_at |
| 50 | None | Lifetime visits of the current tree, committed or provisional rebuild count |

Use read_key after 12 or order after 36 with caller storage for the
reported sizes. Order returns concatenated key bytes and exclusive u32
ends. The copies outlive later changes. Use format_error with an empty
buffer to size an error message, then repeat with sufficient space.
Pass the rejected key for statuses 3 and 4. A key can be empty.

See [the private trace harness](../oracle/replay.lsrk) for a caller with
local arenas. Frame 37 in that harness tests format_error directly and is
outside the send protocol.

## Preview lifetime and work

For a same-source caller working against an unchanged index, create one
empty `Arena[CpIndexPreview]` per preview. Pass that arena to
`cp_preview_set` with a row number and raw height bits. Read the root
bits from `cp_preview_total`. The owner may interleave several preview
loans with reads of the original. Drop every preview before modifying
the index. A refused edit leaves the preview and source unchanged.
The host batch interface (27) uses a single temporary arena. It never
overwrites the live tree. Test frames 38 and 39 drive two separate
previews against the same source.

For a native caller use operations 43–46 via send. The token belongs
to its owner. Keep its full 64 bits and release it once. Each token
holds a separate sparse tree in a shared pool. While any token is live
the owner refuses changes to the source with status 8. Other reads and
preview operations can interleave. A stale token or missing row also
returns 8. A path allocation failure returns 6 and leaves the previous
preview intact. Failure to allocate a new generation returns 7.
Closing the owner frees the pool. Releasing an individual token makes
its slots reusable. The Rust wrapper holds a source borrow and sends
46 when dropped.

Same-source callers wanting these handles can use cp_index_host with
an additional CpPreviewPool from cp_preview_empty and an initially
empty Arena[CpIndexPreview] after the segment arena. Keep using that
entry point for all calls while a handle is live.

Word 8 reports node visits for operations 13, 15, 16 and 33. This
per-call count includes branches pruned in positive range collection.
Word 9 separately reports logical entry reads, including eager fallback
reads of the source tree during a preview.

## Copying a committed index

Same-source K callers may pass an unarmed state and its nodes and
bytes to `cp_index_copy_committed`, followed by a fresh empty state,
node arena and byte arena. On success the destination owns its own
membership and keys. Use an empty journal and segment arena with that
copy. Read the clone charge from the destination's entries field before
the next message. A capacity refusal returns 6 and empties the new
arenas. Status 8 rejects an active checkpoint, uninitialized source or
nonempty destination. Private frame 40 tests the copy against Rust.

## Copying an armed index

Use `cp_index_copy_armed` to copy the live tree, checkpoint and journal
together. Inputs are the state and saved state, nodes, key bytes and undo
arena. Supply two initially empty state records followed by three fresh
arenas in the same order. The new index has its own edits and the same
rollback point. Never share either index's mutable stores. Use a fresh
range arena for each. Status 8 rejects a missing checkpoint or busy
destination. Status 6 empties all three destination arenas. Frame 41
compares the clone charge, membership, total, generation and epoch
before and after rolling back only the copy.

## Indexed replacement and work

For op 42 concatenate the keys in any enumeration order. Supply one
pair for each key, including empty keys. Positions must be a permutation
of 0 through the key count minus one. For example, bytes `ba` and
pairs (1, 1), (2, 0) request the order `a`, `b`. K builds a temporary
inverse permutation with one u32 per key, compares and assigns new
generations in target order and takes a private copy of the key pool.
Ordinary op 4 uses the same membership builder with implicit positions.
The host can release its input map immediately after either call.

A bad permutation, malformed byte end or invalid UTF-8 returns 8.
A duplicate key returns 3 and word 8 identifies the repeated key's
target position. Failure leaves the previous membership live.
The Rust precondition excludes repeated keys and invalid positions.

Word 9 reports Rust logical work. It includes the root read to check
the rebuilt total, reads of surviving central rows, slice lengths
on either side of a splice, and the whole checkpoint copy when armed.
The end buffers are ordinary vectors outside the Rust observer. K's
byte compaction is extra physical work outside that observer as well.

On a repeated splice key the observer charges the prefix and any
middle rows already reused. An overflowing splice does not copy the
final order. If Rust reused the old capacity, it also refills the old
tree. K charges these reads even though it can discard its candidate.
For ordered replacement, duplicate detection precedes the second
prefix comparison. Extent validation follows anchor retargeting. An
overflow can therefore change the caller's anchor even when the keys
and their measurements remain unchanged. Preserve output words 0–5
on that status. Word 9 is valid on both duplicate and extent refusals.

Splicing flattens both end buffers before checking for duplicate keys.
Resizing checks estimate and gap first, then flattens before rebuilding.
A duplicate splice or overflowing resize can therefore leave the keys
unchanged and make both pops return false. Rollback restores the old
buffer boundaries. Invalid resize inputs leave the boundaries alone.
The native Rust adapter passes a map as position pairs, sends both
elements of each splice move and uses the paired byte offsets to
recover a rejected key. The adapter probe checks these methods through
the emitted Rust bindings.

## Logical measurement work

Word 9 covers measurement by position and key, invalidation of one
key and spreading over estimates. The central rows contribute one
logical entry per access. The end buffers do not. Updating only
height or only epoch counts two child reads per ancestor. Updating
both counts four. A refused estimate spread can leave an earlier
height visible until rollback.

In the group join, cp_lease_send reserves room before membership
changes. On success, words 6 and 7 of operations 2–9 and 42 give the
slot count and edit count. Each binding has a high u32 destination
and a low u32 input index, or CP_MISS for release. Rust keeps one slot in a 256-entry page
for each foreign reference. K owns the free list, ordered ids, lazy
checkpoint and holds. Op 48 returns the live slot in word 1. The
leases loan projects ordered ids. An unchanged replacement retains
the caller's original handles. A splice takes the supplied middle
handles even for equal strings. A snapshot holds its own clones.
The outer Rc slice is fresh on each order call. Its allocation and
strong counts need not match Rust's shared central slice.

A push can enlarge and recenter the tree before failing with status 5.
The new tree still holds the old keys, but a capacity-dependent answer
such as op 19 may change. The original tree is kept for rollback while
armed. Ops 3 and 5–8 also report logical work in word 9. An undo of a
row measurement or a push reads one old leaf plus five entries per
ancestor. Undoing a pop only reads the five entries per ancestor.

Visits follow the sum tree. In-place row edits and a same-capacity
splice keep its count. A new tree starts at zero. While armed, the
first whole snapshot or tree replacement freezes the old count for
rollback. In the absence of such a snapshot, queries after arming
still count after a row-only rollback. Rebuilds count successful
ordered or indexed membership changes. Rollback restores the count
from the first arm.

## Error formatting without a live owner

The exported cp_index_format_error and the owner's format_error call
the same K implementation. The exported entry also works before
construction and after drop. The native adapter's Display trait
uses a 96-byte local buffer and retries at the exact required size
for a long key. Errors implement core::error::Error. The caller
supplies only the status and optional rejected key. K validates
the key and emits all bytes, including embedded zeroes.

## Anchor callbacks

For ops 31 and 32 word 8 reports whether Rust would call the supplied
resolver. For the group bridge call cp_index_ticket with the six anchor words
and viewport. A missing ticket suppresses the callback. Otherwise pass
the matching old row and resolver result to cp_index_reply once. The
original lead join uses cp_index_resolve_row with the original row,
follow-end bit and viewport. For retarget use a zero viewport. A missing row, a followed end and a refused viewport
all suppress the callback. A resolver that actually ran can still return
a missing position. Send that result or the missing sentinel to the owner.

Word 9 also counts the root reads made by row search, maximum offset,
capture, retarget and restoration. Rust reads the root to test for a
nonzero total, then for containment, then as the initial upper bound.
K can reuse the total and account for each read that would have occurred.

## Named window pins

The native window entry accepts two borrowed UTF-8 pins and a ten-word
message. Supply offset, viewport and both leads as in op 33. Words 4
and 5 are presence bits for each loan. An absent pin and an empty key
differ. The returned words 4 and 5 hold resolved indices or missing.
Read segments via op 34 before issuing another window request.
Invalid geometry returns 2 before either lookup. Malformed bits or
UTF-8 return 8. Both refusals leave the last range loan readable.

The test harness uses private frame 51 with the first string length
and concatenated bytes. The native entry borrows two slices so the
host can preserve their separate lifetimes and avoid concatenation.

## Cumulative work

The test host creates one CpSizeIndex handle per thread for op 52.
Leave this handle without a tree. Word 0 supplies the charge from
a completed index call and receives the new u64 total. Supply zero
to sample without incrementing. Attempting to charge an initialized
tree returns 8. The observer never reports work of its own.
Word 1 selects unchecked (0) or checked (1) addition. Word 2 carries
the source operation. A direct charge is indivisible. On overflow a
series of unit reads reaches u64::MAX before refusing the next read.
Status 6 on the observer propagates as a Rust panic.

In the group test bridge, operations 4–6, 9, 26 and 42 borrow the
current checked total in word 7. The K checks in [work](host/work.lsrk)
and their [join points](oracle/budget.py) account for individual
reads, atomic copies and clone charges before publishing new rows.
Status 9 carries the paid part in word 9. Status 10 also requests
checkpoint release before unwinding, matching a failed note_whole
clone. These are private observer signals. They are absent from
the original lead protocol. On pop and rollback the host applies root
edits before the observer may unwind.

The standalone [rollback comparison](oracle/rollback_limit.py)
still exits 1. From the parent core-plan directory run
`RUST_TREE="$LANE_ROOT/rust" python3 -B index/oracle/rollback_limit.py`.
The aggregate undo cost cannot tell the K owner which intermediate
state to expose when a checked read fails. This diagnostic is outside
the passing differential domain and blocks full coverage.

## Test fingerprint

The owner entry fingerprint returns the number of u64 words needed
without writing to a short buffer. A zero result signals a missing
tree or inconsistent positions. K walks the bucket chains and sorts
the positions by the original UTF-8 bytes. The result starts with
length, generation and epoch, followed by the sorted positions.
Each row in logical order contributes the height bits, generation
and measured epoch or zero. Next come all sums and all minimum epochs,
including unused cells. The final word counts the shared key reads
and central rows. cp_index_render writes the lists, map,
rows, epochs, delimiters and decimal integers. Rust supplies only the
primitive Debug bytes of each key and floating value. Op 53 in the harness records
both the textual result and each word of the original observation.

Private frame 54 sets the generation counter in the local test
state. It is absent from the owner ABI. Duplicate validation runs
before retargeting and the generation check. Once a new key needs
a generation beyond u64::MAX, K stops charging old row reads while
completing the key table for duplicate detection and retargeting.
An exhausted splice charges its copied prefix and reused rows.

## Generated comparisons and ownership controls

[Float cases](oracle/floats.rs) vary every floating parameter, including
each overscan lead, with signed zeros, infinities, NaN and subnormals.
Compare result bits including a passed-through NaN payload. A NaN from
preview addition is compared by class under R4. The optimized
[tie probe](oracle/ties.rs) compares both operations on four ordered
pairs of signed zeros against the K selector on this host. Wasm replay
uses the host oracle's rule. An untested target needs its own run.

The generated sequence compares key Rc pointers and fingerprint bytes
after every step. [Identity cases](oracle/identities.rs) also use equal
text in separate allocations. [Runtime controls](oracle/adapter/controls.py)
execute a separate early return at every entry. A second, **source**
gate checks the assembled bridge against [its reviewed digest](oracle/adapter/bridge.sha256)
both for probes and after overlay installation. It rejects substitutions
that leave a K call and append the corresponding stock body. Drop uses
unit because the reference has no explicit Drop. These are assembly
rejections before type checking, not compiled twin implementations.
After any intended adapter edit, inspect the entire generated bridge
before changing the digest.
