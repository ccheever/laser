# exact-game-math in Laser K

Experimental port of game/math at fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f.
See [coverage.csv](coverage.csv) for delivered scope.
The full build joins its sources in a single compilation unit. Track consumers
can instead vendor [shared/lerp.lsrk](shared/lerp.lsrk) and import the public
records and operations in [EXPORTS.md](EXPORTS.md). All production names
start with gm or GM.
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
| shader_fns::{typed_length,typed,length,joined} | gm_{typed_length,typed,length,joined}, gm_window, gm_stream, gm_part | K validates UTF-8 and suffixes, sizes and writes caller buffers |
| shader_fns!, shader_text! | gm_shader_fns, gm_shader_text, gm_shader_set | K processes common definitions and ordered text parts, caller includes output |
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
The Rust adapter packs built-in records as contiguous rows. K handles
all elements in a row batch. Nested arrays dispatch to their typed leaves. Implementations of Lerp for
types defined by a caller remain that caller's responsibility.

The shader port takes UTF-8 token strings at the Rust stringify boundary.
The regeneration check runs gm_shader_fns in Wasm. It translates common scalar functions
to K and uses imported signatures to add argument labels. gm_typed generates
WGSL from those same tokens. gm_shader_text accepts ordered byte spans.
The Node driver provides files, buffers and literal escaping. The checked-in
definitions cover mix, pose, the documented ramp and track sampling. The harness also reads
the downstream sampling invocation and compares its tokens to the snapshot.
The library uses committed shaders/definitions.lsrk directly. Output capacity and nesting stack space belong to
the caller. Discard the expansion buffer if the returned length is zero.

For a Rust string longer than 4,096 bytes, the adapter passes windows
to gm_stream. Start with zeroed GMStream fields. Its cursor is the
GMWindow token state and its total is the cumulative u64 byte count. Include one extra
lookahead byte on every nonfinal call and repeat that byte at the
start of the next call. Supply a valid UTF-8 string overall. A cut
may split a code point. K carries the token history and emits at most
one byte per consumed byte. Discard the entire result on refusal.
The one-shot helpers validate UTF-8 and leave short destinations
untouched. For joins, Rust lends gm_part up to 4,097 bytes at a time.
K finds a complete UTF-8 prefix, validates or writes it, and returns
the source advance and checked u64 destination offset.
Record readers pass at most one record to K. Arrays cross the ABI in
batches of at most 4,096 whole rows.

The build adapter uses gm_shader_set to fill a single 4,096-byte output
buffer. K builds the ranges for mix, sampling, pose and ramp. Track
borrows the mix and sampling prefix. The check compares every range
with the original Rust macros, including all 3,971 distinct pool bytes.
The fixed buffer is specific to this pinned set. The general runtime
helpers accept caller-supplied storage.

**Partial file** — shader_fns.rs. New Rust macro invocations cannot call K
from a Rust const context. The test adapter exposes precompiled instances
and runtime helpers. The generator preserves single `|` and `&` for eager
booleans and integer bitwise operations. Only `||` and `&&` become K
`or` and `and`. It does not type-check the general Rust/WGSL intersection.
Validate new definitions separately before use.

Rust stays in production. The integration experiment replaces only the
scratch workspace's math bodies. Rust keeps public type spellings, trait
dispatch, const declarations, formatting, allocation of caller-owned data
objects and the test harness. K executes the math. The adapter is not a
drop-in general purpose Rust macro library.

Equality and default calls on the four records reach K at run time.
K supplies debug record names, field labels and order. Rust's Formatter
renders the borrowed fields. The build adapter translates K default
tags to static Told function pointers for the foreign interface. Each
child callback asks K for the child type at call time. K encodes
default bytes at call time too. The numeric constants and public const constructors remain usable
in Rust const contexts.

## Reproduction

Set LASER, LASER_LEAN_CHECK and LASER_CACHE_DIR in the environment.
For a standalone native and Wasm library build, run `bash build.sh`
from this directory. Its optional argument selects the output directory.
It needs neither a Rust tree nor Node. It uses the committed definitions.

For the full check, also set RUST_TREE to the Exact3 checkout root,
CARGO_TARGET_DIR to a writable build directory, RUSTUP_TOOLCHAIN to
1.100.1 and K_PIN (or LASER_PIN) to the compiler revision. If present,
`$KPORT/compiler-pin` must agree. Provide cached Cargo dependencies, Node, Python 3, clang
and llvm-ar on PATH. Invoke `bash check.sh` from here or pass its path
to Bash from another directory. The check writes all generated files,
including evidence.json, under `$CARGO_TARGET_DIR/game-math-check`.
The [committed evidence](evidence.json) is a snapshot of a successful run.
The check does not update it in place.

