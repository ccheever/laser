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

## Compiler 378c10b8 and mutation follow-up

The fresh Rust 1.100.1 harvest contains 3,066 vectors. Both native64 and
wasm32 Lean runs approved 5,873 sites with 1,607 residual in the main
module. The 274 tests passed on each native arm and Wasm. The separate
seven private tests passed on the same four executions with 698 approved
and 453 residual sites per target. The test module and library are
assembled in a fixed order with duplicate checks. The variable-needle
control now works. Caller storage, typed f32 operands and 1 MiB Wasm
stacks keep this implementation independent of the old arena and
integer-slice issues. The timing pair above is from the earlier pin.

The command stream now carries a four-number path cursor, outline and
EC2D bytes. An append consumes a detached snapshot, including self-add
and singular transforms. The oracle compares 32 detached streams. The
image table runs 32 streams of 40 events each both continuously and with
compaction and reentry after each event. Rust owns the external handles,
locks, image generation cache and exception spelling. Numeric batches
still lack full live context dispatch. The object calls in evidence.json
are integrated at runtime.

Keyword changes, spacing, the estimate or measurement request, metric
sanitation and font command suppression run in K. The caller holds the
parent context slots and invokes a host engine for request 2. List
construction and iteration use K state and offsets even though Rust
owns the allocated buffers in the adapter. The font, text, geometry
and list rows join seam and outline at rung 3. The active integration
results are 18 unit tests, eight case tests and 32 painter-dash tests.

The wider geometry harvest exposed a real K mismatch. Both native
executables and Pilot returned false for the signed-zero ties.

```text
FAIL test_canvas_probe_32: pilot=Ok(0) arm1=`test_canvas_probe_32 0 0` arm2=`test_canvas_probe_32 0 0`
FAIL test_canvas_probe_33: pilot=Ok(0) arm1=`test_canvas_probe_33 0 0` arm2=`test_canvas_probe_33 0 0`
```

Keeping the later factor on equal scale fixed roundRect. The tests also
exercise 33 sine/cosine exponent cases. This comparison samples binary64
results and gives no all-input rounding guarantee. Separate ULP tests
exercise both directions of a full-turn sweep rounded exactly to tau.

An initial joined build reported `[LSR0002] expected binding name` for
a local called out. A rename fixed that. Lean cutpoint failures in
canvas_replay_images and canvas_replay_detached went away when output
publication moved to helpers. The supplemental truncation and capacity
loops needed the same treatment. The first integration run failed with
`error: missing documentation for an enum` at ColorSpace. The overlay
had dropped an adjacent doc comment. Narrowing that replacement kept
the original comment and the original missing-docs lint. The check
resumed at the native comparison and reran both integration packages.

The latest per-file sampler runs in oracle/kmutate.tsv total 481 faults,
406 refusals, zero timeouts and 75 survivors before follow-up. This
includes zero eligible faults for the types and two data tables. The
per-file results are a development record. Replaying the missed sites
with private tests exposed missing coverage of exact-capacity output,
truncated font headers, quoted family escapes, a zero-length tangent
with an infinite opposite point and full-turn equality. The sampler
also changed an exclusive range to an invalid inclusive token. When
the relevant function was selected the compiler rejected the mutation
with `expected exclusive upper bound '..<'`. No such diagnostic counts
as a failing named test. Equivalent changes and their reasoning are
in mutation-survivors.tsv. No claim of exhaustive mutation coverage.

The first named run reached `iterator did not produce a failing test`
with 274/274 passing under mutation. The opcode sweep supplied 1.0 for
every operand. It could verify the record length without detecting a
reused index. test_canvas_private_write_iterator checks the raw words
for negative zero and a noncanonical NaN payload at different offsets
and that end-of-input leaves the result unchanged. The mutation runner
now joins private tests with each relevant family, including tests
with a suffix in their name. It isolates jobs by directory. The fresh
run rejected all 88 named faults with actual failing tests. The iterator
mutant failed on all three arms.

## Archive audit with compiler 378c10b8

The earlier trigonometric and residual experiments are historical.
vendor/libm contains unchanged files from base/libm at 95645d51d.
The curve, rotation and SVG callers use those implementations. The
reference workspace substitutes calls to a small libm 0.2.16 package
and measures std on each identical operand tuple. The separate
integration workspace retains the original test sources. The 420
scalar comparisons on Linux x86-64 differed 14 times by one ULP,
with no class differences. The 3,067 reference vectors match K.
NaN arithmetic results compare by class. Raw payloads in lists and
signed zeros still compare exactly. The check also rebuilds the
escape table from the pinned rustc and compares every scalar.

The tiny-angle shortcut skipped a cosine rounding transition. The new
curve input is close to 2^-26. New private cases exercise exactly two
quarters after tolerance, acos just outside both endpoints, a seventh
dash operand, reverse transforms, reset and detached cursor publication.
They also separate malformed image state from missing space, exercise
the last usable color byte and check exact fits for error messages.
LSR0010 on a shift inside a boolean expression required parentheses.

All 25 local implementation and data files went through kmutate. The
latest samples listed in oracle/kmutate.tsv contain 528 faults with
432 refusals, 96 survivors and no timeouts. These are samples during
development. The new tests and the entries in mutation-survivors.tsv
follow up the accepted changes. Focused checks of the 20 remaining
nonequivalent samples in the newly covered files all failed under
mutation. The first attempt to reproduce an operator change by text
replacement also changed the spelling of cursor. Replacing the
operator token alone reproduced a test failure.

