# Spatial queries in K

There are two paths. The native batch entry owns a complete index over
projected rows for one call. The integrated view uses K for geometry,
cells, membership, traversal, nearest selection and ray delivery over
reusable loans. The table gives the correspondence, including interfaces still
waiting for the engine. Function names use the prefix `game_space_`.
See coverage.csv for the evidence and remaining work per file.
For the stable public K record and its loan operations, see
[EXPORTS.md](EXPORTS.md).

| Rust public API | K counterpart | Owner |
|---|---|---|
| Extent.half, Layers.0, Layers::ALL, Offset.0, list | SpaceComponents and project, default mask 0xffffffff | world, optional offset |
| Grid::{CELL,COARSE,OFFSETS}, register, offsets | SpaceIndex size, coarse, offsets and register | checked world configuration |
| Spatial, of, Spatial::rebuilt_equals | SpaceIndex and set. Full rebuild comparison remains Rust | world publishes derived view after marked rows |
| Capability name, checkpoint, restore, save, load, checkpoint_cost, as_any, as_any_mut | capability chooses actions and invalidation | Rust owns dynamic downcasts and snapshots |
| Work, work, reset_work, View::work | SpaceIndex counters for this batch. K meter requests access through a host key slot | K reports rows, moved, edits, cells, probes, laid, fallback, entries, selected, pruned, exact, crowded and crowded_cell. Remaining figures need the engine or allocator |
| Seed, inject | K inject sets the seed bits, Rust supplies the debug hook | tests alone alter behavior |
| Filter::ALL, layers, except | SpaceRequest every, mask and excluded handle | request value |
| View::reader, Reader::get, admit_world_pose, resource, query | Projected rows only. Heterogeneous reader still in Rust | world lends component values |
| Aabb min/max, Round::{Outward,Nearest,Padded}, Aabb::of, of_offset, placed | Public Aabb min/max, internal SpaceBox3 lo/hi, modes 0/1/2, pose and matrix with zero or explicit offset | value |
| Aabb::intersects, contains, View::bounds | meet, contains, bounds and view_bounds | derived entry by generation |
| Within(center,radius,filter), InBox(min,max,filter), Nearest(point,max,k,filter), RayRequest(origin,direction,max,filter), Ask::filter, touched | SpaceRequest kind, vectors, limit, k, filter, query | caller supplies immutable batch |
| View::candidates, candidates_into, candidates_each | query in candidate mode | K orders unique handles by row |
| within, within_into, within_each, in_box, in_box_into, in_box_each | query in sphere and box modes | K owns scratch and result spans |
| nearest, nearest_into, nearest_each, Near(entity,distance) | query in nearest mode, SpaceAnswer | K front owns ordered picks, candidate heap and pruning |
| ray, ray_into, ray_each, ray_first, ray_first_each, Hit(entity,distance,point,normal) | query in ray and first modes, SpaceAnswer | K clips, orders and checks narrowing |
| OverlapGrid::default, clone, neighbors, query, remove, update | SpaceEdge, neighbors, query, disconnect, retained, envelope and connect. graph_copy clones both offset stores | grid owns envelopes and both directions of edges |

## Native interface

The live ECS adapter and the direct entry use `project` to check extents, transform local offsets and half extents and
apply the all-layers default. The caller supplies the current pose or
world matrix. `batch` reads two little-endian byte slices. A 36-byte
initial row holds index, generation, mask and six f32 corner coordinates.
One 52-byte request holds a kind, two xyz vectors, optional maximum
(0xffffffff means absent), k, every, mask and an excluded index and
generation. A sphere always supplies its radius.

| Kind | Meaning | Published u32 words after the count |
|---|---|---|
| 0, 1 | Within, InBox | index and generation |
| 2 | Nearest | handle and distance |
| 3, 4 | Ray, first hit | handle, distance, point and normal |
| 5, 6 | Nearest and ray candidates | handle |
| 7, 8 | Remove or upsert the row at byte 4 | no output |
| 9 | Refit a graph envelope, row at byte 4 and margin at byte 40 | no output |
| 10 | Neighbors of the index at byte 4 | neighbor indices |

A graph starts empty and uses 9 to insert, 7 to remove, 1 to query and
10 to read edges. One edge represents both directions. The state owner
allocates rows, handle directory, cell buckets, dense slots, memberships,
free list, edges, visit stamps and selection scratch in K. Arenas drop
on exit. The output slice belongs to the caller. Only the written prefix
is committed. The progress record reports completed requests, words
written and words left. Code 1 means grid error, 2 framing or kind,
3 to 7 invalid query, 8 narrowing overflow, 9 storage refusal, 10 short
output and 11 invalid row or margin. Projection uses 12 for extent and
13 for nonfinite corners. Retry by replaying with adequate output.

