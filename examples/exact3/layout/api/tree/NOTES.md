## For the lead

No shared changes needed. The tree child cursor uses a u32 slice with
two header words and three per frame. Use a five-word inline array for
measured walks. Keep a nine-word u64 text checkpoint only for raw walks.
A request returns 0 for done, 5 for own text or 6 for child lookup, and
writes the key and child ordinal. Step returns 1 for progress, 2 for
a child, 3 for anonymous text and 4 for a retry with more capacity.

Join vendor/base/002/text.lsrk once if other groups later request the same
base validator. K stores edit state in m (header and rows) and h (word
allocator), both Slice[u64]. la_simple_tree_new initializes the pair.
Use at least 24 + 56 * slot_capacity words for m. Set m[11] to zero after
consuming crossed and m[7] to zero after draining removed. The caller
must preserve both prefixes until consumed. Pass local=true for the
Rust _local forms. Size the crossed loan for the old prefix plus twice
the current slot count. Prepare and freeze side tables in h first.
