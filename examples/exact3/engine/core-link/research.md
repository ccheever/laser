# Core link study

## Node kinds

[observed] The Rust harness takes all 15 paths from the colour admission
test and adds 42 synthetic node tables, including the empty table, first
and last hits and a seeded stream of kinds. A successful result is one
boolean. K scans the loan directly and allocates nothing. Rust decoding
and materializing the lane of kind bytes remain outside the scan. The
mutation changes the image tag. No inference about colour admission itself
follows from this test.

[observed] Stock Cargo tests fail before execution with E0063 on missing
`Links.clipboard` in body.expr and products/panel.expr, among others.
The twenty .expr fixtures all omit the required field. Building the two
libraries directly allows a differential without changing fixtures.

[observed] Nine alternating pairs of 30,000 image scans with 14,000
hits each gave medians of 1,141,542 ns for Rust and 7,438,542 ns for
K including ABI packing, a ratio of 6.52 ([timings](bench.csv)).
Both callers used rustc -O on the same Cargo dependencies. Rust reads
the original iterator. The K caller allocated and copied up to 420
bytes per call. Neither measurement includes decoding the 15 plans.
The result does not isolate the cost of the K loop. The next comparison
should reuse a column of kind bytes on a retained plan.

[observed] For five more alternating pairs on this Mac, each process
ran just one arm. Median maximum resident set size from /usr/bin/time
-l was 3,964,928 bytes for Rust and 4,063,232 for K ([RSS](bench-memory.csv)).
The runs were on a shared host. These are whole processes including common plan
storage, harness, linked code and allocator. The small median difference
does not measure the cost of the loan. No whole-crate benchmark ran.

## Update 7 changes

[observed] The baseline at eaad05b00b ran before these changes. It
passed 2,012 replays. Both full builds failed on the pinned expressions.
No coverage row changed status. These are additional pieces of partial
files, with their remaining shared contracts in [the lead notes](NOTES.md).

* lib.rs now orders and deduplicates resource IDs by decimal spelling
  before writing the fetch selector. Four-bit digits 1 through 10
  reserve zero for the end, so the order is 1, 10, 2. A u32 has at
  most ten digits. Binary search and shifting can take quadratic time
  for reverse order. The reference probe takes the set construction
  and formatting statements from the pinned emitter. Rust still
  computes page and admission facts. The layout and Tier 2 decoders
  bind K output bytes to static literals without caches.
* style.rs now resumes after each typed parse or arm reply. The K
  instruction cursor requests only direct returns and jumps to the last
  byte. Refusal stops both scans. The reference records every parse
  and arm callback in order, including those before a malformed suffix.
* paint_values.rs now converts easing variants. Cubic checks run after
  narrowing to f32. Tests vary each axis independently through signed
  zero, subnormal inputs, infinities, NaN and rounding across 1.0.
* predicates.rs projects closed binding outcomes as edits in source
  order. K updates four nested side and ink records and checks the
  final inherited text colour. The stock reducer uses the original
  initializers and final loop. The wider plan check exercises the
  projection through the public colour query.
* math.rs now stores five-word scalar rows in a shared buffer. K scans
  it under a borrowed lock, chooses offsets and requests growth. Only
  comparison owners need a typed table. Two u32 header words and a
  u32 slice length limit one loan to 858,993,458 rows. This ABI does
  not cover a larger Rust Vec. The owner and synchronization boundary
  remains mixed.
* grid.rs now calls one K controller to append parsed tracks, retry
  growth, update the sorted index and select the installation outcome.
  The raw parser and typed installation remain in the adapter.

## Text, fonts and drivers

