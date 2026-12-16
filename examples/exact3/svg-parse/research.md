# SVG parsing study

## Original implementation and early measurements

First slice, hex and packing. The optional packed value needs bit 32 for
transparent black. The original fixture and short form tests passed on
all three arms, 7/8 Lean sites approved. Replacing 17 by 16 failed all
three. The oracle needs the Exact3 toolchain and panic strategy. Initial
rustc 1.93.1 failed E0514, then 1.100.1 reported "requires panic strategy
abort" until the driver used -Cpanic=abort. K uses scalar locals, no heap.
The host supplies test inputs and compares values. The baseline below
will measure complete calls after correctness checks.

Schema. The K generator emits 24,153 bytes and uses an 8 KiB bitset
per table. Wasm and native generation agree on all constants and role
order. This reader targets the pinned schema, assumes well-formed JSON
outside selected fields and unescaped ASCII identifiers. It does not
replace serde_json for arbitrary documents. Node handles filesystem and
Wasm buffers. Dynamic eq_at silently accepted the wrong key (see lane
BLOCKERS.md). A K byte loop fixed it. No compiler edits or Rust fallback.

Colours. Adapted examples/decimal/decimal.lsrk as decimal.lsrk for
exact-num and the needed keyword, component and channel computations
from examples/color/color.lsrk as css_color.lsrk for exact-color. K reads
numeric spans directly. Only the validity of wide colours is needed.
Freestanding f64_fmod failed compilation (lane BLOCKERS.md), so K reduces
hue by powers of two. 2,277 cases compared four APIs including 50,000
adjacent URLs on a 512 KiB thread. URL ranges borrow original text and
save the String allocation. A consumer keeping a URL must copy its bytes
or keep the original input alive.

View boxes. 523 strings with seven preserve values agreed, including
signed zeros, empty boxes, Unicode separators, inversion and application.
Intermediate components and vectors fit fixed K stack storage.

Transforms. The local exact-num output subset in format.lsrk builds the
terminating decimal of a widened f32, then checks candidate prefixes with
the K binary64 reader. Expensive but bounded. The original trig.lsrk used double-double
series and 256 bits of 2/pi for argument reduction, including the digits
used by examples/game/turn.lsrk. No host transcendental calls. All 1,053
lists agreed on acceptance, order, matrix bits, finiteness and CSS bytes
with a short buffer check on success. NaNs are compared by category.
An early build reported "Lean certify gate failed on svg (255 residual
site(s))" for functions 113 through 117 starting at svg_print. Separating
digit rendering and counting the padding from zero resolved the refusal.

After the coordinated merge, the parser uses unchanged num and color
sources in vendor/ at the commit in vendor/revision. These supersede the
local decimal reader, formatter, UTF-8 validator, CSS component parser
and hue reduction. The original differential sweep passed again. The
vendor snapshots have their own prefixed types. Local shared types are
in types.lsrk. No numbered base snapshot was present in the merge.

Geometry and integration. K stages at most five segments before committing
a command and records ends even for zero-segment commands. The iterative
length calculation retains a right child or partial sum in each of 16
frames. On the first integration run all five unmodified SVG tests,
147 style unit tests and six style integration tests passed with the
Rust bodies replaced in a scratch copy. The adapter materializes Rust
Vecs and Strings and translates fixed-width rows. It cannot provide
const evaluation of a K FFI call to pack_rgba.

## Verification

The full reference run reads 35 text inputs from the two Rust test
modules, including the 350,000-byte repeated URL. It adds generated ID
probes, boundary cases and seeded inputs. All 140 runtime vectors,
two K misuse tests and one schema vector passed optimized native,
forced-check ASan/UBSan and Pilot. Wasm ran 142 runtime tests and
generated the full schema, with separate truncation and capacity refusals.
The larger native checks include 780 paths with exact binary64 lengths,
bounds, authored arguments, order and command ends. They also compare
all u8 node IDs, all u16 property IDs, 65,537 possible style values,
all 44 roles, 4,104 hex cases and 4,096 packed colours. See
[evidence.json](evidence.json) for the commands and counts.

An initial check runner expected PROVED while the schema reported
"CHECKED (no entry certify claims or postconditions)". Added no_alloc
claims to all exported SVG functions. The final library verified at
1,152 of 1,581 sites and the generator at 84 of 120, on each target.
The remaining 429 and 36 checks run at runtime. Lean checks the requested
claims. Floating-point parity, output contents, host code, FFI and
termination still require separate evidence. The two Wasm production
artifacts were 148,699 and 9,742 bytes respectively.

The small trig corpus cannot establish bit identity with every platform
libm. In particular, a last-bit change in an intermediate f64 angle can
move a rounded coordinate or the split near a quarter turn. The K reader
checks the pinned schema, with no claim about arbitrary malformed JSON.
The adapter uses u32 slice lengths and multiple temporary buffers, so
very large host collections can exceed its representable range. The
test and integration results cover one Linux host and Node Wasm32.

