# Physics core exports for spatial physics

Vendor the named files from `game/physics/core/shared/` as siblings.
These public names, argument labels and record layouts are fixed.
Use a new name for a different layout. Import each type directly from
its defining module, including the records nested inside a row.
The consumer owns each arena within the invocation. The corresponding
`check_*.lsrk` is a runnable importing example, not a dependency.

Entity keys use the same unsigned order as EntityKey and P3MapSlot.
The index occupies the high 32 bits and generation occupies the low
32 bits. Swap halves when crossing from P3BodyRow.id. Index-only
columns are explicitly u32. A lookup returns the current arena length
on a miss. Do not retain a slot across an insertion or removal.

## ManifoldMetas3D and ManifoldImpulse3D

Vendor [manifolds.lsrk](shared/manifolds.lsrk). See the
[reader and writer example](shared/check_manifolds.lsrk).

* Create a PcManifoldMetas3D root with `pc3_map_new` per sorted
  Arena[PcManifoldRow3D]. Each row pairs PcManifoldMeta3D with
  PcManifoldImpulse3D at the same PcManifoldKey. `pc3_key` packs
  subshapes in low-collider then high-collider order. `pc3_order`
  returns 0, 1 or 2 for less, equal or greater. `pc3_face` creates
  a retained face with no points or impulses. Each feature stores two
  u32 names, first in the high half. Reserved bytes use low byte first.
  Impulse columns n, u and v correspond to jn, jt1 and jt2.
* `pc3_map_loan` grants a validation ticket or returns zero if busy
  or exhausted. Use `pc3_sorted_reader` with the ticket and last
  slot as hint. A stale hint falls back to search. An invalid ticket
  returns a miss. Release each live or prior root with
  `pc3_map_release` before committing. Do not copy a root to acquire
  a second writable handle to the same arena.
* `pc3_insert_hinted` refuses a held root, bad endpoints, more than
  four points, or unavailable growth with 0xffffffff. Otherwise its
  return mask has bit 0 for metadata changes and bit 1 for impulse
  changes. `pc3_meta_same` uses float equality. `pc3_impulse_same`
  compares all twelve words by bits. `pc3_map_remove` deletes both
  halves. Revision changes once per actual write. Stage a batch in
  a separate root when the caller needs rollback across multiple writes.
