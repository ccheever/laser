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
