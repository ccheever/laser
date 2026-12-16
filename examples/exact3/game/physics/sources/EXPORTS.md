# Physics source modules for 3D

These K modules use fixed public record names, fields and function
signatures. Vendor the listed files together without renaming them.
Import every record directly from its defining module. The caller owns
the arenas. Proxy numbers are indices in one live gather, never pointers
or saved identifiers. Keys use the P3ProxyRow convention, with the entity
index low and generation high. Keep the pair orientation supplied by
physics-core. Swap the two words of a key from a comparison-key table
before using it here.

## Ground and Terrain

Vendor `shared/ground.lsrk`, `shared/paths.lsrk` and `shared/saved.lsrk`.
Only the latter two import ground. None needs the private source join.
For a usage example import the same symbols as the matching check file.

| Surface | K contract |
| --- | --- |
| Ground state | `ps_ground_create` returns a clean PsGround. Keep it across retries of a step. The caller supplies its scratch charge. Use empty arenas and no discoveries for ordinary ground. |
| Bases and roots | `ps_terrain_store` inserts or replaces a PsTerrain by full key. Motion 0 is stationary, 1 a changed advance, 2 a jump. `ps_terrain_find` returns the length on absence. `ps_ground_base` prefers the terrain proxy to the supplied ordinary slot. `ps_ground_root` finds the first matching root index or 0xffffffff. `ps_ground_reserve` extends the solver slot table through the last sorted required index and rolls back failed growth. |
| Motion | `ps_ground_pending` includes invalidations and movement. `ps_ground_discontinuous` looks for a jump at either end. A nonempty terrain arena requires a swept pass. |
| Discovery | Call `ps_ground_candidate` on a live pair with its masks, part count, registered-source flag and intersection result. Zero skips, 1 requests ordinary face geometry, 2 requests a prescribed meeting. Pass each accepted region and opposite part to `ps_ground_region`. Use `ps_ground_meeting` for prescribed polygons in publication order. `ps_ground_discover` stores or updates each PsGroundPart by full PsGroundKey in sorted order. False refuses the row. Discard a failed gather before retrying. |
| Part selection | `ps_ground_select` returns PsGroundSelection. When selected is 0 use the ordinary iterator. Otherwise visit the half-open interval [first, end) of the part arena, including an empty selection. Hold the arena unchanged while using the interval. Clear it before rediscovery. |
| Resolution and merge | `ps_ground_resolve` looks up the selected full key, falling back to the two caller proxy slots and original part indices. Read left, right, local_i and local_j for geometry. Surface 0 means left, 1 right, 2 neither. The prescribed flag disables persistence. `ps_ground_logical` restores the representative patch slot. `ps_ground_merge` suppresses secondary regions. The 3D geometry merge leaves the patch points intact. `ps_ground_depth` zeros platform depth. |
| Changed paths | Project each P3ChangedPath into PsGroundBounds. OR `ps_ground_hit` across source bounds with both collision masks for the meets argument. `ps_ground_path` ignores covered or irrelevant paths (0), stores or widens one PsGroundPath (1), or refuses growth (2). `ps_ground_path_find` returns the length on a miss. `ps_ground_bound` includes the base and accumulated extension. Set right true for x86-64 and false for arm64. `ps_ground_retry` consumes the growth flag exactly once. |
| Saved rows | Use one arena of PsGroundContact for the active owners. Project saved rows using the retained names' stable far indices. Call `ps_ground_retire` for each removed key and owner before mapping. `ps_ground_contact_find` returns the length on absence. `ps_ground_map` reads the source end of interleaved feature pairs, prefers fresh metadata over retained, and retains up to four distinct far slots in first-use order. Codes 0 and 1 mean unchanged and changed. Codes 2, 3 and 4 mean missing metadata, invalid length and failed allocation. Only a change sets dirty. `ps_ground_map_rows` adds distinct owner/patch and owner/far counts plus contacts to the manifold count, writing total[0] only on success. Codes 1 and 2 mean overflow and failed temporary allocation. |

The caller still owns live lookup, geometry production and persistent
Data encoding. The shared map uses the nonzero rigid patch kind and
the two words of Patch::words in their original order. Keep each far
index attached to the same name for the duration of the gather.

## Faces, Triangle and PartFeature

Vendor `shared/faces.lsrk` alone. The four tests in
`shared/check_faces.lsrk` show how to borrow the feature and ghost
tables. Keep the tables and triangle arena alive and unchanged while
reading a published group.

1. Use `ps_faces_create` with the full collider key, both rigid patch
   words, saved patch slot, platform flag, current triangle length and
   initial ghost point offset. Publish complete groups with
   `ps_faces_store`. `ps_faces_find` searches by collider generation
   and both patch words and returns the arena length on absence. An
   edit cannot reassign a saved slot.
2. A PsTriangle contains three binary32 PsSourcePoint values, a
   three-bit neighbor mask, three fan lengths, a ghost offset and a
   feature offset. Its seven PsPartFeature rows are vertices 0–2,
   edges 0–2, then face. The ordinal is the saved name, with 0x80000000
   for FACE. Exposed is 0 or 1. At each corner store the optional
   opposite point before that corner's fan. `ps_faces_append` checks
   both loans and tail continuity before editing. False leaves the
   group and arena unchanged.
3. Use `ps_faces_facet` with the local facet index. Only indices below
   visible enter the contact tree. Role 0 is visible, 1 is an edge
   neighbor, 2 is a fan ghost and 3 is absent. A ghost carries its
   visible triangle and corner, with the anchor repeated in the
   first two positions. `ps_faces_ghost` returns the first ghost index
   for a corner. Read the mask and fan count to determine the extent.
4. `ps_faces_interior` gives the six nonexposed bits.
   `ps_faces_name` translates the raw feature number to its u32
   ordinal, widened to u64. The absence value 0x100000000 distinguishes
   a missing name from a valid 0xffffffff. Use the group owner,
   kind, plane and slot alongside the ordinal for saved contact identity.