[observed] K writes ordered font JSON and distinguishes an omitted file
from a short output loan. It uses the same escaping as fonts.rs, including
hex backspace and form feed. The oracle covers repeated names, empty
names, missing references, generic members, control bytes and Unicode.
The first nested serializer failed the Lean cutpoint gate at function 56.
Taking a group count as a helper argument made each loop verifiable.
The Rust callback types cannot be expressed as K record fields. A fixed
join reuses the unmodified core-plan display implementation, its types
and plan instruction layout, and base snapshot 007 text and radix.
The projection in oracle/projection.rs extends the core-plan display
test projection. It transports table rows and string bytes.

[observed] The promotion selector derives the SVG skip bits unless an
explicit set replaces them, then calls the shared promotion function.
The vectors duplicate nodes under SVG roots and override the set with
both empty and nonempty choices. Ordered node, property and reason IDs
and dictionary bytes are compared. Layout vectors cover all 25 driver
results by using the public layout query and the Tier-2 product emitter.
Development selects tabs, accounts and full theme at runtime. The two
Rust constant expressions are emitted by cl_dev_catalogue before
compiling the scratch library. The shim binds the returned selection
to typed source descriptors. It still calls the mixed dynamic(column)
constructor in lib.rs.

[inferred] Layout and directory lifetime examples illustrate how to
reserve and publish at one owner. These synchronous scans need no
persistent directory, release queue or interned blob graph. No code was
copied from those two examples. Font storage currently crosses the ABI
as an output loan. The adapter's retry allocation costs are unmeasured.

## Commands, clipboard, paint and tracks

[observed] Six command decisions now use the byte string and the full
u64 arity. The shared Rust table projection enumerates each_code
spans. K follows aliases, decodes calls through cp_bytecode_step and
ce_instruction, and checks clipboard modules, action reachability,
shadowing and argument counts. Clipboard assignment and the
grant check are separate decisions. Base 007 pull, ASCII and text let
K match escaped keys and values, including replacement by a duplicate
key. The Rust Value entry lends keys and string spans of array members.
It never reparses a serialized Value. The path entry reads only on
request and returns bytes, missing or an OS error. K parses bytes,
orders parse and arity failures and reports file, line and column.
The already-decoded entry maps status codes to static Rust messages.
The raw manifest path writes diagnostic bytes in K.
The paint path reads binding code and the original string pool.
cp_literal identifies literal kinds. K selects layers, keeps ordered
animation and press indices and applies the shared opacity and scale
tests to parsed numbers. The first wider fault
runs exposed gaps at SVG and tag bounds, reversed and empty code spans,
and the two-byte None encoding. Those cases are retained in the private suite.

[observed] Grid input is the kernel's canonical CSS. K writes five
words per track, in core-layout order. The grid solver and driver are
outside this lowering. The style placement loan carries parsed lines.
K uses base 007 fields and number for direct binary32 conversion. The
point and percent paths reject signed overflow and round-trip loss.
A second reference rlib appends accessors to a scratch source copy to
observe private units, placement and track results. No original body
changes. Inputs without a kernel parse are distinguished from ordinary
track vectors by probing the private lowerer separately. The release Wasm test stack uses 131,072 bytes for 4,096 outputs.
The separate debug mutation build needs 262,144 bytes. The library
takes the output as a loan. The installer loop uses indices into the
original templates. After successful parsing K retains the last
occurrence of every ID and installs in ascending ID order.

[observed] In the earlier projection Rust accumulated a Vec of optional
track vectors. Now cl_template_append lowers directly into the tail of
a word loan and publishes the new offset only on success. K requests
space for up to 4,096 tracks if lowering fails with a short loan. An
invalid template can therefore require a retry before refusal. An empty
template commits without growth. The caller may discard any unpublished
tail but must keep the earlier prefix across a resize. This trades an
extra lowering attempt for avoiding a separate typed vector per input.
Duplicate IDs still occupy space until the end of the operation. The
bridge materializes only the selected slices for the Rust installer.
The mixed comparison captures the installer map for a real two-column
plan and changes the grid controller reply. The kernel raw parser and template
discovery are still Rust dependencies.

