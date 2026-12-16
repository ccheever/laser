# Triangle mesh ownership

The shape owner publishes a P3Mesh after all tables seal successfully.
A loan of its numeric store lasts one query. Offsets are zero-based.
The builder retains temporary storage only for the duration of seal.
On refusal the caller discards the unpublished store and scratch.

| Rust surface | K entry or type | Owner |
|---|---|---|
| TriMesh3D, Node | P3Mesh, P3MeshView, p3_mesh_directory and eight-word bounds nodes | Sealed data in the shapes table |
| TriMesh3D::seal | p3_mesh_seal | K validates each input and builds normals, incidence, adjacency, planar clusters, feature masks, projection limits and bounds tree |
| TriMesh3D::topology | p3_mesh_topology, p3_mesh_vectors | The Rust lifetime borrows the vertex and triangle spans K publishes in saved order |
| TriMesh3D::triangle_clusters | p3_mesh_clusters | K writes cluster numbers into a caller loan in triangle order |
| Data::{shape,encode,decode} | p3_mesh_shape, p3_mesh_write, p3_mesh_read, p3_mesh_encode, p3_mesh_decode | Schema and codec belong to the geometry layer. Decode must seal before publishing |
| canonical, plane, support_plane | p3_mesh_canonical, p3_mesh_origin, p3_mesh_axis, p3_mesh_support_plane | Read the sealed cluster and representative |
| intersects, covers | p3_geo_intersects, p3_geo_covers, p3_mesh_shadows, p3_visit_axis | Geometry borrows the placed frame and mesh store |
| regions | p3_sweep_scan, p3_region_offer, p3_mesh_pick, p3_region_visit | K enumerates and selects axes and witnesses. The caller owns the rank and visit callbacks |
| query_triangles | p3_mesh_next_leaf, p3_visit_triangle | K walks the tree in order. The caller consumes a triangle before resuming |
| unit_normal, admits, contact | p3_mesh_normal, p3_mesh_resident, p3_mesh_incident_at, p3_owned_mesh_contact, p3_owned_source_contact | K owns per-query contact arenas and charges visits on success |

The table is the contract. See coverage.csv for the current boundary.
No private redefinition of P3Mesh. The join needs GMV3 and the wide
point operations from physics-core. Run ./check.sh in this directory.

## Sealed word layout

The K entry receives a count pair and two packed triple arrays, XYZ
binary32 words and vertex indices. K computes the store and work sizes.
For n vertices and t triangles they are 12 + 4n + 33t and 6t u32 words.
Counts, plane epsilon and bounds precede the vertex and triangle spans.
The incident table holds n+1 offsets followed by 3t triangle indices.
Root, representative and span arrays have capacity t. Only the reported
cluster prefix is valid. A node holds its two corners, the index after
its subtree and the triangle index or 0xffffffff. Span starts count words.
Consumers must acquire a view only on seal success.

| Status | Meaning |
|---|---|
| 0 | All tables sealed |
| 1 | empty triangle mesh |
| 2 | nonfinite scalar |
| 3 | triangle index |
| 4 | triangle area |
| 5 | nonmanifold mesh edge |
| 6 | mesh winding |
| 7 | malformed input loan |
| 8 | insufficient caller storage |

## Running the checks

From this directory use the toolchain and pinned Rust tree described in
[PLAN](../PLAN.md). The check takes LASER, LASER_LEAN_CHECK,
LASER_CACHE_DIR, CARGO_TARGET_DIR, RUST_TREE, EXACT3_PIN and K_PIN
(or LASER_PIN) from the environment. P3_BUILD may override the scratch
directory. The scripts run Cargo offline with the lock file.

| Command | Work |
|---|---|
| `./check.sh` or `./check.sh integrated` | Rebuild, compare, run both Cargo trees and the runtime fault controls, then write evidence.json and integration.json. The gate requires matching test names, statuses, totals, diagnostics and fixture bytes. All focused and dependent runs must pass. |
| `./check.sh verify` | Lean, Wasm, native, three-arm table and codec replay, generated decoder streams and a fresh Rust harvest. Writes verification.json. |
| `./check.sh seeds` | Rerun the targeted K faults. The default check reuses the receipt only on matching production, harness, vectors and pins. |
| `./check.sh sweep` | Check source, join, driver, vendor, compiler and vector hashes. Run kmutate only on changed files with a Wasm fast stage, at most 40 edits and two workers. |
| `./check.sh bench` | Compare sealing and cluster enumeration and write raw samples to bench.json. |

## Query walk

