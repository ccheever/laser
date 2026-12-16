# Source facets and mesh windows

The source loan starts with the number of visible faces. Each face
stores three points and seven pairs of feature ordinal and exposure.
For each corner a flag and a count give the optional point across its
edge and the number of points in its fan. The points follow in that
order. All scalars use binary32 words.

Call p3_source_layout before allocation. A successful layout gives
the store size in words and a face count. Lend twice that count for
sorting. Only a zero result from p3_source_patch publishes the store.
Status 4 rejects a zero-area first triangle, 7 a malformed loan, and
8 a capacity shortfall. The producer must supply a nonempty, finite
coplanar patch within the grid fan limit. The direction solver uses
the original 16-cut bound.

K uses the regular mesh layout. Real vertices come first. A ghost has
a triangle whose first two indices repeat the original corner. Its
last index points at the opposite point. Only visible triangles
enter the tree and bounds. The projection compares each field in
ordinal order, padding the unused rows in the mesh store with zero
and repeating the last incident offset for vertices without a list.

p3_local_xz computes the inverse in binary64 from the actual binary32
basis. A client index enumerates cluster ordinals in this window. K
tests each candidate, merges repeated path bounds, sorts selected
ordinals and resumes the cold walk by lexicographic lower bound. A
plain walk uses a row-major product and a 64-bit resume position.
The adapter retains the registration, index, saved pair key and
the world transaction. Its callback feeds an unsorted list with
duplicates and out-of-range ordinals to the filtered walk.

Source contacts on the reverse side negate the previous normal before
the test and flip the final witnesses afterwards. On a rounded
feature, a clamped response normal cannot certify approach beyond
the slop. Clipped faces keep the original incident vertex ordinal
when world rounding made the point coincide with it. The retained
polygon belongs to a single response normal.

Extra sweep keys use three 64-bit words. The first two encode low and
high entity index and generation. The last stores the two subshape
indices. K searches both the fixed sweeps and the growing extra list
before insertion. The selected range excludes adjacent generations.
The retry observer makes the same discovery twice and checks the
returned growth flag and ordered pairs both times.

## Ordinary pair walk

The adapter loans two frames and their sealed stores to p3_ordinary_walk.
The K cursor survives in the Rust iterator and p3_walk_next performs
every advance. K also answers cold and rediscovery and chooses the plan
for prepare and record. In the ordinary implementation neither operation
has side effects. The fields implementation still needs an index loan.

The first adoption run used 85 targeted edits. The additional empty-store
and ordinal checks in walk-extra.json used the last two edits in
oracle/mutations.tsv with the same production and all 837 input vectors.
The normal group check runs all 87 together.

The source contact adapter passes the direction and mesh request to
`p3_owned_source_contact`. It no longer resizes contact buffers in Rust.
The differential compares the patch, visit count and triangle count
with the slice entry and checks refusal before a retry can publish.
