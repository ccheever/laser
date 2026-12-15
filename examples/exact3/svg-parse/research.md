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
View boxes. 523 strings with seven preserve values agreed, including signed zeros, empty boxes, unicode separators, inversion and application. Intermediate components and vectors fit fixed K stack storage.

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
