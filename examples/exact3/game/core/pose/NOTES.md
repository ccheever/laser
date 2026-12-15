# Pose handoff

The shared GcPose, GcTransform and GcWorldPose declarations suffice. Keep
the [group sources](join) together after the base prelude, including the
shared data digest. Calls below are internal to that join.

## Tree

Use gc_pose_frame_identity() for ROOT. For a live link call
gc_pose_compositions(count: u64, present: bool, faults: u32) and store
its u64 in the development counter. Then call
gc_pose_frame_child(parent: GcPoseFrame, local: GcPose, present: bool,
root: bool, faults: u32). A missing local ignores its value and passes
the parent through. The returned GcPoseFrame contains pose, has_matrix
and matrix. Publish the matrix only when has_matrix is true. Convert with
gc_pose_affine_columns(edit dst:, m:) to 16 homogeneous column words.
gc_pose_frame_affine(frame) chooses the proper matrix for multiplication.
Tree checks gc_pose_affine_invertible(m:, faults:) before inverse, then
gc_pose_affine_finite and gc_pose_finite before publication.

For an existing frame call gc_pose_stored_request(entity:, parented:).
Both inputs are bool. Request 0 needs no row. For 1 lend the optional
local and for 2 lend the required stored pose with any stored matrix.
gc_pose_frame_stored(request:, local:, present:, stored:, faults:) returns
the frame. For unused inputs use identity values. The mask is the low
32 bits of HierFault in Rust declaration order. Pose uses bits 0, 11,
12, 13, 23, 24 and 27. Use zero outside fault tests.

## Reads and world

Read records observation 1 (WorldPose column) from gc_read_admit_pose_slot
or 2 (WorldPose row for the supplied entity) from gc_read_admit_world_pose
before admission. Ask gc_pose_needs_slot(pages:, copy_raw:, debug:) before
testing own storage. pages means this column has any pages. copy_raw is
the CopyAsGiven development fault. Pass the borrowed GcWorldPose, those
observations and the current u64 count to gc_world_admit_world_pose
(row:, pages:, own:, copy_raw:, debug:, count:). Commit its count once and
return its pose. A pending reparent may leave a stored pose on a root.

World and store keep the entity check, loans and column ownership. The
private generation test in oracle/world.lsrk uses the current world
layout. It is excluded from production. The schema list uses 0-based
indices. gc_pose_bind_fallback accepts only Transform 0 to WorldPose 2.