[observed] The first storage sweep missed a fault that added the used
prefix to total capacity instead of subtracting it. A full 20,480-word
prefix followed by another track must request 40,960 words. Other
survivors at the representable limit and a single end slot have the
same observable result, as detailed in mutation-survivors.tsv.

[observed] The box lowerer uses the same kernel patch as Rust. The
adapter projects the row and relative unit, carries raw float bits
and returns the original dimension on an interning request. K chooses
hairline, em, fractional points, exact CSS basis points, calc, inset,
keyword or math fallback. The literal parser, signed length policy and
schema are from core/fonts. Both signs of the largest finite em value and of infinity are frozen.
The probe checks the original dimension
behind returned IDs. The interner test compares the actual assigned IDs.
The style entry still needs kernel parsing before these decisions.
cl_returns decodes forward branches and local drops through the shared
instruction reader. A backward jump, short operand or non-returning
suffix refuses the template.

## Math and CLI

[observed] K writes all 28 MathOp formats with raw float bits. It
checks environment dependencies and appends live inputs, including
the one-input partial change when a root would overflow u16. The interner
issues lock, opaque comparison, retention, decode, unlock and growth requests. K compares
payloads with signed zero equal and NaNs unequal. The host supplies
opaque Compare equality and keeps the typed objects under its mutex.
The lowered leaves include all ten viewport units. The vendored
core-layout font evaluator returns size and read flags over an explicit
stack. Compare trees, fallback substitution, general eval_ops and
driver callbacks still go through Rust. Math formatting compares raw
bits because those bits are part of the emitted source.

[observed] Update 6 permits statically selected private K visitors.
The callback probe now requires a concrete K call site. The stored
function pointer in Links is still refused. A per-invocation arena of
shared numeric records does not provide the process-wide synchronized
lifetime or the opaque kernel comparison owner that the interner needs.

[observed] The binary adapter holds the files, plan and generated bytes.
K owns a six-word continuation, options, output order, stderr text and
exit code. A single synchronous request is outstanding. The shim only
executes the requested library or OS operation, converts errors to text
and returns the completion. No cancellation API exists on this binary.
A local identifier rename accidentally changed the usage placeholder.
The two usage vectors and binary comparison both exposed this mismatch.
The corpus includes a generated font file, a Tier-2 diagnostic, a link
refusal, read and write errors, invalid bytes, unknown flags and grants.

## Product, native and query boundaries

[observed] The product vectors cover 49 combinations of plans and
emission options. The K code computes the row and property masks and
writes the ordered source expression. Rust still admits the plan and
projects membership in the resulting counts. Eight collection cases
include the mapped two-key input of selected.rs, the five distinct
inputs from the served link-map test, the shipped notebook and a
served-order variant of the two-key input. K gives served order
precedence over the composite window. The collection reader and the
six public declaration and notebook facts come from Rust.

[observed] In bodies.lsrk the sorted set holds indices into a read-only
code pool. The K writer skips empty bodies and deduplicates identical
bytes at different offsets. It checks development bodies with ce_lower,
calls ce_linked_body for release output and returns the first failure
in byte order. The 36 comparisons include malformed branches, common
prefixes, session off and a short destination. K also chooses all
native, UIKit, AppKit and development flags, the common emitter
profiles and terminal wrapper. Rust still performs the admission,
style composition and final common template in emit_for.

[observed] The node walk selects tab bars in multiple passes and checks
the last dataset for unconditional gesture ownership. Refresh results
retain handler and binding order. Rust copies the node, route and event
columns and looks up the enclosing region parent. The 67
query vectors compare the combined command, href, dialog and clipboard
flags. The core-plan word domain handles closed alternatives. An open
href may be external. Single-slash paths stay local and double-slash
paths do not. Malformed private descriptors and short loans have
separate tests. Operand validity belongs to plan admission.

[observed] cl_surface consults the schema image for material and
button names and decodes safe-area and scroll-edge flags. The
Android decision tests the shared whole-turn predicate on supplied
angle bits. The host still asks Rust for the planar style projection.
The two role probes in the lane report show why absence of accent
is insufficient to establish the literal-colour policy.