## Integrated view

The engine lends component values and ordered entity handles. It retains
the revision log, generic Reader borrows, entry and spot backing storage
and authoritative save and rollback state. K chooses refresh, rebuild,
reshape and move actions. It orders marked indices, handles duplicate
rows, tests filters, and orders result pairs. Rust still drives the
shared query rounds and appends to the caller’s independent result lists.

| Integrated operation | K entry and storage |
|---|---|
| Ray delivery | `contacts.lsrk` sorts borrowed SpaceContact rows by the total order of distance bits and then by entity ID. First-hit selection uses numeric equality, including opposite zero signs. `query.lsrk` clips each offer, narrows the point and distance and builds signed normals for both query paths. |
| Occupied coordinates | `axis.lsrk` keeps sorted SpaceBin rows, requests more backing when necessary, maintains counts, compares axes and returns occupied bounds. It also repairs the reverse position of a displaced member. |
| Capability | `capability.lsrk` selects refresh, snapshot, restore, invalidation and save actions. It applies debug seeds. Rust registers the engine resource, owns its borrows and executes the selected operation. |
| Dense and sparse slots, key removal, row loan | `table.lsrk` chooses placement, growth, probe repair, order and relayout. Each place points to borrowed Members. |
| Member runs, mask order, edit cost | `member_ops.lsrk` selects the insertion point, reuse, relocation and visitor spans. The private declarations stay visible to the original Rust tests. |
| Range, fallback, ring, ray and jobs | `rounds.lsrk` clips and budgets a range, advances value cursors, orders jobs and selects which request reads a cell. |
| Nearest queries and candidates | `front.lsrk` stores the cursor and bounds. K owns sorted distance and tie pairs plus a bounded maximum heap on lent slices. A credit refusal precedes the edit. |
| OverlapGrid | `graph_store.lsrk` stores fourteen words per allocated slot, a sparse directory for all u32 IDs, a hashed cell directory, a coarse chain and size-class lists for reusable adjacency segments. K updates envelopes and edges and controls growth, visitation order and refusal precedence. At packed capacity, `pages.lsrk` indexes 16-bit pages and scans them in entity order. Rust lends storage and copies paged buffers for clones. Rust passes the selected panic to the existing delivery macro and Vec3 Debug implementation. |
| Revision, membership and masks | `policy.lsrk` consumes revision comparisons and returns the next action. It also orders and compacts row indices and checks late filters. |
| Work instrumentation | `meter.lsrk` requests registration, checkpoint, access and reset. Rust retains the key and the live work ledger. |
| Extreme-input reference arithmetic | `exact.lsrk` provides all 640 bits in twenty low-first words. A checked product accumulates one word at a time. |
| Swarm, survey, digest and terminal example | `swarm.lsrk` and `digest.lsrk` consume rolls, update coordinates, specify the survey, hash each result and format the hexadecimal line. Rust calls the engine and writes stdout. The Wasm entry currently consumes recorded words. |
| Benchmark placement, kept timings and header | `examples.lsrk` and `readings.lsrk` supply points, ratios and formatted UTF-8. Benchmark campaigns and elapsed time remain host work. |

The integrated and packed paths have different work profiles. For
example, the packed form can charge two fallback visits for two
requests on one cell. The live job path shares the lookup. See
coverage.csv for the scope attached to each rung.

## Membership and replay boundaries

`runs.lsrk` owns packed segments by layer mask. It orders the directory,
grows a segment, reshapes a box, fills a gap from the tail and saves
empty buffers for the next mask. These arenas live for a single trace.
The native comparison applies one edit at a time. The three-arm replay
coalesces contiguous operations only when the oracle reports the same
costs and no allocation or mask transition. Each insert still writes an
item. Each removal checks the identity moved into the gap. Allocation
counts describe the logical growth policy of the reference vectors.
They do not measure the allocator used by K. The main batch still
stores linked memberships and reports its own counters.

The Rust harness captures outputs before testing K. It keeps private
member operations in the original module and inserts observers into
copies of the callers under scratch. Large worlds run through the native
ABI only. No allocation, engine checkpoint or traversal cost guarantee
is inferred from equality of the answers.

## Reproduction

Run `bash check.sh` with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR,
CARGO_TARGET_DIR and RUST_TREE set. RUST_TREE contains game. Set
K_PIN or LASER_PIN to the full compiler commit. Use Rust 1.100.1. The driver uses the
system archiver, clang without floating-point contraction, the host
linker and an 8 MiB Wasm stack.

* `bash check.sh k-only` builds the static library including the test
  comparison functions without Rust sources.
* `bash check.sh` captures callers in scratch, runs parity tests and
  compiled mutants, compares the original tests and steering dependent,
  then runs additional adapter drivers. The original Rust suite runs
  unchanged before secondary test copies are instrumented.
