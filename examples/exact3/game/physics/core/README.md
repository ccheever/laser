# Shared rigid-body physics

Experimental partial port for the Exact3 pin in [PORTING](../../../PORTING.md). The table
defines the target interface. [Coverage](coverage.csv) records which parts
actually run. Rust remains responsible for every pending operation. A rung on a partial row applies only to the operations named in its coverage note.

Eight source files have complete K ownership. The remaining fourteen have
integrated operations and Rust dependencies.
Of 65 test files, 38 have per-case replay evidence. Three default tier
tests and three normally ignored kept-scene tests fail identically
on the original and adapted builds. [Research](research.md) gives the
counts and assertion differences.

## Interface and ownership

In this table a type T maps to PcT, a constant C to PC_C, a function f
to pc_f and T::f to pc_t_f (snake case). The K column specifies the
module or an exception to that rule. Variant and field names correspond
positionally to the Rust declarations. Dimension suffixes 2D and 3D
select separate layouts. Slices are borrowed only during a call. The
caller discards unpublished results on a trap. Only successful calls
publish data. A returned refusal retains its field and numeric details.

| Rust surface | K destination | Owner and lifetime |
|---|---|---|
| lib modules boundary, lanes, math, query (geometry, request), wide | same named modules | joined library, no globals |
| Collider, Contact, Contacts, Phase, Shape, Registration | collide and game/core exports | registered world |
| Work, WorkCell::{bump,take} | work | session owns six debug totals and resets on take |
| FrequencyRange::max_hz, SweepBound, StepError, capacity | admission | caller receives first refusal by value |
| SWEEP_MAX_RATE, SWEEP_MAX_COORDINATE, SWEEP_MAX_SUPPORT_COORDINATE, SWEEP_MIN_RADIUS, MAX_INVERSE_MASS, MIN_INVERSE_MASS, MAX_INVERSE_INERTIA, MAX_LEVER_ARM, MAX_SPEED | admission | constants |
| Limits::{default,sized,validate,scratch_bytes}, PhysicsConfig::{default,validate} | admission | world owns settings, step charges scratch after checks |
| norm_zero, det_min, det_max, clamp_ordered, check_finite, check_vec2, check_vec3, check_pose, check_subnormals, canonical_quat, orthonormal, tangent_2d | math | local binary32 values |
| contact_bias, SoftCoeffs::{HARD,compute}, joint_coefficients, rotation_about_axis, gravity_bucket, combine_friction, combine_restitution, support_chord_error | math | solver owns coefficients and error result |
| L, F, M, each, mask, and, or, not, select, up, low, ZERO, ONE, below | lanes | four raw words per pack, caller evaluates closure arguments in order |
| F::{add,sub,mul,div,neg,contact_bias,splat,gt,ge,le,lt,eq,div_on} | lanes | solver temporaries |
| Point::{from,add,sub,neg,mul,div,ZERO,dot,cross,length_squared,length,unit,to_vec}, turn, rotate_unit, advance_origin, from_segment, lower | wide | local binary64 intermediates |
| SupportAxis::{new,through}, Anchor::{new,principal,position,orientation} | wide | held flight owns anchor |
| Batches::{colour,batch,len,is_empty,order,work,held_bytes} | batches | solver owns reusable levels, starts and permutation until recolouring |
| EntityKey::{from_entity,to_entity}, MotionKind::{STATIC,KINEMATIC,DYNAMIC}, CcdMode::{SPECULATIVE,SWEPT}, FLAG_ASLEEP, Velocity2D::FLAG_ASLEEP, Velocity3D::FLAG_ASLEEP | types | copied entity identity, constants |
| RigidBody2D, RigidBody3D, Velocity2D, Velocity3D, Forces2D, Forces3D, MassProps2D, MassProps3D, Material, RollingResistance, ShapeRef, KinematicTarget, Gravity2D, Gravity3D, PhysicsConfig | types | saved world rows |
| Pair::new, ManifoldKey, ManifoldMeta2D, ManifoldMeta3D, ManifoldImpulse2D, ManifoldImpulse3D, Joint2D, Joint3D, JointImpulse2D, JointImpulse3D | types | solver and saved maps |
| ImpactWire, Impact, RebuildState, AcceptedSettings, SolverDiagnostics, Indices | types | step publishes canonical results |
| Data::{shape,about,encode,decode}, Named::NAME, SavedField::INLINE for saved rows | schema | data writer and reader own bytes, no host layout in saves |
| Motion, BodyMass, ShapeSource::{convex,terrain,from}, BodyShape::{new,rows}, BodyDefinition::{new,ccd_mode}, NO_SLEEP, JointDefinition::{pin,distance}, Prescription, KinematicPush | authoring | caller passes definitions by value |
| ManifoldMetas2D, ManifoldMetas3D, ManifoldImpulses2D, ManifoldImpulses3D, TouchingSet, BaselineTouchingSet, paged_hash, paged_difference | state | world retains paged snapshots until last release |
| PublishedContacts, contacts, start_observation_rebuild, finish_observation | state | rebuild retains baseline through cursor exhaustion |
| Impacts::{new,as_slice,iter,into_iter,len,is_empty,keep_first,swap_for_seed} | state | event owner validates, sorts and merges before publication |
| key, pair, publish, touching, check_saved_pair, SavedPairs::{capture,refresh} | boundary | captured maps, validate all edits before incidence |
| sort_unique, sort_by, sort, sort_by_key, counting_bytes, pair_bins, counting_sort_indices, sort_unique_pairs | boundary | caller owns input, scratch returned after sorting |
| cold_keys, cold_keys_in, ColdNeighbors::{reset,seek}, JointRow::ends, JointRead::{all,marked,apply} | boundary | step owns cursor, neighbour cache and joint edits |
| Owed::retained, LAYOUT_VERSION, LAYOUT_MARK, LayoutMigration, MIGRATIONS, read_saved, initialised | owed | tier owns edited and targeted indices, reader owns cursor |
| Tier::{NAME,initialised,reopen,owe}, tier_capability!, owed, Capability::{name,checkpoint,checkpoint_cost,restore,save,load,as_any,as_any_mut} | owed | session owns capability and restore records |
| register_2d, register_3d, rolling_list | registration | registration owns lists and tier hook |
| Profile::{record,relax,narrow,contact,check_pile,print}, profile_start!, profile_end! | profile | session retains readings, host reads clock and writes output |
| Query, QueryFilter::ALL, QueryHit, QueryWork | query | caller owns filter and results |
| geometry::{Point,turn}, Convex::{rounded,planar,spatial,nearest}, Work::feature, Witness, sweep | wide and geometry | query owns vertices, faces, edges and counters |
| Request::{new,against,hit}, retain | request | temporary geometry and caller's bounded hit list |
| BodyDef, JointDef, MassProperties, spawn_body, body_parts, replace_shape, set_motion, remove_body, apply_force, apply_torque, apply_impulse, mass_properties_of, is_asleep, set_damping, body_of, spawn_joint, set_rolling_resistance | tier_authoring | tier validates before world mutation |
| Inputs::read, Indexed::same | tier_inputs | proxy retains input snapshot |
| KinematicMotion, move_kinematic, step_with_pushes | tier_kinematic | saved target, per-step push buffer |
| query, ray_first, query_counted, query_counted_in | tier_query | tier borrows current index and edits |
| Body::check_sweep_domain, can_recheck, release_cluster, attach, refuse, Support::{at_gap,respond,responded,unstruck}, strikes, owes_impact, ClosingFace::{new,add,witness} | tier_sweep_paths | flight owns support history |
| angular_span, drift_error, target_snap, pair_at, prescribed_end, turning_cells, straight_roots, straight_advance, Drift::{approach,retained_faces,stage_path,gather_paths} | tier_sweep_paths | drift owns temporary paths |
| clamp_velocity, contact_response, clamp_velocity_at, Plane, Loads::held_bytes, Drift::{holds_supports,relax_held_supports}, nearest | tier_sweep_paths_clamp | solver owns basis, multipliers and held load scratch |

