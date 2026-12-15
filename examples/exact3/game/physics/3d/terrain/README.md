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
additional sweep keys. Its callback feeds an unsorted list with
duplicates and out-of-range ordinals to the filtered walk.
