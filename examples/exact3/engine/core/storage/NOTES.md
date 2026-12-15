# Storage

The session allocates a unique, nonzero pool id and one `Arena[CorePoolCell]`
per `CorePool`. A handle carries the pool id and a reused slot index.
Clone with `core_handle_retain`. Consume once with `core_handle_take_sole`
and dispose of any returned value outside the edit loan. Callers must
never keep a consumed handle. A word payload can index a typed owner.
The owner still has to dispatch destruction for those payloads.

`./check.sh` harvests the public APIs through an unmodified exact-core
build and the private APIs directly from their Rust module paths. Only
the pool and its Pages dependency are exercised from the private slot
module. Journal signatures are unreachable. See `evidence.json` for the
test inputs and mutations. A contiguous arena can retain its capacity
until the owner is destroyed.

## Native word pool

Use `CoreWordPool` with the native paged provider to release the backing
allocation on `give_back`. Open once with a fresh nonzero pool id. A put
returns zero on refusal. Otherwise the token holds the id in the high
32 bits and the slot in the low 32. Keep one token per acquired reference
and discard it after release, even when the last reference remains with
another caller. A slot may be reused immediately. Use a nonempty output
loan for `read` and `take_sole`. An empty loan leaves the token live.
Only the final release returns true and writes the word. The return
from `give_back` counts issued slots after the operation.

The paged build projects the three required declarations from the
common file and uses the same shared implementation. Keep the owner
last in `join.txt` so the storage replay can append a private refusal
method before its tests. The native page probe uses the unmodified
production owner.

## For the lead

No changes requested.

## Persistent directory

Use one `CoreDirectoryStore(free: 0, available: 0)`, one empty
`Arena[CoreDirNode]` and an empty `Arena[u32]` for links per forest.
Initialize roots with `core_directory_default()`. Clone before retaining
a snapshot. Keys and payloads are u64. A get returns `CoreColumnRead`.
Put and remove report allocation success. Replacement through
`core_directory_get_mut` also returns false for an absent key.
A cursor borrows a 241-word u32 stack. The id returned by
`core_directory_next` is one-based, with zero at end. Consume a root
with `core_directory_drop_start`, then call `core_directory_drop_next`
until top is zero. Release the returned value before yielding on
`walk.checkpoint`, including a final checkpoint with an empty stack.

## Persistent ordered map

Use `core_ordered_default()`, a forest-wide empty `Arena[CoreOrderedNode]`
and `CoreOrderedStore(free: 0, available: 0)`. A record copy borrows the
root. Use `core_ordered_clone` for ownership, then `core_ordered_drop`
on each owned root. Compare roots only within the same forest.
Insert and remove return `ok` for allocation success and `changed` for
a change in membership. Lookups and cursors return a one-based node id
or zero. A cursor holds a 64-word stack loan until the iteration ends.
Use unsigned order-preserving word keys and payload words or indices.

## Wire records

The decoder borrows a `CoreTypeDesc`, an `Arena[CoreFieldDesc]` and an
immutable input byte slice. The fields span selects descriptor entries.
Validate before any `core_record_view_fields` call. Keep the same input
alive throughout the view. Decode appends to an `Arena[CoreFieldValue]`.
Bytes and UTF-8 fields refer to spans within that original input. Integers
use raw little-endian bits. Encode accepts one value per descriptor, a
payload slice loan and a mutable destination slice. A short destination
is untouched and the result gives the number of additional bytes needed.

## Index and byte tables

Allocate `core_index_store()` and four empty arenas per forest, for
`CoreDirNode`, u32 links, `CoreIndexEntry` and u8 keys. The index's
directory maps the seeded hash to a collision chain. Copy a root with
`core_keyed_index_clone` and consume it with `core_keyed_index_drop`.
Work counts include hashed bytes, directory requests and probes.
The clone retains each collision head, so writes can split a shared
chain without exposing the edit to an earlier root.

A successful `core_keyed_index_value_mut` returns the prior value and
the one-based `entry` of the exclusive replacement. A caller that lends
the word to a host may finish the write through that entry before the
next operation on this root. Never keep an arena address during that
loan. Other roots may grow the same arena. An erase, refusal or miss
returns zero in `entry`.

`core_byte_table_new` returns the status in the table record. Give
the table its own index arenas, a u32 free stack and a u8 row arena.
A lookup result holds a byte offset within that arena. The stride
rounds up to the requested alignment. The interface does not expose
a physical pointer. Use `core_byte_table_copy` for an exact-length
destination. Delta encoding appends to a separate u8 arena.

The three-arm inputs and additional native cases are listed in
[evidence.json](evidence.json). Index, descriptor and directory traces
run in full on all arms. The large pool, ordered map and table traces
use generated native bindings. The storage paths remain partial at rung 2 because
the session still supplies Rust typed ownership, async scheduling and
physically aligned borrows.