## Shared callers

[observed] Apple uses the active column differently from the parser's
specialization. Both dynamic variants already advertise IMAGES in
their property mask. The extra paint bit is independent of that mask.
The [published records](EXPORTS.md) distinguish the paint, region and
style masks. The Apple differential compares both choices on every
combination of the six original and six rebound columns. The mixed
Rust const functions still construct typed function pointers. A K
client receives dispatch table slots and owns a copy of its selectors.

[observed] The difftest observer uses session 1, the root location,
default constraints, Web and a launch snapshot. The K boot cursor
retains each provider handle and the exact bits of the supplied clock.
It only publishes after support checking and boot succeed. The mixed
adapter now obtains its text column, parser, property mask, paint rows
and facts selection from that K constructor. Core-plan's Rust
Admitted::new performs transfer, admission and support checking in a
single call. It and boot_with_facts still own the real provider work.
The explicit K cursor exposes each substep to independent K callers.

[observed] A basic text plan and a tabbed plan alone never exposed
host facts. A third contract with an exactTime resource yielded 12
observable snapshots. The test compares both the bitwise session
clock and the retained host facts or the complete provider error.
The CLI comparison covers native targets, preview, origin, clipboard
and account flags. The K client also exercises sparse and explicitly
empty refusal sites, source identities, malformed guidance packets
and the SVG repair. The host tools retain platform admission, source
range mapping and presentation. No consumer was edited here.

## Sources and local helpers

[observed] The 48 library dependencies and six shared-module dependencies
match their provider copies. The five core-eval files match
engine/core-plan/vendor/engine/core-eval as a set for the bytecode join.
The newer standalone core-eval adds a routed field to private CeFrame.
The joined source declares CeFrame but never constructs or reads it. Base comes from base/snapshot/007. The plan
layout comes from engine/core-plan/display/vendor/plan. The engine
and kernel paths mirror the corresponding lane directories. The
join skips the second base_compare and strips schema self-tests.
The provider list selects required declarations from core-eval,
core-plan native and paint. The join takes CoreDedupStamp and CoreTouchStamp from the
shared core journal alongside the current core types. All shared files
are vendored unchanged. The
updated plan alias reader checks the next span before following it.
Neither a Rust build nor any transcription step is needed for
`./check.sh build`.

Local work replacing standard library or host operations includes
these helpers.

* cl_trim and cl_eq handle CSS spans with shared Unicode and byte
  primitives. The byte comparisons with variable needles use
  base_compare. The fixed probes use literal needles. The silent
  result audit also checked duplicate and unresolved names, float
  literals, signed 64-bit slices and Wasm frame size. Base 007
  supplies strict escape validation. The current compiler checks
  names and supports variable eq_at and f32 arithmetic.
* cl_quote emits the exact font escapes. cl_json_word, cl_read_grant
  and cl_app_manifest use base_pull and base_hex4_strict in place of
  serde_json for file input. No derive or Rust JSON parser in the
  adapter supplies that answer.
* cl_units implements the round-trip test. cl_tracks implements
  canonical grid lowering. cl_grid_configure replaces the ordered
  map decision and cl_body_order uses sorted indices for distinct
  borrowed slices. cl_table supplies the lock protocol. cl_step uses
  a six-word continuation instead of retaining argv loans.
* The Rust projection lends tables and output storage, binds tags to
  Rust values and retains static dictionary strings. The mixed paths
  call genuine Rust dependencies for the gaps in coverage.csv. No
  fabricated session, tree, kernel patch or admitted plan was used.

## Evidence and misses

