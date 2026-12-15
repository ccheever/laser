# Joining pages

Append [join](join) after the base prelude in GROUPS.tsv order. The
group uses the existing gd_hasher, gd_hash_bytes, gd_finish and gd_fnv1a.
No shared declaration changes are needed.

For a numeric map use gc_pages_create with a zeroed word pool, then
gc_pages_fork to retain a version and gc_pages_drop to release it.
A GcPagedMap value alone does not acquire a reference. Lend the same
pool on each call. Grow only between calls, preserving its prefix.
Treat paths as private temporary values. No reader path may outlive
its loan. The canonical layout codes are 0 for u32, 1 for biased i32
and 2 for index followed by generation. Use a separate root per layout.

The scratch integration uses generic Rust keys and actual store row
loans. The local K row store is scalar. See [research](research.md)
before using it for world work counts. The store group's current
directory and cursor helpers lack the typed PagedVec row owner.

## For the lead

No shared declaration request. At integration d45a2a5d3, the full
production join still contains two Tree uses of the old return type
of gc_pose_compositions. The 110-file join failed native verification
with LSR0105 at joined.lsrk:11235. In tree/batch.lsrk:114, bind the
GcPoseCount result, handle its overflow flag before publication and
assign its count to r.compositions. In tree/frames.lsrk:57 the initial
count is zero. Convert the result's count field to u32. Pose already
provides both fields. These sites belong to Tree.

The fresh Pages check records both profiles and preserves a nonzero
exit for either full suite failure. Development needs Bun 1.4.5 or
newer. Release fails the unrelated column copy audit on stock Rust
and on the adapter. The independent reproduction is oracle/reference.sh.
