# SVG parsing study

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
the K binary64 reader. Expensive but bounded. trig.lsrk uses double-double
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

The test suite includes 40 isolated source edits. Each mutant must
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

**macOS arm64 remains unmeasured.** This machine runs Linux x86-64.
The workspace contains no corresponding macOS output, and the brief
prohibits remote execution. Equal output across hosts is unknown. On an
arm64 Mac with the pinned Rust checkout, `bash oracle/reference.sh arcs`
runs the unmodified Rust calls alone. Compare stdout byte for byte with
`oracle/linux-x86_64.txt`. A full check also counts differing Rust lines
in `arc_differential.rust_differences_from_linux_x86_64`. A cross-compile
or a substitute math library would leave the host comparison unanswered.

With seed 0x535647, [the adapter sweep](oracle/adapter_check.rs) takes
integer endpoints from -100 through 100, radii from 1 through 100, integer
rotations from 0 through 359 and both flags. Of 1,000,000 inputs, 289
changed counts and 503 more changed coordinate bits. These are separate
from the reviewer's 8,318 mismatches in 8,000,000 mixed ordinary and
short-radius arcs. A small change in rotation or angle arithmetic can
change the rounded centre and the split at a half ellipse. K uses local
double-double trig. Rust uses platform math through std. The far-arc
guard also uses sqrt of the sum of squares in K where Rust calls hypot.
The base/libm interface in deb37bd6 has no K implementations of sin, cos,
tan or acos. Keep the path row partial until the shared functions arrive
and the host differences are resolved.

On the first pre-fix replay 157/167 tests passed. Vectors 35 and 36
exposed sticky NaNs, 38 and 39 exposed signed-zero bounds and 40, 41,
43, 44, 46 and 47 exposed viewport ties. Each failed on all three
arms. The new comparisons replace a stored NaN, skip a new NaN when the
stored value is numeric, and choose the later equal value. Signed-zero
ties follow this Rust build. Another target may choose differently.
The adapted grid of 11 values per coordinate matched 14,641 two-point
boxes and 1,936 viewport mappings. Comparisons canonicalize NaNs and
retain the sign bit of zero.

A clean archive of the crate ran the native checks from a separate
directory with wasm-ld absent from PATH. Both target proofs and all
native comparisons in oracle/run.sh succeeded. A separate library build
with the Rust tree variables unset used only committed K. The ordinary
run linked Wasm and ran 168 tests. Both targets regenerated the committed
24,153 bytes and refused truncated input and short output. Current Lean
counts per target are 1,091/1,444 for the runtime and 86/126 for the
generator, leaving 353 and 40 checks. The production Wasm sizes are
142,427 bytes and 10,179 bytes respectively.

The original 1.82 ratio describes one rectangle smoke run. The auditor
saw about 2.05 on that workload with the same allocation counts. Their
16 MiB workloads took K 6.14 s and Rust 0.52 s for arcs and K 0.34 s and
Rust 0.39 s for repeated lines. These are reviewer measurements. No
additional timing campaign was run. The adapter reserves 64 bytes per
path input byte up front. Its nine-word command loan can exceed the
u32 word limit above 477,218,588 input bytes. Oversized calls can panic
on unwrap, an adapter limit inferred from the representation.

The second coordinated update replaced the older num and color snapshot
with the files at a4758abd. As in num, the join selects the scalar decoder
and validator from the unchanged text file in base snapshot 002. They
are used by both the generator and runtime. All twelve num and color files
and the base file matched their sources byte for byte. Building from a
directory containing only the join script and K sources succeeded for
both libraries. The integration constants are exported by K, compared
with the Rust constants and copied to the adapter at build time.

The current replay includes 166 vectors, two K-only misuse tests and a
separate schema test. All 169 passed across the three builds. All 57
mutations produced a named runtime failure, including the 13 audit
changes that alter behavior. For the three additional arc vectors,
`bash oracle/reference.sh replay-arcs` exited 1. Its result was 0/3
passed on optimized native, sanitizer and Pilot. The failing tests are
test_svg_arc_0, test_svg_arc_1 and test_svg_arc_2 in table order.
They are outside the 169 passing tests. The main gate runs that separate
set through the native API and records the differences and failure exit.
