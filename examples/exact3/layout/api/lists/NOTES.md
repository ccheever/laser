## For the lead

The previous line-count mismatch was resolved in f192f3361. The
three lists rows keep the inventory counts of 886, 224 and 587.

No shared declaration changes requested. Join in SOURCES order. The group
uses the shared unit copy and core hints. Give each domain a distinct
zero-filled, growable u64 slice. Preserve its prefix and extend with zeroes
on capacity refusal. All offsets are in words.

* Space and exclusion lookups are borrowed. A missing ID uses a presence
  flag or the reserved u32 maximum. Release status 0 means missing, 1
  remains live, 2 final. Consume both optional edges on every successful
  space release, as Storage.release_space does. Rectangles use five
  words in x, y, width, height, side order. Tokens use one word per byte.
* Allocation and reclamation are internal. No host maps or callback
  implementations are required. No handle survives disposal of its owner.
* Lane item lists have a separate buffer per family of clones. An empty
  list has directory 0. Lane snapshot payloads are immutable after
  installation. Span offsets are relative to the payload at slot + 4.
  A lookup borrows its snapshot. Use
  la_lanes_first for the first slot and the low 32 bits of a[slot+3]
  for the next one. Index growth can move the bucket heads. It never
  moves live payloads. Retain the slot before replacement if
  a caller will still read it, then release when finished. The table
  accepts no fragment hold.

## Child calls

* The zero handle is empty. Each list family has one session memory loan.
  Get returns an optional copied child. Directory indices in different
  loans have no pointer identity. Clone through la_child_list_clone.
  Release the physical directory after its last use through
  la_child_list_drop or consume its released cursor. Copying a handle
  by assignment alone conveys no ownership.
* The edit result pairs status with event count. Status 0 commits, 1
  needs more storage, 2 rejects a non-writer, 3 rejects an alien arena
  or a published writer, 4 rejects the index and 5 transfers the whole
  list to retirement. Reserve the graph queue before making the call.
  Allow 66 events for append and 3 times the count plus 4 for bulk edits.
  For a single call, the high word is the action and the low word its ID.
  1 retains a child, 2 releases a child, 3 transfers one already detached
  pinned chunk. Drain that chunk from child zero then la_child_unref it.
  The store must outlive every released cursor and pinned chunk.
* Give transfers the writer's holds. For final retirement of a published
  list, queue inline edges directly. Otherwise move the list handle to a
  cursor. la_released_take_last_chunk transfers a pin. la_child_chunk_release
  says whether to queue its edges. A nonfinal release drops the pin at
  once. A borrowed walk can clone an unheld directory and consume the same
  cursor, dropping pins without decrementing edge owners.

## Shared directories

Append status 6 means another reader still owns the directory or its
partial tail. Dropping the other reader permits retry. A complete
single chunk may be shared when appending the first item of a new chunk.

After consuming the final chunk call la_released_take_directory. Result 0
means the directory is already empty. Result 1 means a reader keeps it.
Result 2 transfers the cursor back to the graph as a directory. For each
remaining link charge one step, take it with la_released_pop_link and
then la_child_unref it without releasing any edges. This last case arises
when a shared directory becomes exclusive after a poll. Cancel a partially
consumed cursor with la_child_forget only after accounting for all
outstanding edge holds.


For an inline list, la_released_take_last_chunk returns zero and leaves
the count unchanged. Rust Released::is_empty still tests the count.
The graph consumes inline edges directly. Free a copied cursor with
la_child_forget or pass it to la_released_take_directory.

## Compiler update 5

The lists gate and API root at 513a16a27 now agree on 91ed8193.
Detached copies honor BASE_SNAPSHOTS from the parent. F9 changes only
the panic emitted for a missing point. The K lookup still returns
zero on failure, leaving the output loan untouched.
No change to the source order or public record layout is needed.

For strict writer checks use the existing push, hold and shift wrappers.
The release adapter calls la_child_append, la_child_prepare and
la_child_shift with strict false, as Rust omits writer debug assertions.
la_child_replace_at takes a wide index. Status 7 identifies an inline
bounds panic, 8 a chunk offset panic and 9 a missing chunk. Apply the
reported hold events before unwinding. An index below four on a nonempty
inline list can write a spare slot without increasing its count.

The formatter entry points with the _flags suffix accept the raw numeric
flags, alignment, width and fill described above la_lane_pad. Reserve
320 + 16 × width bytes for each step. The compact and pretty helpers
still work with 320 bytes.

## Child lists past their stored children (round 4)

Rust's clone_prefix(len) shares the first len/32 chunks whole. When len
is a multiple of 32 past the end it returns a list whose len() exceeds
its stored children: the last shared chunk is short. K now keeps that
shape. Every read uses each chunk's own count (word 3 of the chunk), so
get, Index and IndexMut find a gap where Rust does, iteration skips it,
equality and hash compare chunk lengths, and the formatter walks stored
children by ordinal. A Many list still has 1+(len-1)/32 links.

ABI changes for callers of the lists adapter calls:

* Lookups (view ops 6 and 8) return the stored ordinal plus one, or 0.
  View op 10 returns a chunk's first ordinal. The view index, the
  chunk_same index and the shift start are u64: K refuses indices past
  u32 itself. with_hint clamps its hint to 65535 in K.
* clone_prefix (op 9) takes the full u64 length. Status 10 is Rust's
  range-end panic with the end and the directory length in events[0]
  and events[1]. Status 4 returns a held partial list in the state with
  its events: apply them, drop the list as an ordinary writer, then
  panic with "a child".
* replace status 7 and 8 and shift status 11 leave the backing length
  and offset (shift: start offset and chunk length) in the two event
  words after the reported events. IndexMut checks with op 16 and writes
  back with op 14. Both return the ordinal; status 8 is a gap.
* The release cursor length is the full u64 state word. A release build
  wraps it below zero as Rust's usize does; a debug build returns status
  12 (attempt to subtract with overflow). Status 8 is the index past the
  remaining links, with both numbers in events[0..2]. Chunk owner counts
  wrap the same way: la_lists_chunk op 4 is the debug release, which
  returns 2 instead of wrapping below zero.
* Drop of a held chunked list retires it only when its first chunk names
  an arena, as Rust reads the arena from that chunk. A release-build
  push onto an unheld list leaves it unnamed and the list retires nothing.
* A push at a chunk boundary onto a shared directory marks it held before
  refusing with status 6, as Rust does; the adapter publishes that before
  the panic so the unwinding drop retires the list.

## Recorded ABI calls (round 4)

With `LISTS_ABI_TRACE=<file>` the generated binding appends one record per
K call: the entry, every argument (memories as slot loads, other slices
sparse, scalars as varints), the result and FNV-1a digests of each edited
slice and memory. Calls on a memory above 4,096 words, or on a slice above
the replay's buffers, are left out and the memory's slot is dropped. A
zero-length record starts a chunk in which every slot is empty, so each
test of the replay starts from a chunk start. `LISTS_ABI_CAP` bounds the
bytes kept per entry and process. `LISTS_GROWTH=<words>` makes the adapter
grow its buffers by that many words instead of doubling, so allocations in
K meet a full memory; only traced runs set it. The K side is generated from
the `pub fn la_lists_*` signatures in probe, lane_abi and child_abi.
