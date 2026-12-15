# Experimental comparison

The first slice uses caller storage and no heap in K. The native harness
links the unmodified crate and the generated ABI. The linker executables
came from the Rust toolchain via a local PATH entry. Clang initially
reported `invalid linker name in argument '-fuse-ld=lld'` and then
`unable to execute command: posix_spawn failed: No such file or directory`
for the versioned Wasm linker. The script supplies that alias under scratch.

Baseline rule chosen before measurement. Compare repeated matched calls on
resident input, one optimized pair, retaining both samples
and checking output. Report process peak RSS and elapsed time without a
production parity claim. No host callbacks in this comparison.
The header-only text scan matched 4096 inputs. Lean approved 13 of 16 sites on both widths. Baseline workload is scanning to the last record for text.

## Vector replay

The vendored base text snapshot is identified by its original commit
in vendor/base/snapshot. It replaces local UTF-8 validation. Its Unicode
tables increase the Wasm size, and its two tests contribute to the totals.
The harvest includes only operations listed in evidence.json. Rust test
helpers run against the stock implementation. This initial run predates the integration adapter.
Harness bring-up failures included `expected item after doc comment`,
`cannot find struct, variant or union type Row`, `use of undeclared type Dynamic`
and `requires panic strategy abort`. Trimming at a declaration boundary,
importing the two types and matching the release panic strategy fixed them.

The first seam replay failed test_canvas_vectors_204 and _216 on all
three arms (pilot=Ok(0)). Spelling the literal backslash as \x5c fixed the
surrogate pair and diagnostic. Each mutable argument needs its own edit.
Canvas allows missing and interior base64 padding and a final one-digit
chunk, so seam.lsrk has its own decoder. List refusals compare categories
and final ID sequences. They do not yet compare rendered diagnostics.

The first causes mutant (`&` replaced by `|`) survived 79/79 tests.
Rotated masks have equal bit counts so the two subset directions agree.
Added a second operand of 1 for every mask, retaining all original vectors.

The enlarged harvest matched all 1,166 Rust vectors on the three native
arms and Wasm. The second cause input killed the surviving mutant.
The image allocation boundary uses caller capacity as an explicit limit.
There is no allocator failure simulation or real host measurement here.

Compiler update dc92ac9b permits importing flat integer records in native
code. The join still serves Wasm and functions passing records between
files. There are no duplicate declarations to remove.

Attempting to parse the entire case language as numeric arguments failed
with "number `createLinearGradient(0`", "number `ctx.createImageData(2`"
and "number `new Path2D(...)`". The numeric harvest selects supported
calls before tokenizing their operands. It does not cover the skipped
calls. Whole Rust lists still feed the validator. Two new bad escapes
exercise cursor continuation after a non-ASCII escape.

The first full recorder verification failed with 29 Lean cutpoint errors,
including "canvas.function 19 failed Lean cutpoint check". Naming loop
bounds and isolating a capacity check in canvas_write_call fixed that.
The successful check still leaves residual arithmetic and access sites.
The outline comparison observes counts, closed state and active point
bits after each step. Unused slots have no visible meaning.

At dc92ac9b, 1,424 harvested vectors passed 123 tests on all three
native arms and Wasm, 28 source mutations failed, and the linked lists
passed 4,096 additional checks. The adapter passed 26 original and 32
painter dash tests. The context and detached path rows stay at rung 2
because their entire call surfaces were not replaced.

Private numeric code comes from the shared base snapshot. canvas_size_string
uses its shortest-digit routine with the exponent thresholds for JS,
including signed zero suppression. The font suite harvests all 16
shorthand inputs from the original test file, the fixture assignments
and generated edge cases. Image state replay covers ready, broken,
pending, drained requests, subscriber order, releases and re-requests.
The arena retains input offsets until the batch ends. No concurrency
or cross-thread host rendering is simulated.

The first font adapter build failed with "unresolved import
crate::font::TextEngine". The script matched a method in the adapter
it had just inserted. Removing the original bodies first preserved all
trait declarations. The rerun passed all 58 tests across both packages.

## Angles, curves and SVG paths

The geometry port uses the exact remainder algorithm from WORKAROUNDS
section 24, the SVG double-double arithmetic from d24040ac, and an
extended local range reduction for binary64. The original SVG reducer
lost low bits near a quarter turn. The isolated comparisons for entries
14, 15 and 19 showed one-bit differences. Retaining three 53-bit blocks
and extending 2/pi to 1280 bits fixed those inputs. At entry 23 the
host cosine bits were bca72cece675d1fc and the extended reduction gave
bca72cece675d1fd. Using split pi/2 subtraction in the first quadrant
transition recovers the host rounding. No tolerance is applied.

