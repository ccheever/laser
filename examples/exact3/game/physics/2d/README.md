# Planar rigid bodies

Experimental Exact3 port. [Coverage](coverage.csv) is the implementation
ledger. The interface below names the intended K owners, including pending
operations. Rust currently retains all operations except those called out
in coverage. Never replace the shipping crate based on these measurements.

## Interface

Functions in a grouped row take the prefix shown and retain their Rust
names. The nested types and public fields retain their field order. A
world owns saved rows and resources. The capability owns the index,
reusable solver storage and latest tool readings. A failed attempt must
leave world state unchanged and invalidate speculative index changes.
Only the commit phase may publish working data. Discard work after a trap.
Indices are u32, counters and byte charges u64.

| Rust API | K destination | Ownership |
|---|---|---|
| exact_game_physics_core::* | [physics-core surface](../core/README.md) including modules, constants, methods and variants | shared declarations and algorithms stay with physics-core |
| Physics2D, Capability methods name, checkpoint, checkpoint_cost, restore, save, load, as_any, as_any_mut, Tier methods NAME, initialised, reopen, owe | P2World, shared pc_ tier protocol | simulation owns one capability per registration, checkpoint holds owed rows |
| Physics2D::take_profile, seed_skip_solver_row (physics_profile) | p2_take_profile, p2_seed_skip_solver_row | solver owns counters and test switch |
| register, register_rolling | p2_register, p2_register_rolling | registration owns grid and columns, rolling schema opt-in |
| initialize, set | p2_initialize, p2_set | world owns resources and keyed component writes |
| StepReport {active_bodies, manifolds, points, uncertified_prescribed} | P2StepReport | returned by value on acceptance |
| ToolReport {report, work, indices, impacts_over_capacity, batch_setups}, tool_report | P2ToolReport, p2_tool_report | last accepted readings remain branch-local |
| step, begin_cold_rebuild, rebuilt_equals | p2_step, p2_begin_cold_rebuild, p2_rebuilt_equals | workspace owns attempt, cursor and incidence index, tool compares scratch rebuild |
| Shapes2D::seal, Named::NAME, SavedField::INLINE, Data::{encode,decode,shape,about}, Clone, Debug, PartialEq | P2Shapes, p2_validate, p2_shapes_* | world retains immutable shared polygon and chain tables after validation |
| Inertia, BodyDef, JointDef, MassProperties {mass, centre, inertia} | f32, P2BodyDef, P2JointDef, P2MassProperties | by value, caller owns definitions and parts |
| spawn_body, body_parts, replace_shape, set_motion, remove_body, spawn_joint | p2_ with physics-core tier_authoring | checked before changing world, iterator borrows world |
| apply_force, apply_torque, apply_impulse, set_damping, set_rolling_resistance | p2_ with tier_authoring | world owns accumulators and velocities |
| body_of, mass_properties_of, is_asleep | p2_ with tier_authoring | read-only world, temporary assembly |
| move_kinematic, step_with_pushes, KinematicMotion | p2_ with tier_kinematic, P2KinematicMotion | world owns prescribed target, caller receives pushes |
| query, ray_first, query_counted (debug) | p2_ with tier_query | caller owns hits, query borrows index |
| sources::{register,register_tiles,register_kind,Kind,step} | p2_sources_*, P2SourceKind | receipt store owns accepted source edits, caller owns budget until commit |
| sources::{rigid,tiles,Binding,Budget,Heights,SourceError,SourceMotion,TileEdits,TileWatch,Input,Refusal,HeightObstacles,Kept,LastBinding,Obstacles,Receipt,Records,TileObstacles,SourceKind,Names,Slots,check_binding,Attempt,Revision,at_end,union,windows,FaceQuery,Faces,MaterialPiece,MaterialShape,Scratch,Triangle} | physics-sources reexports, including methods and variants | producer lends material windows to the attempt, source capability owns saved records |
| physics_planar::run | p2_run | example owns fresh simulation and returns hash |

## Reproduction

Set LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR, K_PIN,
EXACT3_PIN and RUST_TREE as described in [PORTING](../../../PORTING.md).
Run `./check.sh`. The oracle and adapter are excluded from coverage.

Use `./check.sh replay` for committed vectors without the Rust sources
and `./check.sh bench` for the paired topology workload. The
oracle has 662 source lines plus 230 adapter lines. Generated bindings are excluded.