Pass the four placed binary64 vectors of the geometry frame to the
mesh query. Start the walk at node zero. Each call to
`p3_mesh_next_leaf` returns three transformed corners and the next
node. K passes the corners to p3_visit_triangle in winding order.
The returned P3PartVisit carries the nine binary64 coordinates.
An exhausted walk returns a false triangle flag and zero continuation.
The same path feeds the mesh branch of p3_query_parts. The tree skips
disjoint subtrees and allocates no candidate list.

The shared P3MeshView references the full shape table. For vertex
admission p3_mesh_resident reads absolute incident ordinals through
p3_mesh_incident_at and checks support in the selected mesh range.
Contact can also receive unpadded working tables. Those and transient
source patches use the local K span when a full view cannot open.

Coverage and sweep ranking use a single shadow walk. Each triangle
edge and projected segment difference yields one P3ShadowAxis.
Only edges of the other convex request two orientations from
p3_visit_axis. Ranking preserves the emitted order and duplicates.
Coverage stops on its first separating axis.

## Saved topology

The game-data provider supplies the scalar readers, count checks, FNV
identities and shape-node encoding. The spatial provider supplies box
intersection. Mesh owns schema construction, the two growing lists,
validation and sealing. The caller loans a packed table and a store and
work range as for seal. Only status zero publishes data. Code 1 marks
an incomplete primitive. Code 2 with reason 3 rejects a bad count and
reason 0x5033 means "invalid sealed topology". Code 8 requests a larger
unpublished loan. Encoding returns the cursor after the two lists or
GD_NONE on insufficient space. The generated decoder check includes
nonzero starting cursors, trailing bytes and malformed inputs.

The integrated game/data Reader and Writer lend at most 4 KiB at a
time. P3MeshInput records both list counts, outstanding words and
the distinct error and consumption offsets. K checks each count
against the remaining u64 byte length. On a short word the cursor
stays before it and the error points to the end of input. The native
decoder hands packed words to the same K seal as the public constructor.

## Integrated boundary

The mesh-only join exposes the seal, codec and topology functions.
The exchange files and transfer.lsrk also require geometry and
terrain. The [extension builder](oracle/transport.py) resolves imports from shared/
once, using the lead's join for the private records and the existing
rotation, convex, mesh, geometry, bodies, broad and terrain providers.
No vendor code is forked.

* `p3_mesh_directory` reads the table sizes once and fills the typed
  P3MeshView slice in shape order. `p3_mesh_publish` selects a shape by wide ordinal, opens the range,
  checks cluster roots and binds the view. The external game/data
  handle keeps the immutable bytes alive across all callbacks.
* `p3_mesh_placed_frame` borrows the selected frame. The K contact
  provider resolves each part against its cluster count, owns growth
  and charges accepted visits once. `p3_mesh_snapshot` publishes a
  reduced patch with points in witness order. Source support faces
  use terrain's separate transient store.
* K enumerates local triangles and directions. The calling search
  supplies its grant for each direction. K retains the selected
  rank across clipping retries and updates the visit bound across
  triangles. Rust delivers callbacks and resizes ABI loans.
* K writes GMV3 rows. Rust converts the vertex rows once for the public
  borrowed slice of game/math Vec3. Production triangle triplets borrow
  the word store directly. Only cfg(test) copies normals and indices for
  private field access. Rust supplies the in-memory Data field names.
  It retains the game/data owner, byte reader, writer and World.
  No Rust mesh algorithm is linked into the integrated replacement.
  The older seal-only install helper remains available to provider
  checks that still expect the private Rust field layout.

All original Cargo tests stay unchanged. [The overlay](oracle/overlay.py)
replaces the entire mesh module in a disposable workspace. The recorder
runs last, independently on each side. The runtime controls compile a
second pair of copies with the same observer and modify only generated
bindings for the negative runs. The runner derives the 28 calls from the
installed adapter and requires an observable change when each is
skipped or its output corrupted after the call. The stock observer
serves as the Rust substitution control for each call.
A Wasm ABI check calls p3_mesh_resident with a valid view and four
invalid loans. It distinguishes a contract violation on an empty view
from a bounds trap after entering the function.

Scaffolding comprises 809 lines of Rust observers and drivers, 326
lines of local Rust adapters including the seal-only projection, 664 K
test lines, 136 JavaScript lines and 1,210 Python lines in oracle/.
These counts exclude borrowed providers and generated bindings.

The source is partial because the retained word loan has u32 positions.
See [the reproducer](repro/mesh.lsrk), [notes](NOTES.md) and
[research](research.md) for the limit and the two stock save failures.