The archive passed 274 main tests and 18 private tests on each of
three native arms and Wasm. Lean reported 5,892 approved and 1,658
residual main sites plus 1,931 approved and 1,082 residual private
sites on each width. All 88 named faults failed tests. The original
26 crate tests and 32 painter dash tests passed through the runtime
adapters. The frame constructor remains verified only. The two
snapshots for paths and images are still caller-owned.

## Independent audit follow-up on 2f0700f0

The previous test data came mostly from parsing CSS shorthand. That
cannot construct every public Font. With the original K, the new replay
reported failures in test_canvas_public_font_spacing_0 and
test_canvas_public_font_spacing_12. Calling the existing num_js on the
public size bits eliminated the hand-written unsigned formatting path.
For spacing the upper bound is the length of the entire input plus the
numeric spelling. The first letter can introduce an exponent and all of
its digits remain part of the suffix. A fixed bound on CSS unit names
would still reject valid inputs.

The local exact-motion CSS interface still uses the color parser and
conversion tables. The old color math and trig files are gone. All
base and libm sources now match snapshot 006, checked on every build.
The original exact-color crate already uses the pinned libm directly.
For the platform comparison the log reader now streams both harvest
and generated inputs so it can count calls without storing the trace
in memory.

A test can compare equal values while taking the wrong implementation
path. The integration trace records successful ABI returns and pins
caller locations. The three opcode operations initially appeared to be
one because track_caller points into the ops! invocation. Three forwarding
functions outside that macro make their calls distinguishable. The
94 sites include both seam functions and the previously undetected
causes, sealing and pattern checks. Each fault runs in a new process
with a fresh trace directory. A trial returning zero at every site
timed out in a buffer retry. The final fault driver returns an explicit
ABI failure outside the audited value stubs.

The Linux archive check passed with 3,078 Rust vectors, 275 main tests,
22 private tests and 89 named faults. One additional comparison runs
alongside the 26 crate tests and 32 dependent tests. The seeded native
generator runs one million inputs for each reader in evidence.json.
A single benchmark sample of 100,000 text scans took 13,642,378 ns in
Rust and 11,427,463 ns in K with process peaks of 12,096 and 11,716 KiB.
These are shared-host observations.

## Audit F1–F4 and compiler update 5

The verifier now distinguishes reaching a call from depending on its
answer. The trace records each test that reaches each successful ABI
return. Original tests run first during fault injection. All 95 sites
had a named failing test with exit 101. For 28, including the new path
error operation, the original tests did not detect the bypass. Those
sites depend on the additional comparison with the original API.
The witness list and test origins are in evidence.json.

The outline recorder now observes moves after one, two and three
points. The estimator vectors compare every raw metric, including
descent. The reply generator includes form feed and vertical tab.
A further mutation showed that detached stroke replay could not
observe a lost fill operand. The private paint test now checks both
fill rules and both clip rules as well as the operand-free stroke.

The color snapshot comes from 49a000de2. The original code and the
shared libm reference still differ on some platform calls. The measured
maximum was one ULP with no class mismatches. The 256-byte canonical
color output buffer remains a bound of the adapter. The audit did
not find an input that exceeded it.

Compiler update 5 approved 6,026 of 7,647 main sites and 1,999 of
3,008 private sites on each width. The remaining checks run at runtime.
The original and instrumented tests passed. The comparison used
3,126 Rust vectors, 279 main tests and 23 private tests per target.
All 95 named changes produced a failing test. A fresh scratch tree
uses independent copies. On repeat runs the harness deletes stale
entries, restores symlinks and reuses only byte-identical regular files
with matching size, timestamp and mode and a single link.

For 100,000 text scans, Rust took 17,933,055 ns and K took
9,170,851 ns. Peak process RSS was 11,876 KiB for Rust and 12,044
KiB for K. This is a single shared-host sample.

## Update 6 on 335a4d45

K owns the live scalar pen record, keyword resolution, write suppression,
dash validation and duplication, the eight-entry FIFO and its byte pool.
Paired setters return both operands under the context lock. K also
interns image keys, copies detached path state before self-addition
and constructs default frames. The host provides allocated backing
storage and synchronized handles. The case harvest adds 23 query
prefixes. One million assignments per numeric field and dash compare
Rust state and command bytes, including negative zero, infinities,
NaN and subnormals. The companion cache test checks 1,000 steps and
exact storage boundaries.

An early run passed replay but failed Lean cutpoint certification in
canvas_replay_getter and three callers. Separating the output formatter
preserved the query inputs and passed both widths. The final cache
boundary additions were also run against the same ABI and produced
the same differential counts and probe output.

The separate private module passed 27 tests on each target.
Its Lean result was 2,114 approved and 1,039 residual sites per width.

A clean source archive at 66f54d50c passed 3,149 Rust vectors,
281 tests on the three native arms and Wasm, and 102 named mutations.
Lean approved 6,138 sites on each width and retained 1,696 checks.
The integrated tests passed 26 original cases, 1 supplemental
cases and 32 dependent cases. All 103 instrumented bypasses failed
a test, including 31 that required a supplemental comparison.
The file sampler refused 288 of 296 changes with 8 documented
equivalences and zero timeouts. Per-file pins are in oracle/kmutate.tsv.
A plus sign marks a sample spanning the Update 4 to Update 5 switch.

Platform math differed from the libm reference on 50,867 of 1,874,942
scalar outputs with a maximum of 1 ULP and 0 class mismatches.
For 100,000 65-record text scans, Rust took 17,737,247 ns at 12,008 KiB peak RSS
and K took 15,133,089 ns at 11,980 KiB. This is one shared Linux host
sample and covers only the named operation.
