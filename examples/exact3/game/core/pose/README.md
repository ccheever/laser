# Pose group

This group supplies the value operations in [the core plan](../PLAN.md).
The [ledger](coverage.csv) records implemented scope. The interface below
also includes the internal calls used by tree.

| Rust | K | Who owns the result |
|---|---|---|
| Transform(Pose) | GcTransform(pose) | World owns the saved local component. Game writes it. |
| WorldPose(Pose) | GcWorldPose(pose) | Tree publishes derived rows. An absent own row borrows Transform. |
| World::pose_admissions | gc_world_pose_admissions | World keeps the development count. |
| World::admit_world_pose | gc_world_admit_world_pose | K selects the source from page and own-slot observations, returns pose and updated count. |
| Read::admit_pose_slot | gc_read_admit_pose_slot | Read records K's column dependency before admission. |
| Read::admit_world_pose | gc_read_admit_world_pose | Read records K's row dependency with the supplied entity before admission. |
| bind_fallback | gc_pose_bind_fallback | K identifies the two columns. Store installs the typed binding and owns borrow exclusion. |
| components! / list | gc_list | Schema consumes the ordered column declarations, classes, writers and ids. |
| finite(Pose) | gc_pose_finite | Caller receives the ten-field predicate. |
| Affine, of, read, linear, mul, scaled, finite, det, invertible, shears, cofactors, inverse, nearest, polar, squared, columns | GcPoseAffine and gc_pose_affine_* | Caller owns the four columns and all returned values. |
| Frame, ROOT, child, root, affine, stored | GcPoseFrame and gc_pose_frame_* | Tree lends parent and local values, publishes returned pose and optional matrix, and retains the composition count. |

No pose operation retains storage or allocates on the heap. Inversion is
arithmetic even for singular inputs. Tree checks invertibility and finiteness
before publishing a reparent. World supplies checked entity and column reads.
The adapter transports those observations and effects through the existing
Rust world. The Rust tests remain the oracle.

Run `./check.sh` with the environment in [PORTING](../../../PORTING.md)
and RUST_TREE pointing to the pinned checkout. Use `./check.sh build` for
a standalone production build. [join](join) lists the group sources after
the shared declarations.
