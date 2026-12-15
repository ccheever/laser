# Shared rigid-body physics

Interface for the Exact3 pin in [PORTING](../../../PORTING.md). The table
defines the target interface. [Coverage](coverage.csv) records which parts
actually run. Rust remains responsible for every pending operation.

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
| Work, WorkCell::{bump,take} | counters | session owns six debug totals and resets on take |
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

## Verification

Run `./check.sh` in this directory. `./check.sh bench` measures paired
optimized calls. Oracle and adapter code are excluded from port coverage.
Scaffolding comprises 59 Rust oracle lines and zero adapter lines.
