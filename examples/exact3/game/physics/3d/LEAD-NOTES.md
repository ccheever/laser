# 3D group integration

The shared layouts are frozen. No change request had landed at the
initial check. The lead owns mesh as well as rotation. Send shared
layout questions in your group's NOTES.md under `## For the lead`.

## Joining

Put a file named `join` at your group root. Each nonempty line names
a production .lsrk file relative to that directory in build order.
Do not include a second copy of the shared schema or any stubs. Put
your independent check.sh and coverage.csv beside join. Test the
release join with `../check.sh build-joined` from the group root.

Five integer records can cross files. See PLAN.md for generating
fields.lsrk and for the remaining layout restrictions. All other
working types need a single joined source.

## Mesh

The lead is implementing the sealed tables, plane and feature queries
in mesh. The frozen P3Mesh will refer to numeric tables loaned by
the shape owner. No private handles or duplicate shared types are needed.

## Body on compiler update 6

The original layout files stay frozen. For new consumers the numeric
record in `shared/body.lsrk` can be imported and edited across files.
The earlier five-header restriction describes the old compiler and the
original public headers. See EXPORTS.md for the presence mask and lifetime.
The initial 7,374 lines overlap other seams. Publishing this row only
removes the Body dependency in the files listed below.

### bodies

Import `P3BodyRow` and `p3_body_create` from `shared/body.lsrk`.
In `src/body.rs`, `p3_body_load` in `bodies/columns.lsrk` replaces the five
component fallbacks before `p3_body_read`. `p3_component_slot` selects
the supplied or provider-default candidate in `read<C>`. The World
adapter loans columns and parentage, then projects the result. This
covers the 258-line body row. In `src/authored.rs` (273), feed the same
reader the borrowed dt in `read_body` and use the row inertia for
`angular_response`. Shape and resource access still need the provider.

### broad

In `src/broadphase.rs` (1,092), import `P3BodyRow`, `p3_body_store`,
`p3_body_find` and `p3_body_edit` from `shared/body.lsrk`. Keep one
row per accepted root. Use mode 0 for `Derived::body`, and retain
the collider-specific radius and endpoint information in the proxy.
Only install refresh edits after validating the new generation.

### geometry

In `src/geometry/mod.rs` (755) and `src/geometry/query_shapes.rs` (109)
import `P3BodyRow` and `p3_body_find` from `shared/body.lsrk`.
Replace the Body borrow in placement, capsule travel and support with
the accepted row. Use its pose in `query_parts`. Keep the binary64 query
conversion separate from the working rotation used for motion.

### packs

In `src/solver/lanes/check.rs` (328) import `P3BodyRow`, `p3_body_store`
and `p3_body_edit` from `shared/body.lsrk`. Seed Shadow's private row
arena in `begin`. Replace its body copies after acceleration and drift.
Keep it separate from the live pack to preserve the independent comparison.

### search

In `src/ccd/search.rs` (738) and `src/ccd/trajectory.rs` (336) import
`P3BodyRow` and `p3_body_find` from `shared/body.lsrk`. Replace body
lookups for `at_time` and `carry` with the two accepted rows. Work on
copies when sampling a candidate time. A kinematic carrier uses mode 1.
Leave the f64 momentum intact across the sample.

### drift

In `src/ccd.rs` (740) import `P3BodyRow`, `p3_body_find` and
`p3_body_edit` from `shared/body.lsrk`. Use the solver's slots for
displacement and impulse response. Replace the accepted body at the
same slot only after a successful advancement or clamp.

### solver

In `src/solver.rs` (1,198) import `P3BodyRow`, `p3_body_store`,
`p3_body_find` and `p3_body_edit` from `shared/body.lsrk`.
Use a fresh arena for `SolverScratch.bodies` per attempt. Insert in
gather order, and copy velocity and pose changes back after a pass.
Mode 2 locates dynamic bodies only. Preserve gathered order on updates.

### commit

In `src/commit.rs` (353) import `P3BodyRow`, `p3_body_find` and
`p3_body_edit` from `shared/body.lsrk`. Read gathered overrides instead
of draining the host body vector. Publish pose and saved velocity after
capacity checks and keep each child's own radius during proxy update.

### terrain

In `src/source_geometry.rs` (131) import `P3BodyRow` and
`p3_body_find` from `shared/body.lsrk`. Supply the root row to `empty`
and the pose to `embedded`. Source names and proxy geometry still need
their own storage.

### step

In `src/step.rs` (1,063) import `P3BodyRow`, `p3_body_find` and
`p3_body_store` from `shared/body.lsrk`. Gather each required root
once, store the slot found by id in the attempt's slot map and use its
local centre for anchors. On retry discard the attempt's arena.
