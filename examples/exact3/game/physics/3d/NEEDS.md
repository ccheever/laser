# K interfaces requested from providers

Rows are relative to `game/physics/3d/src/`. Counts use the pinned Rust file lengths. They overlap across requests. We use the published numerical operations and need the following bindings for the live simulation.

| Owner | Type | K operation needed | Waiting rows | Lines |
|---|---|---|---|---:|
| `game/core` | `World, Entity, Transform` | Borrow component columns and parent keys by generation. Expose resource lookup and digest, propagation, accepted writes and rollback. | `authored.rs`, `broadphase.rs`, `ccd.rs`, `ccd/search.rs`, `commit.rs`, `geometry/mod.rs`, `geometry/query_shapes.rs`, `lib.rs`, `mesh_windows.rs`, `solver.rs`, `source_geometry.rs`, `step.rs` | 6,969 |
| `game/core` | `Revision, engine::Marks` | Return edited, deleted and targeted rows since a revision, with reopen and retry semantics. | `broadphase.rs`, `step.rs` | 2,155 |
| `game/core` | `Registration, EngineKey, Capability` | Register and retain spatial and mesh-window capabilities, lend the workspace for a step, release it on every outcome. | `lib.rs`, `mesh_windows.rs`, `step.rs` | 1,580 |
| `game/core` | `PagedMap<EntityKey, ()>` | Iterate and update collider keys in entity order across repairs. | `broadphase.rs` | 1,092 |
| `game/data` | `Shared` | Retain and release sealed mesh and hull tables and individual handles across frames. | `authored.rs`, `broadphase.rs`, `geometry/mesh.rs`, `geometry/mesh_window.rs`, `geometry/mod.rs`, `geometry/query_shapes.rs`, `mesh_windows.rs` | 3,653 |
| `game/data` | `Reader, Cursor, Writer` | Expose saved-field order, nested list boundaries, reader positions and canonical output to the K decoders. | `geometry/mesh.rs`, `geometry/mod.rs` | 1,910 |
| `game/physics/core` | `BodyShape, ShapeSource` | Resolve authored colliders, ShapeRef and part rows using the registered shape table. | `authored.rs`, `geometry/mod.rs`, `geometry/query_shapes.rs` | 1,137 |
| `game/physics/core` | `Inputs, Indexed` | Acquire and retain the marked World columns, including relative poses. Broad now uses the provider equality operations. | `broadphase.rs`, `source_geometry.rs` | 1,223 |
| `game/physics/core` | `SavedPairs, Owed` | Loan live and prior roots, settle and carry pending edits on refusal. K now checks saved pairs and stages refresh events. | `broadphase.rs`, `lib.rs`, `step.rs` | 2,443 |
| `game/physics/core` | `ManifoldMetas3D, ManifoldImpulse3D` | Loan sorted readers, update with insert_hinted and release old roots before publishing. | `broadphase.rs`, `commit.rs`, `source_geometry.rs`, `step.rs` | 2,639 |
| `game/physics/core` | `TouchingSet, Impacts` | Commit observation changes and publish ordered impacts against a live World. | `commit.rs`, `step.rs` | 1,416 |
| `game/physics/core` | `Joint3D, JointImpulse3D` | Resolve joint rows by key and perform ordered deletes, impulse writes and reseeds. | `broadphase.rs`, `commit.rs`, `step.rs` | 2,508 |
| `game/physics/core` | `query::geometry::Convex` | Accept a borrowed vertex, face and edge stream for authored casts and tree visitors. | `geometry/query_shapes.rs` | 109 |
| `game/physics/core` | `paths::Loads` | Bind held supports, contact_response, release_cluster, attach and relax_held_supports to body and flight loans. | `ccd.rs`, `solver.rs`, `solver/lanes/check.rs` | 2,266 |
| `game/physics/core` | `paths` | Expose turning_cells, prescribed_end and target_snap to future-pose callers, and gather_paths and stage_path to the retry loop. | `ccd.rs`, `ccd/search.rs`, `ccd/trajectory.rs` | 1,814 |
| `game/physics/sources` | `Ground, Terrain` | Resolve proxy pairs and root slots, select and discover parts, merge contacts, record paths, retry and map saved rows. | `ccd.rs`, `ccd/search.rs`, `ccd/trajectory.rs`, `commit.rs`, `solver.rs`, `source_geometry.rs`, `step.rs` | 4,559 |
| `game/physics/sources` | `Faces, Triangle, PartFeature` | Loan visible and ghost facets and feature names with the saved terrain identity. | `geometry/source_mesh.rs`, `source_geometry.rs` | 288 |
| `game/collide` | `Collider, Shape` | Read stored collider masks, sensor state and shape payload from registered World columns. | `authored.rs`, `broadphase.rs`, `geometry/mod.rs`, `source_geometry.rs`, `step.rs` | 3,314 |
| `game/spatial` | `Aabb` | Loan typed bounds for scene tree, source index and changed path visitors. Existing scalar bound operations remain vendored. | `broadphase.rs`, `ccd.rs`, `geometry/mesh_window.rs`, `geometry/query_shapes.rs`, `mesh_windows.rs`, `source_geometry.rs`, `tree.rs` | 2,700 |

The Body projection accepts World loans as external inputs. The owner supplies generic component defaults. The numeric rigid default comes from `vendor/game/physics/core/schema.lsrk`. Foreign record declarations stay with the corresponding provider.

The December 16 sync includes the provider's plain Owed codec,
checkpoint copy and migration predicate in
`vendor/game/physics/core/owed.lsrk`. The SavedPairs request still
covers live root settlement and retry. The data provider's
`shared/shapes.lsrk` describes schema nodes. The separate request
for reference-counted mesh handles remains open.
