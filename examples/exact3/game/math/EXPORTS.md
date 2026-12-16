# game/math exports

## Lerp for game/core tracks

Vendor **[shared/lerp.lsrk](shared/lerp.lsrk)** unchanged as a sibling
of the consumer. It contains the complete built-in interpolation graph.
It has no imports, shader generator, Rust or allocator dependency. Keep
one copy in the module graph. A source join that already contains the
full math library can use the same names directly.

For example, a pose track imports the nested types from the same file.

```text
from "lerp.lsrk" import GMV3, GMQuat, GMPose, gm_pose_lerp

pub fn blend(a, b: GMPose, eased: f32) -> GMPose:
	return gm_pose_lerp(a:, b:, phase: eased)
```

The public names, parameter labels and field order below are stable.
The scalar leaves of all four records are f32.

| Rust type | Public K type and fields in order | K call returning that type |
|---|---|---|
| f32 | f32 | `gm_lerp(a:, b:, t:)` |
| u8 | u8 | `gm_channel(a:, b:, t:)` |
| Vec2 | `GMV2(x, y)` | `gm_v2_lerp(a:, b:, t:)` |
| Vec3 | `GMV3(x, y, z)` | `gm_v3_lerp(a:, b:, t:)` |
| Quat | `GMQuat(x, y, z, w)` | `gm_q_lerp(a:, b:, t:)` |
| Pose | `GMPose(t: GMV3, q: GMQuat, s: GMV3)` | `gm_pose_lerp(a:, b:, phase: t)` |
| [u8; 4] packed low byte first | u32 | `gm_colour(a:, b:, t:)` |

Each call takes two values of the indicated K type and an eased f32.
Pose fields are translation, rotation and scale. Vector components use
the scalar rule. Quaternions and pose rotations take the short arc and
normalize. Colour channels use a clamped integer weight from 0 to 256.

### Arrays and nested arrays

Flatten homogeneous arrays in iteration order. The caller retains the
shape, validates equal dimensions, and supplies disjoint storage for a
writable copy of the start value and the read-only target. Each operation
takes `(edit a: Slice[T], b: Slice[T], t: f32) -> bool` and writes the
result into a. Unequal lengths and incomplete quaternion or pose rows
return false before any write. Empty equal inputs succeed.

| Leaf | T | Elements per leaf | Operation |
|---|---|---:|---|
| u8 | u8 | 1 | `gm_array_u8` |
| f32, Vec2, Vec3 | f32 | 1, 2, 3 | `gm_array_f32` |
| Quat | f32 | 4 | `gm_array_q` |
| Pose | f32 | 10 | `gm_array_pose` |

For closed dispatch in `Track::sample`, core owns the tick calculation,
curve, type selection and storage. Return the stored start for a raw
fraction ≤ 0 and the stored target for ≥ 1. For interior fractions,
apply the curve once and call the selected operation, even if easing
returns zero or one. This preserves the exact endpoint bits before any
quaternion normalization. Core retains its TrackValue validity checks
and any caller-defined implementations.

[The consumer test](oracle/consumer.lsrk) imports every public name.
`bash oracle/shared.sh` uses the Rust packets from `check.sh` and checks
the vendored file against `python3 oracle/share.py`.