The harness checks regeneration against the committed definitions,
replays Rust answers under optimized native, sanitizers and Pilot,
runs the earlier test blocks, checks Lean, compares native and Wasm,
tests source mutations, sweeps square roots and runs math and audio
through the adapter. The explicitly ignored square-root test runs too.
A seeded native comparison generates one million inputs for each text
helper, four record readers and the restricted shader expander. Rust
supplies bytes, reader positions and panic classes. The generator also
constructs the expected K source for its scalar shader templates. A
failure prints the seed, row, tokens and raw bytes.

The adapter check probes concrete calls from oracle/adapter/entries.py.
Each must match Rust and then expose a change made to each named K result
after a successful call. The check builds a Rust-answer substitution for
each case and reruns the reviewer's three substitutions inside the adapter.
The test instruments are separate from the normal Cargo builds.

The full check verifies [sweep inputs and results](oracle/sweeps.json).
The named suite hashes the joined fixture source, stream files, vendored
sources, runner, mutation script and compiler pin. The assembly sample
hashes its source set, fixtures and scripts separately. A change runs
the affected suite again. Set GM_RESWEEP=1 to request both fresh samples.
The assembly sweep needs kmutate on PATH when refreshing. Its fast stage
runs the fixed vectors on Wasm and stops at the first disagreement.
To repeat just that sample from this directory, run

```
kmutate shaders/assembly.lsrk --root . --max 40 --jobs 2 \
  --fast 'bash oracle/assembly.sh fast' --run 'bash oracle/assembly.sh native' \
  --out "$CARGO_TARGET_DIR/assembly.tsv"
```

The two changes to unused scratch space are documented in
[mutation-survivors.tsv](mutation-survivors.tsv). The earlier samples
for unchanged implementation files retain their historical pins in
[the audit response](AUDIT-RESPONSE.md).

The full check also stages a sibling consumer with only shared/lerp.lsrk.
It runs three import tests on the three native test arms and Wasm, and
compares the Wasm interpolation results with the Rust packets. The last
step checks the published module against the tested sources byte for
byte. To regenerate it from here, run
`python3 oracle/share.py > shared/lerp.lsrk`.

Use `bash check.sh bench` separately for a single paired sample of
axis_pose_transform. The two modes share scratch and run serially.

## Scaffolding and coverage

`wc -l oracle/*.{py,rs,lsrk,mjs,sh}` gives 2,791 lines of harness including measurement
and evidence. `wc -l oracle/adapter/*` gives 1,116 lines including adapter
controls and workspace preparation. check.sh adds 63 lines, build.sh 24,
tests/blocks.py 23 and shaders/build.mjs 20. These counts exclude
generated bindings. None counts toward the assigned Rust lines.

Both Rust test files are replayed. The earlier K tests remain additional
checks. The assigned manifest counts the trailing empty line, giving
1,487 lines across six files. Counting LF bytes with wc gives 1,481.
In coverage.csv order those physical counts are 177, 51, 238, 606,
302 and 107. The ledger retains the coordinator's assigned lengths.

## Floating-point portability

Arithmetic results must match bit for bit except for NaNs. Signed-zero
ties in min and max follow the pinned Rust target. build.sh reads the
Clang target and selects the same rule for native and Wasm. On arm64
min combines the signs with OR and max with AND. On x86-64 both return
the second operand. The Rust oracle checks the actual host before
writing vectors. oracle/ties.sh runs both K configurations on all three
arms, including equal signs. The shared interpolation module only uses
these helpers before unsigned conversion, where both zeros yield 0.

| Function and inputs in hex | x86-64 rule | arm64 rule |
|---|---|---|
| min(00000000, 80000000) | 80000000 | 80000000 |
| min(80000000, 00000000) | 00000000 | 80000000 |
| max(00000000, 80000000) | 80000000 | 00000000 |
| max(80000000, 00000000) | 00000000 | 00000000 |

These are historical observations of arithmetic NaN payloads.

| Function and inputs in hex | Rust x86-64 | Rust arm64 | K native both hosts | K Wasm via Node |
|---|---|---|---|---|
| tan(7f800000) | ffc00000 | 7fc00000 | 7fc00000 | 7fc00000 |
| asin(3f800001) | ffc00000 | 7fc00000 | 7fc00000 | 7fc00000 |
| ln(80000001) | ffc00000 | 7fc00000 | 7fc00000 | 7fc00000 |
| powf(c1000000, 3eaaaaab) | ffc00000 | 7fc00000 | 7fc00000 | 7fc00000 |
| round(7f800001) | 7fc00001 | 7fc00001 | 7f800001 | 7fc00000 |
| atan2(7f800001, 00000000) | 7fc00001 | 7fc00001 | 7fc00000 | 7fc00000 |

The x86-64 column comes from the independent audit. oracle/platform.rs
records native results before K bit conversion. The Wasm observations
use the Node numeric argument boundary, which can itself change NaNs.
Vector comparisons treat all arithmetic NaNs as one class. This rule
does not apply to the codec's raw-word read tests.

A nonhex literal beginning at byte zero, such as `1u32`, has status 6
in K. This represents Rust's checked predecessor-index failure. Both
Rust-facing helpers panic on that status. A leading hex literal skips
the predecessor read and can succeed.
