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

## Joint3D and JointImpulse3D

Vendor [joints.lsrk](shared/joints.lsrk). The
[commit example](shared/check_joints.lsrk) imports PcJoint3D,
PcJointRow3D and PcJointImpulse3D.

* `pc3_joint_new` initializes distance constraints. Set both anchors,
  coefficients and optional warm impulse on the returned value.
  `pc3_joint_put` stores or replaces by full entity key. Equal endpoints
  or insufficient growth capacity return false without a write.
  `pc3_joint_find` gives the slot for the P3JointLink value column.
* `pc3_joint_reseed` intersects sorted retry and known u32 indices and
  marks matching rows. `pc3_joint_seed` returns zero on a clear,
  a reseed or an absent impulse.
* `pc3_joint_commit` accepts an ordered deletion slice and solver-order
  impulse writes. Bad keys, repeated deletes or writes to a deleted
  joint return 0xffffffff before any edit. The result otherwise counts
  bit-different or newly present impulses after zero normalization.
  The owner applies successful deletions to its incidence and World
  directories in the same order. Reacquire shifted value slots.

## SavedPairs and Owed

Vendor [saved.lsrk](shared/saved.lsrk) with manifolds.lsrk. See the
[refusal and retry example](shared/check_saved.lsrk). The existing
`owed.lsrk` codec remains the wire format.

1. Create PcSavedPairs and PcOwed3D with `pc3_saved_new` and
   `pc3_owed_new`. `pc3_owe` inserts one index into either sorted
   Arena[u32] of edited or target-only rows. Pass classified marks.
2. `pc3_saved_loan` acquires live and optional prior roots together.
   Pass separate directories even on initial acquisition. Keep all
   associated touching, baseline and manifold columns immutable.
3. `pc3_saved_refresh` merges the sorted touching and manifold keys
   and compares metadata. Touching entries have parts 0xffffffff00000000.
   Pass an empty Arena[PcPairChange]. Apply its staged incidence
   events only after successful validation. Baseline keys are validated
   separately. Allocation or validation failure discards the whole batch.
4. Call `pc3_settle` before publishing or abandoning the attempt.
   True means both roots were returned. Accepted attempts advance
   the revision and consume both pending sets. Refusal with a prior
   revision preserves both sets at that revision. Initial refusal
   drops incremental marks for a rebuild. Discard the staging arena.
