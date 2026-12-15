# Spatial physics exports

The update 6 module interface lives in `shared/body.lsrk`. Import the
record and each function you call directly from that file. The public
layout is fixed. A different layout will have a new name.

| Name | Contract |
|---|---|
| `P3BodyRow` | One spatial body. The low 32 bits of `id` are the entity index and the high 32 bits are its generation. Pose, target, mass, forces, saved velocities and working motion use named scalar fields. The optional angular momentum has three f64 components. Other physical values use f32. |
| `p3_body_create(loan, columns, gravity)` | Return an independent row with absent inputs replaced. Bits 0 through 4 select rigid, saved velocity, force, mass and target. The mask must be at most 31. Gravity is the default scale supplied by physics-core. This step precedes pose, parent and inertia validation. |
| `p3_body_store(edit rows, row)` | Replace the same id in place or append once. False reports refused growth. Store validated bodies only. |
| `p3_body_find(rows, id, mode)` | Return the slot or `rows.len` on a miss. Mode 0 accepts any motion, 1 kinematic, 2 dynamic. Higher values violate the precondition. |
| `p3_body_edit(edit rows, slot, row)` | Requires a live slot. Refuse a different id without writing. Otherwise replace the row. |

The caller creates and owns `Arena[P3BodyRow]` within a K invocation.
On Wasm only an enclosing operation taking host values may be exported.
The public record stores the axis classification as 0 free, 1 steady or
2 singular. The validated target, held momentum, endpoint motion and wake
indicators use 0 or 1. An input target's active code is checked during read.

Run `./shared/check.sh` from the 3D directory for the direct module graph.
