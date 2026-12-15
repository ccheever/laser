# exact-game-math in Laser K

Experimental port of game/math at fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f.
See [coverage.csv](coverage.csv) for delivered scope.
The sources join in a single compilation unit because sibling imports cannot carry
f32 and nested records (LLP 0040.001#geometry). All production names start with gm or GM.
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
| Lerp on [T; N] including nested arrays | gm_array_{f32,u8,q,pose} | K iterates homogeneous flat leaf storage, caller supplies equal lengths and leaf kind |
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

## Scope

K owns software libm, pose and vector rules, typed array traversal, record
bytes and metadata. The data codec, FNV and UTF-8 primitives come from the
unmodified [game-data snapshot](vendor/game-data/SNAPSHOT). Decoded float
payloads stay in u32 storage until requested as arithmetic values. A short
read reports consumed complete words and the end position, leaving output
untouched. Invalid kinds and insufficient output space also leave it intact.
Use the K array operations on contiguous f32 leaves (including vectors),
u8 leaves, groups of four for quaternions or groups of ten for poses.
The Rust adapter maps const generics and nested arrays onto those leaves
or dispatches element calls through the trait. Implementations of Lerp for
types defined by a caller remain that caller's responsibility.

The shader port takes UTF-8 token strings at the Rust stringify boundary.
The build runs gm_shader_fns in Wasm. It translates common scalar functions
to K and uses imported signatures to add argument labels. gm_typed generates
WGSL from those same tokens. gm_shader_text accepts ordered byte spans.
The Node driver provides files, buffers and literal escaping. The checked-in
definitions cover mix, pose and the documented ramp. The harness also reads
the real downstream sampling invocation, stripping its imports and docs at
the token boundary. Output capacity and nesting stack space belong to
the caller. Discard the expansion buffer if the returned length is zero.

**Partial file** — shader_fns.rs. New Rust macro invocations cannot call K
from a Rust const context. The test adapter exposes precompiled instances
and runtime helpers. Eager boolean operators on arbitrary new definitions
also need work. The generator recognizes the pure comparisons in mix.
It does not type-check the general Rust/WGSL intersection. Validate new
definitions separately before use.

Rust stays in production. The integration experiment replaces only the
scratch workspace's math bodies. Rust keeps public type spellings, trait
dispatch, const declarations, formatting, allocation of caller-owned data
objects and the test harness. K executes the math. The adapter is not a
drop-in general purpose Rust macro library.

## Reproduction

In this lane with the pinned toolchain, cached Cargo dependencies, Node,
Python 3, clang and llvm-ar available, run

```bash
source /Users/ccheever/k-port/lanes/game-math/lane-env.sh
cd "$LANE_ROOT/laser/examples/exact3/game/math"
bash check.sh
```

This regenerates Rust answers and K source under scratch, replays the
vectors on optimized native, checked sanitizer and Pilot builds, exercises
the original K test blocks, checks mutations, runs Lean, compares native
and Wasm outputs, sweeps square roots and runs math and audio through
the adapter. It writes [evidence.json](evidence.json) on success.
The intentional mutant run must return a failing result for every edit.
The ignored exhaustive Rust test runs explicitly through the adapter too.
Use `bash check.sh bench` separately for a single paired sample of
axis_pose_transform. Run the two modes serially as they share scratch.

## Scaffolding at this revision

`wc -l oracle/*.*` gives 1,329 lines of harness (including benchmark and
evidence), and `wc -l oracle/adapter/*` gives 555 lines of adapter including
workspace preparation. check.sh adds 43 lines, tests/blocks.py 23 and
shaders/build.mjs 20. None counts as ported Rust. Generated bindings,
expanded definitions and replay shards stay in scratch. The two test files
had K ports before the replay rule changed and retain complete status.
