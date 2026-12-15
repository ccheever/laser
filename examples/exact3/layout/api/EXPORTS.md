# Stable K modules for layout API consumers

Copy each module and its named imports as siblings. Import the records
you name directly from their defining file. A changed record layout will
get a new name. The files ending in `_tests.lsrk` are consumers only.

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
