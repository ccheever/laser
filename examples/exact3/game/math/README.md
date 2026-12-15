# exact-game-math in Laser K

Experimental port of game/math at fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f.
The interface below is the target. See [coverage.csv](coverage.csv) for delivered scope.
The sources join in a single compilation unit because sibling imports cannot carry
records (LLP 0040.001#geometry). All production names start with gm or GM.
Tests use the runner's required test_ prefix.

## Interface and ownership

Each row names the Rust API, the K spelling and the owner. Braces expand in
order. K owns all intermediate arithmetic and returns ordinary copy values.
The caller publishes results, passes initialized storage for variable lengths
and releases that storage. No persistent state, allocator or callbacks are needed.

| Rust | K | Ownership and conventions |
|---|---|---|
| sin, cos, tan, asin, acos, atan, exp, ln, log2, floor, ceil, round, sqrt | gm_ followed by the same name | K f32 to f32, IEEE square root, local software reductions |
| atan2(y,x), powf(x,y), sin_cos(x) | gm_atan2, gm_powf, gm_sin_cos | K returns f32 or GMTurn(sine,cosine) |
| Lerp::lerp on f32, u8 | gm_lerp, gm_channel | K chooses endpoints and weight |
| Lerp on [T; N] including nested arrays | gm_array | K iterates homogeneous flat leaf storage, caller supplies equal lengths and leaf kind |
| mix::{exact_lerp,exact_colour_weight,exact_colour_channel,exact_colour}, mix::pose::exact_pose_mix | gm_{lerp,weight,colour_channel,colour,pose_mix} | K owns checked integer and packed colour rules |
| mix::TEXT, mix::pose::TEXT | gm_{mix,pose}_text | K emits WGSL bytes in definition order |
| shader_fns::{f32,u32,select,min,max} | gm_{f32,u32,select,min,max} | K scalar conversion and choice |
| shader_fns::{typed_length,typed,length,joined} | gm_{typed_length,typed,length,joined} | K validates UTF-8 and suffixes, sizes and writes caller buffers |
| shader_fns!, shader_text! | gm_shader_fns, gm_shader_text | K processes common definitions and ordered text parts, caller includes output |
| Vec2{x,y}, Vec3{x,y,z}, Quat{x,y,z,w}, Pose{translation,rotation,scale} | GMV2, GMV3, GMQuat, GMPose{t,q,s} | K record constructors, f32 fields in declaration order, pose nests V3, Quat, V3 |
| Clone, Copy, Debug, PartialEq, Default | value copy, field inspection, gm_{v2,v3,q,pose}_eq, gm_{v2,v3,q,pose}_default | K values, IEEE field equality, zero except identity pose |
| Vec2, Vec3 new, splat, ZERO, ONE, X, Y, Vec3::Z | record constructors, gm_{v2,v3}_{splat,zero,one,x,y}, gm_v3_z | K constant constructors |
| Both vectors dot, length_squared, length, normalize_or_zero, lerp | gm_{v2,v3}_{dot,length_squared,length,unit,lerp} | K preserves initial positive zero and direct division |
| Add, Sub, Mul<Self>, Mul<f32>, Div<f32>, Neg, AddAssign, SubAssign, MulAssign<f32> | gm_{v2,v3}_{add,sub,mul,scale,div,neg}, assign add/sub/scale result to variable | K value operations |
| Vec2::rotate, Vec3::cross | gm_v2_rotate, gm_cross | K owns angle reduction and product order |
| Quat::IDENTITY, UNIT_BAND, MIN_UNIT_SQUARED | gm_identity(), GM_UNIT_BAND, GM_MIN_UNIT_SQUARED | K constants |
| Quat::from_axis_angle, from_columns, length, unit, normalize, inverse, rotate, dot, Mul, Lerp | gm_axis, gm_columns, gm_q_{length,unit,normalize,inverse,rotate,dot,mul,lerp} | K owns half angle, fallback and shortest arc |
| Pose::IDENTITY, MAX_DRAWN_TURN | gm_pose_identity(), GM_MAX_DRAWN_TURN | K constants |
| Pose::admission_keeps_bits, admitted, transform, compose, Lerp | gm_keeps_bits, gm_admitted, gm_transform, gm_compose, gm_pose_lerp | K handles signed zero and exceptional arithmetic |
| Pose::between, between_unsigned, between_as_given | gm_between, gm_between_unsigned, gm_between_as_given | K owns epoch, sign and turn choices |
| Data::{encode,decode,shape,about}, SavedField::INLINE for all four records | gm_encode, gm_decode, gm_shape, gm_about, GM_INLINE | K owns little-endian fields, NaN canonicalization on write, reader progress, record IDs, ordered metadata and defaults. Caller owns byte windows and decoded words. |

Rust remains the shipping implementation. Rust under oracle/ is only a
differential and measurement driver. It never supplies a K operation.
