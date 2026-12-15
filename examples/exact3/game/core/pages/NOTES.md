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
before using it for world work counts. The store group's paged
provider was pending at integration revision a4758abd.
