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

For typed rows gc_pages_blocks_new takes the concrete size. Use the
same word loan and gc_paged_map_clone to keep a version. The typed
root stores its width in descriptor word six. Do not use directory
ticket allocation on that root. Keep one typed binding per block,
retaining them at clone. A write reply of 4 requests extra pool pages
before retry. A reply of 2 adds a new binding, 3 copies one binding
and 1 reuses it exclusively. On a tail take consume the cell before
dropping any binding named by trim. Pass 23 zeroed u32 cells for the
paired walk. Kind 2 is the final leaf and kind 0 is the end without
a leaf. Pass 53 zeroed u64 cells to include child edge visits in the
hash walk. gc_pages_blocks_drop returns the number of retired nodes.

## For the lead

No shared declaration request. The local retained tree for typed game
loans is in blocks.lsrk, with the existing word pool. Consolidate the
typed storage contract with Store when its retained owner lands.

At integration 57ddbe47c, the production join still contains two Tree
uses of the old return type of gc_pose_compositions. The 119-file join failed native verification
with LSR0105 at joined.lsrk:11839. In tree/batch.lsrk:114, bind the
GcPoseCount result, handle its overflow flag before publication and
assign its count to r.compositions. In tree/frames.lsrk:57 the initial
count is zero. Convert the result's count field to u32. Pose already
provides both fields. These sites belong to Tree.

The fresh Pages check records both profiles and preserves a nonzero
exit for either full suite failure. Development needs Bun 1.4.5 or
newer. Release fails the unrelated column copy audit on stock Rust
and on the adapter. The independent reproduction is oracle/reference.sh.

The coverage audit found all 13 Pages paths in both core/coverage.csv
and pages/coverage.csv. The former still has the older rung 3 claims.
Please keep the 13 authoritative rows in pages/coverage.csv and make
the aggregate a build output. Both oracle/join.py and oracle/ledger.py
currently consume the root table, so change those readers together.
The Pages ledger contains exactly the GROUPS.tsv assignment.