[observed] A forwarding contract observer runs five unchanged Rust
test targets with one test thread. The targets passed 2, 1, 2, 25
and 18 tests. Successful compilation in 45 of those 48 functions
supplied 184 plans. Only the image, native-view and vector queries
are replayed for those snapshots. They precede any subsequent plan
edits by the tests. Additional vectors exercise other queries and
synthetic data. None of the 20 test files is credited as fully
replayed. The separate private probe library exposes intermediate
results by appending accessors to a scratch copy. It leaves production
bodies intact. The ordinary reference library is built unmodified.

[observed] Early mutations survived in the tag bounds, SVG bounds and
paint spans. Added tests distinguish an empty span at the end from a
reversed span, and a truncated record from an exact boundary. A
NativeProps count was read as u16. Both the malformed and the corrected
u32 encodings now have cases. The CLI rename produced 710/712 on the
earlier suite. Restoring the original usage text fixed both comparisons.
Running product_native from the scratch directory gave 24 passed and
one failed on a relative application path. The observer now uses the
original crate directory. The served variant initially saw the CLI's
app.json and failed with manifest-required. It now has its own scratch
directory. No checked-in application or expected output changed.

[observed] A generated canonical grid case exposed a zero-count
repeat that emitted a track. The fix validates the group and emits
nothing. The incomplete `calc(` suffix also has a vector. Rust's
private lowerer leaves that suffix unconsumed. These cases make no
claim about GridTracks::parse on raw CSS.

[observed] The gate builds the reference with locked offline Cargo,
uses the reported artifacts and links a separate ABI crate. It
changes the reply of one named ABI function at a time in a scratch
build after first requiring equality with unmodified Rust. All 985
checks agreed across 81 entries, including private callers. The eight
early Rust returns before border reduction are checked separately.
Each K-decided result gets its own challenge. A failure on any plan
persists for that entry. The discarded-reply control identified each of
the 81 entries independently. Returning a Rust mask only when a route
has a tab failed just development. The three Tier 2 wrappers received
96 challenges across 16 apps.
A Rust return after K only on SVG plans exposed one missing entry,
plan_tier2_text_promotions. The earlier suite accepted that change.
The observer keeps failures even if a later plan consumes the reply.
The CLI comparison uses both real main bodies with controlled streams,
files and exit. A separate process comparison uses real files.
[The audits](AUDIT-RESPONSE.md) exposed holes in the old global
counter. A scratch reproduction now identifies all 11 affected entries.

[observed] The old core-layout evaluator selected the wrong sign for
equal viewport dimensions. Four newly frozen Rust cases failed on all
three arms before the refresh. With the provider and target flag updated,
all 149 dimension cases passed. Opposite signed zeros can produce either
zero or the maximum after inversion, even when a direct comparison of
the input dimensions reports equality. The optimized host comparison
uses both viewport opcodes, min and max on all four pairs of signed
zeros. Inverting the result before narrowing made the sign observable
in all 16 comparisons. Three allocation-free checks cover doubling
at and across 2^31 and reaching the last representable u32 length.
These probes do not exercise a physical multi-gigabyte buffer.

[inferred] Reverse insertion into the body and grid order arrays can
move a quadratic number of indices. Interning distinct dimensions scans
all earlier candidates. Repeated ancestor walks can also be quadratic
in a deep plan. Caller loans bound storage but do not bound these scans
to linear time. The image benchmark measures none of those paths.

[observed] The first mutation pass missed faulty short loans, an
incorrect percentage fallback and the terminal data flag. New checks
exercise these along with rejected interner requests. An unchanged
debug grid copy first failed to compile because its stack frame was
163,920 bytes. This was a harness error and earned no mutation credit.
The corrected runner builds fresh joined groups from each copy, uses
forced checks, and limits individual Node invocations to catch loops.
The full release gate always tests the unfiltered join. The surviving
equivalences and their justifications are in [the register](mutation-survivors.tsv).

## Final gate