## Baseline protocol

Use the original test rectangle `M0 0 L10 0 L10 10 Z` and call
`parse_d_commands` 20,000 times per arm. Check the two results before
timing, retain each result through a black box, and include drop and the
K adapter. Alternate order over three pairs in one process. Both sides
use optimized native code. A counting Rust allocator records requests
and cumulative requested bytes. Instrumentation is inside the timed
region. This is a smoke measurement with no peak RSS, stack high-water
mark or replacement claim.

## Compiler change during validation

The compiler moved from af0e038d to dc92ac9b while exercising mutants.
The pin guard prevents combining evidence across compilers. Update 1
supports native fixed-integer record declarations only. We still need
one joined module for float fields, records as arguments and results,
and explicit targets. Sharing an integer declaration alone would remove
neither a join nor a duplicate here. A two-file probe reported "public
record fields require a fixed-width integer". The dynamic eq_at and
Wasm remainder probes still failed on this pin. Reproducers and their
exact diagnostics are in the lane BLOCKERS.md.

Ran ./check.sh bench once on Linux x86_64 with compiler dc92ac9b.
Each pair gives elapsed nanoseconds, requests and bytes per 20,000
calls, in that order. The second pair ran K first.

```text
Rust (3169354, 60000, 8000000) K (5794531, 100000, 32320000)
Rust (3185247, 60000, 8000000) K (5797626, 100000, 32320000)
Rust (3203175, 60000, 8000000) K (5791346, 100000, 32320000)
```

The adapted K path was about 1.82 times the Rust time in this run.
It requested 1,616 heap bytes per call versus 400 in Rust. Of the K
side's total, 1,216 bytes come from the two adapter arrays sized to
the input byte length, before conversion into Rust collections.
The K parser itself operates on loans and fixed stack arrays.
The measurement includes allocator instrumentation and conversion.
It does not isolate a language cost or justify a shipping change.

The first test suite included 40 isolated source edits. Each mutant must
compile, run and fail a named K test. This distinguishes an observed
wrong result from a syntax error. The runner uses two workers with
separate scratch files. The first combined run finished its checks
but exited 1 at the pin guard after the compiler rollout. Its counts
are excluded from the final machine-readable evidence.

## Audit follow-up on Linux x86-64

The preceding verification counts describe the pre-audit run. The new
results supersede its claim for path.rs. I measured the unmodified
release Rust crate at fa6a2bcc on Linux x86-64 with the three reported
inputs before changing the K geometry. [The raw probe output](oracle/linux-x86_64.txt)
records every u32 row field in hex and the exclusive segment ends.

| Input | Rust ends | K ends | Difference |
|---|---|---|---|
| `M67 65 A11 36 297 1 1 -77 -34` | 1, 4 | 1, 3 | One fewer cubic in K |
| `M35 52 A46 30 297 1 1 -93 85` | 1, 3 | 1, 4 | One extra cubic in K |
| `M-68 76 A25 13 351 0 0 -31 2` | 1, 3 | 1, 3 | First x2 40c4fa9a vs 40c4fa99 and second y1 404ef760 vs 404ef761 |

The first revision differed from glibc 2.39 on 792 of the
1,000,000 paths from the adapter sweep, split into 289 segment counts
and 503 coordinate-only differences. The auditor independently observed
8,318 differences across 8,000,000 paths. Those are historical results
for the private double-double implementation. The audit also measured
the rectangle at about 2.05 times Rust's time and 16 MiB of arcs at
6.14 seconds in K versus 0.52 seconds in Rust.

## Round 2 on macOS arm64

[Observed in the audit] Replacing the Rust platform calls with libm
0.2.16 showed a larger defect in the old K. Of one million arcs
4,904 differed in count and 8,160 more in coordinate words. Against
glibc the auditor found that libm itself changed 4,615 counts and 7,657
coordinate-only cases. Those 12,272 Rust-to-Rust differences are a
separate comparison from the old K's 792. The x86-64 measurements
come from the audits. This follow-up ran locally on macOS arm64.

[Observed locally] Adding the four arc and two rotation vectors before
replacing the old trig code gave 174/184 in laser test. All three arms
failed vectors 35–40 and signed-zero cases 52, 53, 57 and 59. An
optimized Rust probe found opposite-zero minima negative and maxima
positive here in both orders for f32 and f64. The x86-64 audit found
the second operand wins. [The color port](vendor/color/common.lsrk)
provides this distinction. Shared extrema now handle both orders and
either NaN operand. Viewport scaling uses the same target constant.
The independent geometry grid matched all 14,641 two-point paths and
1,936 viewport transforms. NaNs compare by class and zeros by bits.