## Running the checks

Source the pinned environment with `LASER`, `LASER_LEAN_CHECK`,
`K_PIN` or `LASER_PIN`, `RUSTUP_TOOLCHAIN` and `EXACT3_PIN`.
`RUST_TREE` selects the Exact3 root and defaults to `EXACT3_BASE`.
Cargo runs offline and locked. Its JSON artifact messages supply
the library filenames and search paths. The build reads the
compiler commit from the environment and runs `rustc --version`.
The full comparison needs Node, Clang, and the pinned Rust toolchain
with the `wasm32-unknown-unknown` standard library available offline.

The check copies this crate into a dedicated scratch directory. Its
path defaults to `physics-core-check` under `CARGO_TARGET_DIR`, or a
temporary location if Cargo has no target directory. Set `PC_SCRATCH`
to choose a dedicated external directory. The check recreates its
workspaces there. The check prints the directory holding
the fresh receipts, including `evidence.json`. The checked-in
receipts stay unchanged. Give concurrent runs separate scratch,
Cargo target and Laser cache directories.

* `./check.sh k-only` builds native C and Wasm without a Rust tree.
  It needs `check.sh`, `modules`, the listed K files, `vendor/base/SNAPSHOT`,
  `oracle/base.sha256` and the four scripts `oracle/{base,check,stage,join}.py`.
  No Rust source or previously generated receipt is required.