* After the full check, `bash oracle/churn.sh` measures graph storage
  using the stock and adapter test executables in scratch. It checks
  neighbor updates, erasures, warm allocations and live bytes at drop.
  This separate measurement does not add to the integration count.
* `CHECK_PHYSICS=1 bash check.sh` also requests the optional physics
  suite. See research.md for the observed reference failure.
* `bash check.sh bench` runs the single offset-box smoke workload.
  The raw samples and limits of the measurement are in research.md.

The check compares the vendored text and number modules against the
latest published base snapshot in this checkout. It prints both matches.
The standalone build includes that snapshot and needs no Rust source.
The Wasm replay includes a captured query batch with growing arenas.
The separate Wasm digest still consumes recorded words.

The primary Rust suites run again with K bindings disabled. The count
credits a normal pass only if the same executable and test then fail at a
disabled binding. The graph control also returns default binding results
to exercise the caller's error handling. The secondary adapter runs and
two ignored steering tests are reported separately. Six additional controls
disable one entry at a time by returning its default value. The original
brute-scan test must fail for each one. A separate run uses the original
Rust contact comparator. The missing failure then identifies the bypass.
The traced bindings are checked individually across primary, secondary
and private test drivers. The index still owns
debug counter accumulation and supplies member references. K decides the
cell order, equality of queued and grouped keys, costs and pruning.

The full run writes logs, generated modules and evidence.json under
`$CARGO_TARGET_DIR/spatial-run`. The checkout stays unchanged. The evidence
records the active compiler revision and the output of `rustc --version`.
Cargo reports dependency artifacts in its JSON build output. Comparisons
accept any NaN for an expected NaN and preserve the sign of zero.

After a successful check, `python3 oracle/sweep.py pages` reproduces
the round-three sample. Use only changed file stems for later work.
The fast stage runs committed K vectors first with at most two jobs and
40 edits per file. The full check verifies the SHA-256 manifest and
recorded results in `oracle/sweeps`. See `AUDIT-RESPONSE.md` for what
the individual controls establish.

### Borrowed rows and caller-defined shapes

`bash check.sh k-only` also imports [shared/aabb.lsrk](shared/aabb.lsrk)
from a separate K consumer. It checks copying, replacement, append,
missing slots and allocation refusal in the native builds, Pilot and Wasm.
The full check adds a reference simulation with seven edits and nine
`View::bounds` reads. K projects each input pose, updates the live index
and retrieves the typed box by entity and generation. The driver forces
the two handles into a single directory chain. It compares all six
components by bits and checks that a miss preserves the caller's output.

The private lookup in [shared/view_bounds.lsrk](shared/view_bounds.lsrk)
joins the spatial index and imports the public record. It uses the
spatial row directory. Consumers with their own storage need only
`shared/aabb.lsrk`. The new replay runs separately from the Rust adapter.
To refresh the two mutation logs after changing these inputs, run
`dir="$CARGO_TARGET_DIR/spatial-run" K_PIN="$LASER_PIN" python3 oracle/aabb_sweep.py record`
after the bounds replay has written fresh vectors. The ordinary check
verifies the input and result hashes.

`oracle/contacts.sh` imports the contact record and operations into a
separate K module, checks the version 2 per-entry report and repeats
those tests in the library join. The repeated names count once. Input
keys include raw NaN payloads, both zero signs, subnormals and infinities.
The delivery driver compares ordinary float results by bits and computed
NaNs by class.

`oracle/caller.sh` harvests the four original candidate cases. K reads
the translation, scale, half extents and optional world matrix. It
constructs each caller-defined ball or point and checks its ordered
nearest results on both the candidate loan and a full scan. The two
seeded runs compare through the first wrong answer, which the normal
implementation must reject. This covers a closed reader projection.
Generic downstream queries still need the engine.

### Nearest selection under the work bound

The selection replay builds the full 1,000 or 64,000 rows in a K arena
before measuring the 200 requests. It exploits the fixture's regular
lattice, where each held cell owns a contiguous run and each box belongs
to one cell. It uses the production front, ring, ordering, pruning and
offer operations. In batch mode requests sharing a home visit a ring
together. The reference capture checks its answers against the upstream
brute scan before writing requests, identities, distance bits and work
counts. K repeats the ExactEach fault and checks that it exceeds the
bound. This replay covers selection.rs. General batch callbacks and
arbitrary edit histories remain partial.

After the full check, run `bash oracle/page_stress.sh` to compare the
packed and paged owners on the same cross-page edit sequence. It forces
the edge high-water mark close to u32::MAX in a separate scratch build.

Coverage excludes 2,045 adapter lines including any patch context and
6,062 other lines in `oracle/`, including drivers, tests and recorded sweeps.
