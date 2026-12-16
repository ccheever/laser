# exact-game-physics-3d

Experimental K port. [PLAN](PLAN.md) specifies publication, refusal and
release. [GROUPS](GROUPS.tsv) names the single writer for each Rust path.
The table below specifies the intended public surface. Only rows in
[rotation coverage](rotation/coverage.csv) or a group's own coverage with matching evidence
are implemented. Rust still executes every other body.

## Interface

Function lists in a row use the indicated K prefix plus the unchanged
Rust name. Fields keep their names unless stated. The generic parameters
of the Rust tier select the 3D specialization. A returned value belongs
to the caller. A span, iterator or table view expires with its loan.

| Public Rust item | K counterpart | Owner |
|---|---|---|
| Physics3D, Physics3D::owed | P3Physics, p3_owed | World owns one capability, debt and retained workspace per session |
| Physics3D::take_profile, seed_skip_solver_group (physics_profile) | p3_take_profile, p3_seed_skip_solver_group | Solver counters reset on take, seed local to solver |
| Tier::{NAME,initialised,reopen,owe}, Capability::{name,checkpoint,checkpoint_cost,restore,save,load,as_any,as_any_mut} | P3_NAME, p3_ tier and capability functions using pc_owed, checked capability handles for Any | Session retains marks and debt, checkpoints retain saved rows, derived caches invalidated on restore |
| list, register, register_rolling | p3_list, p3_register, p3_register_rolling | Registration owns schema and constructor, rolling adds its own column |
| initialize, set | p3_initialize, p3_set | World owns resources and keyed rows |
| StepReport (active_bodies, manifolds, points, support_manifolds, support_points, scalar_visits, changed_manifold_rows, uncertified_prescribed) | P3StepReport | Step returns accepted counts by value |
| ToolReport (report, work, indices, impacts_over_capacity, batch_setups), tool_report | P3ToolReport, p3_tool_report | Capability retains last accepted tool counters outside saves |
| step, begin_cold_rebuild, rebuilt_equals | p3_step, p3_begin_cold_rebuild, p3_rebuilt_equals | Step owns attempt, commit writes world, rebuild owns baseline until reconciliation |
| Mat3Sym, Inertia | P3Sym | Body owns inverse tensor, getter returns central moments |
| integrate_quat, tangent_basis_3d, mul_vec, world_inv_inertia, solve_2x2_friction | p3_ functions in rotation | Caller values, quaternion refusal before output |
| ConvexHull3D::seal, TriMesh3D::seal, Shapes3D::seal | P3Hull and p3_hull_seal, P3Mesh and p3_mesh_seal, P3Shapes and p3_shapes_seal | Builder releases rejected vertices and topology, sealed tables retained by resource |
| TriMesh3D::{topology,triangle_clusters} | p3_mesh_topology, p3_mesh_triangle_clusters | Borrow topology, copy cluster ids into caller buffer |
| Data::{shape,about,encode,decode}, Named and SavedField for shape types where derived | p3_hull_, p3_mesh_, p3_shapes_ codecs and descriptors | Writer or reader holds cursor. Decode reseals topology. |
| BodyDef, JointDef, MassProperties (mass, centre, inertia) | PcBodyDefinition, PcJointDefinition, P3MassProperties | Caller values, validated by bodies |
| spawn_body, body_parts, replace_shape, set_motion, remove_body, apply_force, apply_torque, apply_impulse, mass_properties_of, is_asleep, set_damping, body_of, spawn_joint, set_rolling_resistance | p3_ functions using pc_ tier_authoring | World owns root, child and joint rows, caller borrows part sequence |
| KinematicMotion, move_kinematic, step_with_pushes | PcPrescription, p3_move_kinematic, p3_step_with_pushes | World owns targets, solver stages pushes through acceptance |
| query, ray_first, query_counted (debug) | p3_query, p3_ray_first, p3_query_counted using pc_query_ | Caller owns hits and counters, broad borrows index plus edits |
| mesh_windows::Index::{read,clusters}, mesh_windows::{register,register_rolling} | p3_index_read, p3_index_clusters, p3_windows_register, p3_windows_register_rolling | Window capability owns optional sealed index and per-attempt selection |
| sources::Kind for TileReceipt, HeightReceipt and Receipt, sources::{register,register_tiles,register_kind,step} | P3Kernel.Sources with receipt tag, p3_sources_ functions | Terrain owns candidate receipts, caller keeps inputs and credit on refusal |
| sources::* from physics-sources including rigid, tiles, Binding, Budget, Heights, SourceError, SourceMotion, TileEdits, TileWatch, Input, Refusal, HeightObstacles, Kept, LastBinding, Obstacles, Receipt, Records, TileObstacles, SourceKind, Names, Slots, check_binding, Attempt, Revision, at_end, union, windows, FaceQuery, Faces, MaterialPiece, MaterialShape, Scratch, Triangle | Re-export the provider's K surface without renaming when available | Source store owns receipts. Borrowed input and output follow source contracts. |
| exact_game_physics_core::* including its modules, public macros, constants, types, methods, functions and re-exports | Identity re-export of each mapping in the [physics-core interface table](../core/README.md#interface-and-ownership) | Same provider ownership. No second copy of physics-core state. |
| physics_spatial example run | p3_run | Example session owns simulation until digest returned |

Clone and Copy of values preserve bits. Default yields the Rust default.
Equality and Debug on public views compare or render fields in Rust order.
The Rust reference remains the oracle. The test and adapter line counts
are separate from ported lines. The 51 lines in broad/oracle/heap.c
are also test scaffolding.

## Reproduction

Use the pinned environment from [PORTING](../../../PORTING.md), including
RUST_TREE pointing to Exact3, CARGO_TARGET_DIR, LASER_CACHE_DIR, LASER,
LASER_LEAN_CHECK, EXACT3_PIN and K_PIN or LASER_PIN. Run `./check.sh`
for evidence and `./check.sh bench` for paired samples. The first workload
is a 2×2 friction solve over a repeated mix of coupled and singular inputs.
Compare optimized implementations with identical output checks, alternate
order, report raw nanoseconds and memory per pair. These are baselines
on a shared host. No production performance decision follows.

The oracle and adapter source counts exclude generated bindings,
test inputs and copies of the original test files.

| Harness | Rust oracle | Rust adapter | K tests | JavaScript | Python |
|---|---:|---:|---:|---:|---:|
| Root and rotation | 506 | 160 | 169 | 127 | 1963 |
| Mesh | 684 | 253 | 256 | 98 | 852 |
| Convex | 708 | 465 | 358 | 0 | 92 |
| Geometry | 683 | 478 | 604 | 0 | 524 |
| Bodies | 343 | 219 | 222 | 0 | 52 |
| Broad | 1670 | 879 | 1765 | 0 | 450 |
| Terrain | 405 | 188 | 374 | 0 | 77 |
| Search | 245 | 123 | 139 | 0 | 70 |
| Scalar rows | 247 | 354 | 108 | 0 | 30 |
| Packs | 250 | 446 | 183 | 0 | 41 |
| Step | 103 | 64 | 78 | 0 | 81 |
| Commit | 106 | 65 | 57 | 0 | 60 |
| Solver | 76 | 144 | 139 | 0 | 43 |
| Drift | 93 | 36 | 61 | 0 | 98 |
| Shared modules | 0 | 0 | 3357 | 0 | 0 |

Run `./GROUP/check.sh integrated` for each of convex, mesh, geometry,
bodies, broad, terrain, rows, packs, search, drift, solver, commit and step to run
the projection checks and selected original suites. Each group also
supports `cases` for three-arm replay and `audit` for mutation sweeps.

* `./shared/check.sh sweep source_views` runs up to 40 edits of a
  directly imported shared module. It starts with the Wasm client
  and checks all three arms, both proofs and release Wasm for any
  survivor. A matching receipt reuses the findings, including the
  nonzero exit for survivors. The command checks hashes of the
  scripts, client, shared modules and compiler pin before reuse.
  `pack_store` and `search_calls` require a production join.
* `./check.sh differential` checks the partition and header import, verifies
  the library on native64 and Wasm32, harvests and compares the committed
  Rust vectors, runs the three-arm and Wasm replays, and rejects the
  specific edits in oracle/mutations.tsv. A separate probe replays every
  adapter operation with the same vectors and demands a mismatch on an
  early return from each of the 11 entries. The remaining six inputs
  target two physics-core functions directly in K.
* `./check.sh audit` runs just the committed vectors on a fresh Wasm build.
  `./check.sh mutations` uses that command to evaluate kmutate edits.
* `./check.sh` runs the full sequence including the original and adapted
  Cargo suites. Failed assertions stay in evidence and make the command
  fail even when both outputs agree. The integration workspace replaces
  just the two source modules in rotation and retains their inline tests.
  The other groups still execute Rust and receive no integration credit.

Vectors are named, little-endian u32 words in hexadecimal. Float payloads
match bit for bit including signed zero. NaN is compared by class. A
quaternion refusal has numeric status 2 and publishes no quaternion.
The eight original tests in tests/tumble.rs run twice in the comparison.
For sampling, only the callers in a scratch build redirect Turn::new to
a recorder. Each case contributes its first two calls and calls 7, 64,
1,024 and 100,000 where reached. The original tumble.rs computes the
answers. The independent integration run sends every rotation call to
K, including those between samples. The unmodified architecture/free.rs
family is shared by the scenario and inline tests.

Two stock save assertions block rung 3. Both fail in the same way with
K. The reported compact_save comparison is diagnostic only. It cannot
turn a failed byte assertion into a pass. See [research](research.md).

The runtime production join is independent of Rust. To print it, run
`python3 -B oracle/join.py` from this directory.

## Whole-crate integration

Run `./check.sh` at the crate root. It discovers groups in GROUPS.tsv
order, builds one release module for native and Wasm, tests every
importable declaration across module boundaries, then runs the rotation
suite and each landed group's check.sh. A failed group keeps its exit
status and diagnostic tail in combined.json. Other groups still run.
The root requires one coverage row for every assigned Rust path. It
checks line counts, status, file kind and references to K source files.
In an interrupted run the pending list names the groups without an exit
status. Only a finished check with all groups passing can report success.

`./check.sh joined` runs the same build and group checks with just the
differential stage for rotation. The independent build and interface
experiments are available as `./check.sh build-joined` and
`./check.sh imports`. See [PLAN](PLAN.md) for the integer-only recipe
and [LEAD-NOTES](LEAD-NOTES.md) for group decisions. These scripts
do not alter assignments or substitute implementations for absent groups.

## Evidence inventory

Run `./check.sh inventory` to validate pins, source closures, fixture
hashes, per-target Lean counts and coverage. The inventory uses matching
evidence.json or verification.json in each group and writes inventory.json.
The verify mode covers the two targets and the replay tests. It gives
no credit for a mutation or an integration run. Use `./mesh/check.sh verify`
to refresh the mesh verification including the million generated codec
inputs. The full check retains its mutation and integration stages.

The allocator control in solver/allocation.json uses the same Rust
retained_allocation binary source on both sides. Run
`cargo test --release --offline --locked -p exact-game-physics-3d --test retained_allocation -- --test-threads=1 --nocapture heap::a_window_of_scattered_impulses`
from the pinned game tree and the solver projection in
`$P3_BUILD/integrated/game`. In the projection use the same RUSTFLAGS
and RUSTDOCFLAGS as oracle/projected.py. The ordinary solver group
also exercises the ignored case under the debug allocator.

## Cross-file checks on compiler update 6

SEAMS.tsv ranks the original partial rows. A seam marked adopted has
a checked consumer. A file can still wait on several other seams.
EXPORTS.md records the public module signatures and NEEDS.md tracks
foreign owners. Run `./shared/check.sh` for the native and wasm32
module tests including invalid calls. `./check.sh build-joined` checks
both the direct imports and the release join.

The targeted fault check gives each changed function and its callers
a separate entry in a Wasm module. Each replay starts in a fresh
instance. The original entry must pass in the same build. A change
outside one reachable function runs as a standalone mutation.
The check can reuse recorded rejections only for matching K, fixture,
replay and mutation digests. The separate kmutate records retain the
compiler that ran them.

### Shared surface

All 72 entries of [SEAMS.tsv](SEAMS.tsv) have a named interface.
[EXPORTS.md](EXPORTS.md) specifies the K loans and failure behavior.
[LEAD-NOTES.md](LEAD-NOTES.md) identifies the consumers and ownership
boundaries. Run `./shared/check.sh` for direct checks. The pack store
uses the original Rows and Packs declarations. Search calls reuse the
existing cache. Both tests join only the necessary source graph.
A published interface has direct tests. Adoption requires production
use and joined evidence. The shared checks alone do not change the
status of an assigned Rust file.