* `./check.sh` runs the differential suite, mutation checks and integration
  with the unmodified core and selected dependent tests.
* `./check.sh bench` measures the scratch-charge workload in alternating
  order with the same checksum on each pair.
* `./check.sh extended` adds the full default 2D and 3D suites, ignored
  query, layout, load, energy, thin contact and phase cases, reduced and
  prescribed sweeps, fixture printing, release allocation tests and a
  seeded skipped solver pass per dimension under physics_profile.
  It also runs all 26 kept scene tests in each dimension, including
  [the ignored regressions](oracle/drawn.json).
  See [full results](oracle/extended.json), [solver laws](oracle/supplement.json)
  and [extra fixtures](oracle/fixtures.json). These groups overlap the
  default gate. Do not add their counts.

Extended mode compares the exact test names, outcomes, exit codes and
failure text with stock. It also checks the six known failures by name,
so an extra failure on both sides, a missing failure or a build error fails
the comparison. The raw Cargo failures remain in the receipts. See
[paired results](oracle/extended.json). The ordinary gate also compares
the outcomes of both durable-save targets against stock, preserving
their failed assertions in [evidence](evidence.json). No credential,
network request or external runtime package is needed. The default
command produces scratch evidence for its own checks. Extended
mode is needed to reproduce the full downstream coverage.

The [shared sweep grid](oracle/grid.py) runs all 21 tests of
sweep_families.rs in both tiers. The ignored generators and tier wrappers
run in batches of 16 with every seed named by the pinned families.csv.
The capture observer runs at both the ordinary tick and 64 subdivisions.
The check compares each authored geometry file and binary flight with
stock, then discards the temporary pair. The per-family digests, counts,
commands and calls are under grid in [observed.json](oracle/observed.json).

The same harness runs the six tests of contact_product.rs, including
the two cross fixtures. Each tier exercises 47,215 seeds. Every batch
must run K and match the stock assertions and product-law messages.
For each family, up to 64 evenly spaced seeds also compare full binary
flight and geometry files, plus prescribed paths where emitted. The
sample includes both endpoints. Exact indices and digests are under
products in [observed.json](oracle/observed.json).

The paired joint probe compares 100,000 histories of ten proposed
changes. It records each accepted or refused callback, then the final
typed list. [The observer](oracle/observed.py) compares the two byte
streams before retaining their size and digest. Marked changes use a
K-managed sorted index. Its scratch buffer needs one u32 per initial
joint and per requested change. Rust holds the payloads, calls the
user-supplied closure and publishes the requested Vec edits.

The path comparison supplies private placement and support samples to
the Rust expressions and K. It exercises one million stage, bounds, pair
and attachment inputs. Each binary32 and binary64 field sees signed
zero, infinities, NaN and subnormals. Comparisons require identical bits
except for NaN payloads, where both sides must produce NaN.

The `modules` file lists the full K input, including the dependencies
of optional vendor code. The manifest join sets the shader tie policy per target and resolves the decimal import
against the preceding fields file. Three direct tests of the join run
on the native arms and Wasm. For the smaller runtime source use
`python3 oracle/join.py` from this directory. The build takes the
transitive functions needed from game/math, game/data and game/collide.
It uses game/core page validation and base 007 order directly. Shared
records live in types.lsrk or the corresponding unchanged vendor file.
Native and Wasm builds verify through Lean. Residual checks stay live.
The integration harness builds a separate bridge with the generated
Rust bindings and C compiled with `-ffp-contract=off`. The writable
workspace is an overlay of the pin. Its Rust tests are checked against
the reference byte for byte. The two tier libraries compile files
included by path from this crate. The architecture harness separately
instruments two 300-tick scenes in each dimension and compares every
post-step hash.