[observed] The replay suite compared 2,219 frozen vectors, 42 additional
template-store replays, one dimension-store replay and 56 private cases on optimized native, ASan/UBSan with forced checks,
Pilot and Node Wasm. The deliberate image-tag change failed. The
separate deterministic generators compared these cases on the native
ABI. Each row gives the measured number of calls to the tested entry
or group. Generated cases are additional to the frozen corpus.

| Workload | Cases | Observed result |
|---|---:|---|
| Stored dimensions | 698 | Insert, repeated lookup in reverse order, bitwise reconstruction and opaque comparison owners |
| Border override sequences | 1,000,000 | All four sides, inherited text and repeated overrides |
| Cubic easing values | 1,000,000 | All four narrowed words or refusal |
| Open padding programs | 1,000,000 | Parse trace, arm trace and early stop |
| Fetch selectors | 100,000 | Full strings including duplicate and prefix IDs |
| CLI argument lists | 1,000,000 | 916,177 errors. Includes 200,000 extra-operand font commands |
| Authored percentage spellings | 1,000,000 | 592,418 refusals |
| Generated plans | 1,000,000 | 750,000 shared-range plans, 17,000,000 comparisons, 3,000,000 Tier 2 challenges and 148,382 press hits |
| app.json bytes | 1,000,000 | 361,975 decoded, with public error text checked for malformed input |
| Bytecode bodies | 1,000,000 | 975,074 errors |
| Canonical grid tracks and controller polls | 1,000,000 each | 475,321 refusals |
| Commands | 1,000,000 | All agreed |
| Return instruction paths | 1,000,000 | 116,922 positive |
| Scroll-edge words and safe-area sets | 1,000,000 each | 109,522 active cases in the generator |

[observed] The overlay and the stock build both stopped before the
whole suite with E0063, missing field `clipboard` in initializer of
`Links`. The stock diagnostics named body.expr and
products/style.expr. The mixed diagnostics named body.expr and
products/flex.expr. Cargo can encounter different examples first.
All twenty frozen expressions omit that required field. No fixture or assertion was changed.
Ignored release tests also rely on native linker symbols and section
retention that the combined library does not establish. Some other
targets ran to completion through the mixed adapter. No row receives
rung 3 and no test source is marked replayed.

[observed] Lean approved 2,455 library sites with 1,767 residual.
The Wasm test build had 13,940 approved and 3,867 residual. The bad
image tag passed only 2,283 of 2,318 tests. Of 1,278 deterministic
mutations across 33 files, 1,254 failed and 24 were equivalent.
All 33 groups in the [sweep index](mutation-index.json) ran again on
3214567e because the shared join and the replay inputs changed. Each
fault first ran its focused group. The full frozen Wasm replay then
checked each survivor. The 24 surviving changes have explanations in
the register, which also preserves two historical equivalences outside
this sample. The first dimension-store sweep missed the exact
two-word header and a bad cursor on a read. The strengthened tests
reject both changes. The remaining flag mutation reaches only scalar
or mismatched rows, which ignore opaque equality. In the original box
suite changing the em finite check to accept infinity passed. Both signed infinities now have
adjacent finite controls. A scratch copy fails laser_test_cl_20.
Each file received up to 40 faults, including the partial implementations.
No timeout occurred. Every survivor is explained in the register.
The gate additionally rejected all nine named regressions.
A clean export reproduced all 33 retained result groups byte for byte.
The grouped replay probes a sample of each implementation. The
million-case comparisons run separately on the original library.

[observed] The mixed run passed 61 core-link tests with 18 ignored,
21 exact-core-products tests and 54 CLI process comparisons.
The default check ran in 765.21 s from a clean Git export of
578ed66135 with a fresh work directory and warm Cargo cache. It exited 0 for the claimed scope. [Evidence](evidence.json)
keeps both full-build failures with exit 101, marks the full gate false
and records the effective pin per mutation group. The strict mode
requires both unmodified builds to pass. See [the result rows](mutation-results.tsv). The six complete files
account for 700 Rust lines. The six partial files account for 4,728.
All twelve are at rung 2 for their stated scope.