[Observed locally] The new runtime uses the shared base/libm reduction,
sine and cosine pair, tangent and inverse cosine directly. The SVG
angle calculation clamps the dot ratio before acos. The far-arc
comparison uses base_hypot. The f32 reciprocal in affine inversion now
uses a typed local to avoid double promotion. The vendored math files,
license, color and num copies match revision 95645d51d byte for byte.
The base 002 text snapshot supplies the decoder as in num.

[The harness](oracle/adapter_check.rs) seeds its generator with
0x535647. It takes integer endpoints from −100 through 100, radii from
1 through 100, rotations from 0 through 359 and both flags. Against
the locked math build the million arcs matched on markers, counts and
all coordinates. Against macOS platform Rust, 6,956 changed segment
counts and 11,281 more changed coordinates. The largest ordered f32
word distance on matching counts was 1,346,371,585. This metric
counts representable values across zero. It is distinct from the
error in a single math operation. Small changes in the rotation or
angle affect cancellation in the centre calculation and can move a
half ellipse across a piece boundary. Both signs of 0x7ec5af4f and
99,642 other finite rotation inputs matched the locked build, as did
skew at the same inputs. This run sampled the input space.

[The scalar check](oracle/math.rs) directly compares the K kernels with
libm on 100,000 inputs per function. With x and y drawn from [−1,1),
it uses 20x for sin and cos, 0.75x for tan, x for acos, and (x,y)
for hypot. All 500,000 libm comparisons matched. Differences from
platform Rust in this run follow.

| Function | Inputs differing | Largest distance in ULPs |
|---|---:|---:|
| sin | 4,505 | 1 |
| cos | 4,277 | 1 |
| tan | 32,347 | 2 |
| acos | 17,158 | 1 |
| hypot | 11,619 | 1 |

## Build observations

Apple's SDK and the available ld64.lld disagreed on TAPI stubs
(`could not load TAPI file ... libSystem.tbd: malformed file`).
Invoking the toolchain binary without the SDK dispatcher instead
gave `fatal error: 'string.h' file not found`. The runner now keeps
Clang from PATH and lets it select its native linker on macOS. The
platform rlib initially failed to link with `Not an int attribute`
from Apple's LLVM 21 reader of Rust LLVM 23 bitcode. The stock
comparison build therefore disables Cargo LTO and still uses release
optimization. Cargo JSON supplies dependency paths and schema output.
The Rust and integration tests keep the workspace release profile.

The first development Wasm attempt to run the generator's large
standalone vector returned `laser_test_svg_schema status 0 value 0`.
The schema mutation sweep used all three native arms. The ordinary
Wasm generation check calls the exported generator with host-provided
buffers and verifies the whole file, truncation and short storage.
A follow-up with exactly 24,153 output bytes still returned false.
Before the test, Wasm memory held the entire expected literal at byte
245,584. After the call, that range differed from offset 22,768 while
the entire correct 24,153-byte result was present at byte 311,119.
The exported generator in that same development module passed with
caller-provided storage. This suggests stack overlap in the embedded
test. The compiler cause remains unconfirmed.

## Current rectangle baseline

Same protocol as above on the shared Mac, with alternating order.
Each tuple gives nanoseconds, allocation requests and requested bytes.

```text
Rust (5733541, 60000, 8000000) K (6539209, 100000, 32320000)
Rust (11373750, 60000, 8000000) K (10417125, 100000, 32320000)
Rust (9047000, 60000, 8000000) K (6196916, 100000, 32320000)
```

Timings crossed over. The adapter still requests 1,616 bytes in five
allocations per call versus Rust's 400 in three. Its two temporary
loans require 64 bytes per input byte. [Inferred] The nine-word command
loan exceeds u32 length above 477,218,588 input bytes and the adapter
can panic on unwrap. K has no heap state. This measurement does not
establish speed parity or justify a shipping change.

## Gate and mutation checks

The retained seeds and the discovery sweep have different criteria.
For discovery, kmutate sampled up to 40 mutations of each handwritten
implementation file. Each copy joined committed K and replayed the
compressed vectors. Runtime cases used development Wasm with Lean and
the schema used laser test. The first run of the affine no-progress
mutant was stopped by PID at 63 seconds. A 12-second execution bound
now covers subsequent Wasm mutation runs. The tool treats any nonzero
exit as refusal. The retained seeds require a named runtime failure,
including for the five accepted audit mutations.