Before staging, the check compares each base file with the latest published
snapshot. Detached copies verify the same files against the committed SHA-256
lock. The default run also compares upper and lower mappings for every
Unicode scalar against Rust. Both the runtime and full manifest use the native Clang
target for native output and a separate Wasm join. AArch64 selects
IEEE signed-zero extrema. x86-64 and wasm32 choose the second
operand on ties. The [Wasm comparison](oracle/target.mjs) runs 24
inputs through the real K and stock Rust exports, checking the Rust
answers against [committed bit patterns](oracle/target-vectors.json).
The [edge comparisons](oracle/edges.rs) exercise 28,561 quaternion inputs,
a million requests and 20,000
batch sequences, including reuse and duplicate indices. The
[audit regressions](oracle/audit-regressions.tsv) replay specific edits in
addition to the sampled faults.

The gate uses `kmutate` on PATH for changed modules, with up to 40
faults per local module and seed 1. It keeps the recorded compiler
pin and result for an unchanged module. The [input digest](oracle/audit_inputs.py)
covers the active compiler pin, source, all vendors, scripts and the exact
reachable K replay programs, including the selected tests and vectors.
A missing receipt or changed input causes a new sweep. The fast stage uses `laser run` and the slower stage tests survivors.
Each copy joins the K sources and runs
the relevant committed vectors and private tests. Unexplained
survivors fail the check. [Equivalences](mutation-survivors.tsv)
identify the exact file, line and substitution. [The audit](oracle/audit.json)
records the command per file and the verdict per fault. Boundary checks
also run on all native arms and Wasm.

The [decoder generator](oracle/decoder.rs) compares one million inputs
per fixed layout and one million each for direct Owed, saved Owed and
impact lists against the pinned Rust crate. It checks re-encoded values or
projected fields, public failure reasons, offsets and reader positions.
Floating-point arithmetic compares NaN results by class. Signed zeros,
all other arithmetic results, masks and encoded bytes compare bit for bit.

A separate build of the generated Rust bindings records successful K
returns per test thread in [the call log](oracle/observed.json).
Allocation assertions use the original bindings. The gate checks each
credited test file and requires [these entry points](oracle/runtime.txt)
to be reached. For the five multiplexed exports it also requires every
opcode or layout ID from a dedicated group of public Rust calls. It then
replays one test per observed entry and operation, returning
an error before the K call. The replay must log that exact bypass and
fail. The [return probes](oracle/controls.py) also alter one successful
result for each of the 296 entries. Each dispatch operation must fail
its public test. Other calls must cause a test failure or a reproducible
change in later K inputs. The report distinguishes these outcomes.
A seeded Rust replacement of `lanes::low` must fail this gate. The
ordinary build has no bypass hooks. The two private terminal
clock calls have separate probe coverage. Only the filter constant and
static registration declarations are generated ahead of time.

## Concrete calling conventions

The original interface table names the intended owners. The following
entry points implement the packed or specialized forms. Callers must
pass correctly sized, disjoint buffers and the exact field layouts.
The adapter is the executable specification of the Rust projections.