Integration then exposed a missing vector with the message
“arcTo outside the collinear tolerance keeps the arc: record 1”.
The initial scaled hypotenuse was 100.00000300124996 for (100, 0.0245).
The stock value was 100.00000300124995. The difference propagated
through acos into the tangent distance. The revised algorithm corrects
the square root by the residual from a double-double sum of squares.
The five tolerance cases now run in the differential check. These tests
cannot establish all-input agreement with platform libm, especially for
atan2 and values near cancellation. No Rust math shim is linked into K.

The next replay adds host metrics and image data. An intermediate build
failed 169/177 on Pilot with “slice load on Unit”. The native builds
returned true. After extracting canvas_position the existing raw argument
was already a slice. Removing as_slice fixed all eight cases. The three
native builds and Wasm passed 177/177 and the integrated tests passed
26 + 32. Array length and row validation, draw preflight and clipping,
same-space pixel writes and the positioning after a host measurement
now run through K. Rust retains host allocation and handle identity.

Compiling a full replay per canvas mutant spent most of the time on
unrelated tests. witness.py selects the relevant family, takes its
verbatim calls and reachable declarations, checks that unmutated build
first, and falls back to the full module for any survivor. The unmutated
main check still runs every case together. The earlier composite
mutation was a context state check. A separate extent mutant now
targets the operator predicate itself.

## Pixel conversion and paint

The color lane's c6bfc3c3 snapshot supplies CSS parsing, conversion,
gamut math, serialization and its num snapshot cb780bfc. The copied
files under vendor/color retain the libm license. They supersede
the older common.lsrk from the SVG subset. The motion checkout had
no CSS module, so color.lsrk supplies the subset for the canvas
interface. The wide-link state crosses explicitly. The adapter retains
the host type identity and stores the flag for its module. It does not
reproduce the process-wide interaction between all Rust motion users
and the canvas link function. Public Rgba methods are still from motion.
Contexts route legacy serialization and wide parsing through K.
The initial build rejected compound multiplication with “invalid
assignment target”. Explicit multiplication works. Named record
initializers still need declaration order. The diagnostic was
“[LSR0109] expected constructor field alpha”.

The harvest covers every alpha byte and both directions of pixel
conversion in addition to the 2,056 cases from the previous run.
Host and context allocation, pattern IDs, per-handle identity, cross-list
persistence, fonts supplied by an external engine and arbitrary chains
of object calls are outside the standalone numeric recorder. The first list comparison
checked error categories and the IDs published at each refusal. Independent library builds passed without the reference tree.

One run of `./check.sh bench` scanned the same resident list of 64 lines
followed by StrokeText. Both processes asserted 100,000 true answers.
Peak RSS includes runtime costs. This shared-host sample is descriptive
only.

```
Scan a 65-record drawing for text
rust 100000 calls 20050840 ns
rust peak RSS 2140 KiB
k 100000 calls 15235077 ns
k peak RSS 2240 KiB
```

## List publication and layout

After the color integration, 2,588 vectors ran in 221 tests per arm,
59 mutations failed, and the original 26 + 32 Rust tests passed.
The next revision keeps the category oracle and adds exact message
bytes for both semantic checks and structural decoding. The checks also
compare object IDs and every record boundary. The Rust overlay borrows
the accepted spans and uses K at runtime for scalar extraction, writer
publication, validation, indexing, text conversion and description.
The Rust enum declaration, iterator facade, backing Vec and the getters
on it remain. The row stays partial. K flags invalid writer arity as a
refusal where a Rust debug writer asserts its caller invariant.

The layout implementation uses num's fixed and shortest formatting.
The Unicode 18 table stores the toggle points of the scalar escape
property. It was generated once using the installed Rust toolchain.
For supplementary inputs the oracle includes 32 seeded strings with
16 random scalar candidates each. It also tests control characters,
quotes, a combining character, invalid Unicode values, positive and
negative infinity, negative zero, sub-millidecimal numbers and the
largest finite binary64. Truncation follows the original line budget,
including the reserved last line. Empty output and the malformed-list
marker have separate vectors.

A scratch overlay edit marked the geometry module's test-only imports
with cfg(test). The extractor then found that marker before the test
module. Rust reported “error[E0428]: the name round_rect is defined
multiple times” and duplicates for Matrix, Seg, Radius and two imports.
Searching after the radius declaration preserves the original test
section once. The corrected overlay passed 18 unit tests, 8 cases
tests and 32 painter-dash tests.

The integrated list revision passed 244 tests per arm on 2,849 vectors
and refused 74 seeded mutations. Lean approved 5,275 sites and retained
1,445 residual sites on each target. The 4,096 ABI scans, 26 canvas tests
and 32 painter-dash tests all passed. The single timing pair above
preceded the list description work. Its header scan did not change.
