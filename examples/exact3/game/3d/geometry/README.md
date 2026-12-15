# Procedural geometry

The lead claimed these seven paths in a041078e2. Visibility depends on
geometry, and five further groups depend on it through visibility.
This table defines the interface before implementation.

| Rust item | K interface and lifetime |
|---|---|
| Vertex, new, colour and LAYOUT | G3Vertex, g3_vertex_new, g3_vertex_colour and g3_vertex_layout. Six binary32 words and a little-endian RGBA8 word |
| Shape, empty, push, quad, sizes | G3Shape describes two borrowed spans. g3_shape_empty, g3_shape_push, g3_shape_quad and g3_shape_sizes own construction and validation |
| Shape::bounds and bytes | g3_shape_bounds returns G3Bounds. g3_shape_bytes writes 28 bytes per vertex into caller storage |
| Shape::cuboid and plane | g3_shape_cuboid and g3_shape_plane emit oriented faces |
| Shape::sphere, cylinder, capsule, cone, ring and torus | g3_shape_sphere, g3_shape_cylinder, g3_shape_capsule, g3_shape_cone, g3_shape_ring and g3_shape_torus own seams, normals and triangle order |
| Shape::beveled_cuboid, wedge, gable_roof, arch | g3_shape_beveled_cuboid, g3_shape_wedge, g3_shape_gable_roof and g3_shape_arch |
| Shape::extrude_polygon and lathe | g3_shape_extrude_polygon and g3_shape_lathe borrow ordered pairs and scratch space |
| Shape::grass_tuft, boulder, canopy, ribbon | g3_shape_grass_tuft, g3_shape_boulder, g3_shape_canopy and g3_shape_ribbon own generation, refinement and frame transport |
| MAX_HEIGHTFIELD_VERTICES, HeightfieldError | g3_shape_height_limit and G3HeightfieldError. Error tags follow the Rust declaration from 1 through 7. Zero signals success |
| Shape::try_heightfield_bounds and heightfield | g3_shape_try_heightfield_bounds and g3_shape_heightfield validate before any sample. K requests each height in order. The caller invokes its closure and returns only the sampled bits |

The shape owner sizes and fills two contiguous loans. G3Shape offsets
and counts are in vertices and indices. A vertex takes seven words.
Index values are local to the shape. The caller retains published spans
until upload or release. Temporary rings, triangle order, samples and
normal accumulators belong to the current builder. No pointer is kept
between calls. The adapter translates the public Rust types, supplies
storage on request and returns typed buffers or the selected error.
See coverage.csv for what has actually run.

## Primitive publication

Use g3_shape_plan with kind 0 through 7 for cuboid, plane, sphere,
cylinder, capsule, cone, ring and torus. In order, supply the float
argument words, padded with zeros to three, then the segment counts
padded to two. Success returns vertex count in completed and index
count in remaining. Status 1 refuses a size, 2 the radius ordering,
3 the turn count, 4 the torus counts and 5 an unknown type. Supply the
two sized loans to the corresponding builder. An invalid or short call
returns an empty shape without publishing a partial mesh.

### Heightfields

The caller lends ten words to g3_shape_try_heightfield_bounds or
g3_shape_heightfield. On success words 7 and 8 give the required
vertex and index capacities. The sample buffer needs one word per
vertex. Iterate g3_shape_height_next and g3_shape_height_accept using
the requested coordinates and index. A rejected sample stops the
build. After the final acceptance g3_shape_height_finish computes
finite differences with the requested minimum span, normals and triangle indices.
The sample callback stays with the caller.

### Architecture

Use g3_shape_arch_plan with kind 0 through 3 for beveled cuboid, wedge,
gable roof and arch. The four dimension words follow the public method
order. The last argument is the segment count for arches. For lathe and
extrusion g3_shape_profile_plan takes the flat coordinate words. Pass
the turn count for a lathe or half-height bits for extrusion. An extrusion
also borrows one scratch word per point for the active polygon order.
It stores the maximum outputs in the plan. Only the returned spans are
published, since short sides and stalled ears need fewer vertices.
Counts above the available u32 word range get a storage error. A single
vertex loan can hold at most 613,566,756 complete vertices.

### Grass and displaced meshes

g3_shape_organic_plan takes a kind (0 grass, 1 boulder, 2 canopy),
radius bits, height bits and a count. The count denotes blades,
subdivisions or lobes respectively. Grass publishes both sides of
each blade. Boulder and canopy share a welded icosphere. At most
480 different edges enter one subdivision pass and 642 directions
are live at peak. The builder uses the destination normal words for
the area sum, keeps the unit directions for degenerate faces and
publishes only after the last normal is complete.

### Ribbons

g3_shape_ribbon_plan consumes XYZ triples and the half width and
thickness bits. It checks all segment lengths before checking for
reversals. Success gives maximum vertex and index counts, plus the
scratch length in detail. Scratch uses 37 words per segment. The
caller supplies all three loans to g3_shape_ribbon, which returns
the actual counts after rejecting degenerate faces. Only status zero
publishes a mesh. Status 1 rejects the point count, 2 the dimensions,
3 nonfinite input, 4 a duplicate, 5 a reversal and 6 the buffer sizes.
Status 7 indicates no triangles, 8 a nonfinite vertex and 9 a bad normal.
The duplicate, reversal and normal errors carry the failing index in
detail and the measured float bits in completed.

Run `./geometry/check.sh bench` for eleven paired samples of allocating
and generating 96 boulders. The stock word path includes packing typed
vertices. The separate typed path stops before packing. Each K call
uses the returned plan to allocate its word loans. All words are
compared before timing. See [the raw measurements](oracle/bench.json).