| Entry point | ABI and remaining ownership |
|---|---|
| `pc_math` | Opcodes 0–5 check the subnormal environment, scalar, Vec2, Vec3, quaternion and pose. 6–9 orthonormalize, rotate, bucket and normalize zero. 10–15 implement min, max, restitution, friction, tangent and clamp. 16–19 compute soft and joint coefficients, bias and support error. The Rust enum maps status to labels. |
| `pc_settings` | 20–24 select default limits, sized limits, default settings, limit checks and config checks. Arrays have 16 or 12 words in Rust field order. FrequencyRange carries the actual f32 bits. Scratch uses a separate checked u64 call. |
| `pc_lanes` | Four raw words per operand. 30–34 arithmetic, 35–39 comparisons, 40–43 mask operators and select, 44–46 up, low and masked division, 47–51 mask, each, splat, bias and below. The host evaluates closures. |
| `pc_colour` | K sizes scratch and output with `pc_batch_scratch` and `pc_batch_storage`. The result has count, work low/high, order and starts. K clears all logical arrays on reuse and tracks logical Rust capacity and spans. Status 3 signals a duplicate row overfilling the order slice. The adapter retains additional conversion buffers and projects native indices. The logical byte count excludes those buffers. |
| `pc_row_decode`, `pc_row_encode` | IDs 0–32 follow the schema constants. One u64 per leaf. Absent option payloads have reserved slots in memory. All 33 layouts read and write through K. The adapter projects field values, including float bits. Rust derives type descriptions and holds page roots. |
| `pc_work_bump`, `pc_work_take` | The session loans an exclusive six-counter record. Rust invokes its closure and returns the update. |
| `pc_body_new`, `pc_body_shape_rows`, `pc_joint_distance` | K sets the physical defaults. K requests V and A defaults in order. The caller executes the opaque implementations. Rust retains the two const shape constructors. Primitive extents mean radius, radius and half-height, or box half-extents. Sealed shapes retain table kind and ordinal. |
| `pc_physics_list`, `pc_register` | Lists use row IDs and resource, engine and paging flags. Rust executes list and page commands with typed builders and supplies the capability constructor. |
| `pc_tier_boundary`, `pc_read_saved`, `pc_save` | K orders boundary actions and preflights both ID lists before writing. Rust supplies world lookups, callbacks and backing storage. |
| `pc_owed_decode`, `pc_owed_encode`, `pc_owed_copy`, `pc_owed_evolved` | K reads and skips plain records, emits the mandatory nine-byte header, copies checkpoint IDs and requests a cursor for a saved field plan. Rust owns field metadata, the migration cursor and the public Vec buffers. |
| `pc_impact_read`, `pc_impacts`, `pc_contacts`, `pc_observation` | K decodes, validates, orders and merges packed events, diffs sorted keys and selects publication. Rust retains map roots, Data wrappers and resource writes. |
| `pc_heap_advance`, `pc_cold_begin`, `pc_cold_step` | The heap cursor emits comparison and swap indices. PcCold carries remaining credit and requests low lookup, candidate lookup, seek or a final probe. The driver returns the query result and publishes one key when emit is set. Generic joint handlers and change enumeration still use Rust. |
| `pc_convex`, `pc_query_shape`, `pc_request_finish`, `pc_request_against`, `pc_hit_order` | K computes hull sizes, features, bounds and rank. Query tags 0–5 follow the enum order. The build evaluates pc_query_filter_all once for the Rust associated constant. The host provides shape resolution, heap buffers and the bounded Vec view in the order K requests. |
| `pc_input_request`, `pc_same_pose`, `pc_same_input`, `pc_same_collider` | K selects the root and part rows and compares all nine Indexed types. The adapter lends packed values from the world and the retained proxy. |
| `pc_push_request`, `pc_pushes`, `pc_query_scan`, `pc_query_visit` | K selects movers, requests capture and drain, orders pushes, selects scan phases and filters candidates. Rust executes the step and traverses the private index. |
| `pc_straight_advance`, `pc_turn_step`, `pc_end_step` | K controls clocks, rounding, refusal identities and subdivision. Rust supplies placements, authored supports and separating axes. The dimension-specific drift and flight storage are external. |
| `pc_clamp_pair`, `pc_held_component`, `pc_project` | K selects the two-body update or projection, visits held components and solves the binding planes. The host resolves carriers and lends temporary arrays. `pc_projection_words` gives a dense upper bound. |
| `pc_profile_request`, `pc_profile_record`, `pc_profile_relax`, `pc_accounted` | K owns the sorted phase map, histograms, two-word time sums and the first failed pile check in substep order. Rust samples Instant, backs the buffers and formats the report. |

## Storage limits

A borrowed slice has at most 2³² − 1 elements. Rust owns the backing
vectors. Batch inputs use three words per row, retained hit keys use two
words per hit and convex hulls have headers, vertices and topology. Each
packed buffer must fit separately. The host cannot project every native
`usize` input through that interface. Profile names and stage offsets have
the same restriction. Recording many distinct stages also incurs quadratic
insertion time in the flat sorted directory. These four rows remain
partial at rung 3 for the operations in [the ledger](coverage.csv).
The direct records for Owed and impacts also need to fit a u32 byte
window. A larger suffix after a short record does not enter the ABI.
The profile comparison tests invalid indices, time and work overflow and
the state after a caught panic in four builds. Both Cargo profiles of
the game workspace enable overflow checks. A custom wrapping build
also needs `--cfg pc_wrapping` when using `-Coverflow-checks=no`.
See [the audit response](AUDIT-RESPONSE.md) for the defects and their tests.

## Scaffolding

The 3,691 implementation lines exclude vendor files and scaffolding.
Counting physical lines including blanks, the Rust oracle and smoke
programs use 2,298 lines. The adapter uses 609 Rust and 1,084 Python
lines. Build, traversal and evidence scripts add 1,722 Python lines.
The checks use 1,684 K lines including shape fixtures, 56 lines of
JavaScript and 20 of shell. The vector list, emitted ABI, temporary
overlay sources and logs are excluded.