| File | Seeded | Accepted initially | Equivalent |
|---|---:|---:|---:|
| affine | 40 | 3 | 0 |
| arc | 40 | 7 | 2 |
| build | 40 | 12 | 1 |
| color | 40 | 1 | 1 |
| format | 40 | 3 | 3 |
| geometry | 40 | 6 | 0 |
| ids | 40 | 10 | 0 |
| path | 40 | 2 | 0 |
| segments | 40 | 1 | 1 |
| text | 40 | 6 | 1 |
| transform | 40 | 3 | 2 |
| trig | 1 | 0 | 0 |
| types | 0 | 0 | 0 |
| view_box | 40 | 3 | 1 |
| Total | 481 | 57 | 12 |

For the non-equivalent changes the new cases check affine identity
one component at a time, all SVG tags, URI and whitespace parsing,
invalid UTF-8, duplicate and missing identifiers, exact capacity,
discriminants, derivative thresholds, coincident radii, sweep direction
and the strict scaled-arc guard. Where a source line contained the same
operator several times I checked each possible changed position. The
additional malformed replacement `<==` was a scratch-script mistake and
does not count as a rejection. The missing opening delimiter moved
into a guard tested at the maximum u32 offset. The two tie policies are
tested even when only one is active. See [the equivalent cases](mutation-survivors.tsv).

The first clean archive gate ran all 74 edits and integrated tests,
then failed during evidence collection with
`assert [name for _, name in killed] == [s.split("|")[0] for s in seeds]`.
Node prefixes a thrown error with `Error: `. The reader now checks that
prefix as well as the native diagnostic and still requires every label
in order. The initial outer zsh command also tried to assign its
read-only `status` parameter. The in-tree rerun captures the exit
code in a writable variable. Neither issue affected Rust or K answers.

## Round 3 verification

The four fresh mutations each returned `363 Wasm32 tests passed` before
the vectors changed. The isolated mutation driver therefore exited 1
with all four labels unconfirmed. On the new replay, the failures were
`test_svg_vector_351` through `test_svg_vector_354` in seed order.
The last edit swaps both complete formatting branches. See the
[audit response](AUDIT-RESPONSE.md#round-3) for the inputs.

The profile reader identified `vendor/color/platform_x86_64.lsrk` in
the x86_64-linux-gnu join and `vendor/color/platform.lsrk` in the
arm64-apple-darwin join. The local comparison host was macOS arm64.
The independent Linux comparison used the prior compiler.

In a scratch copy, returning `Default::default()` immediately from all
30 public functions in the handwritten adapter made `oracle/integrate.sh`
exit 134. The first rotation gave six zero words. I applied the same
edit to all five generated ID methods in the integration overlay and
ran the original SVG tests there. Cargo exited 101 with both unit tests
and all three integration cases failing. The adapter has no serde codec.
Rust supplies file transport, ABI storage and conversions.

Seed 0x53564733 exercises seven grammars for a million iterations in
the native check, in addition to the existing arc sweep. The comparisons
include prefix rows and ends, whole-path and authored acceptance, dropped
odd points, 32 and 33 transforms, nonfinite numbers, malformed tokens
and control characters. The byte-only tests include short output loans
and invalid UTF-8. The large adapter limits described above still apply.

Compiler 2f0700f0 diagnosed the optional embedded-schema development
Wasm probe. Its 65,712-byte frame exceeded the 65,536-byte default.
Using `--wasm-ld-arg=-zstack-size=131072` passed the probe (1/1).
The exported generator uses caller storage and needs no larger stack.

## Public imports for kernel/style

The four requests in style's NEEDS.md overlap on shape.rs and
transform.rs. The provider's [exports](EXPORTS.md) cover the existing
types plus a K storage cursor, two numeric references and a typed
command projection. No style code or SVG coverage rows changed.
A path and a transform list can share the same u32 buffer. Reads use
word offsets after growth. An unsuccessful append publishes no words.

The original parser, mathematical kernels and numeric conversions
remain the source for the generated public modules. The publisher
selects dependencies from committed K, adds module boundaries and
declares the public contracts. The consumer runs on the published
files. Its check also regenerates both platform options and compares
them byte for byte with the distributed modules. The handwritten
storage operations are in shared/svg_storage.lsrk.

During development the first import probe lacked the svg_is helper
and reported LSR0102. It also imported an unused SvgBox (LSR0202).
The publisher now includes the helper. An early test used the unknown
conversion as_f64 and now increments an f32 value. A release check of
the split graph initially failed with `svg_rotate failed certify no_alloc`
and similar messages. After a probe without the affected annotations,
a two-module example showed that the imported callee must declare the
contract too. All exported K functions now declare it. This change
preserves the implementation bodies and the original joined checks.

The first 40 edits from kmutate on the new storage code left seven
survivors. Shortening just one source while providing sufficient
destination space isolates the two input guards. Checking a refused
rectangle's translation and the sign of both zero translations catches
three further faults. The three [equivalent edits](mutation-survivors.tsv)
only reject views which already have too few words for a result.
The earlier discovery run on unchanged canonical code remains separate.
