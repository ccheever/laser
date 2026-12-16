# Core engine port observations

## Inset border colour

[observed] The lead slice starts with src/border.rs. The ABI is a u32
colour and a boolean. One K call reads a 1,024-byte immutable binary32
table, computes luminance and shades the channels, retaining alpha.
The fixed input domain makes the nonlinear operation a constant table.
The generator evaluates the transfer in K with base snapshot 005
libm::powf. The committed table builds without Exact3. The check compares
every entry with a locked Rust libm 0.2.16 harness, including all 245
calls to powf, then compares the platform method separately. The K table
needs no allocation or host service at runtime.

[observed] The 264 rows include both colours from the private test's
border, black, white, channel boundaries, threshold neighbours and a
deterministic LCG. The native exhaustive comparison tests both directions
for all 16,777,216 RGB codes with one alpha per code. It establishes
agreement on this host. See [evidence](evidence.json) for all three arms,
the Wasm export and the mutation counts. Initially the change to a 0.015
threshold survived with “16/16 passed”. Adding neighbours on each side
of the cutoffs killed that mutation. The first direct rustc call reported
E0514 because Laser and Exact3 select different toolchains. Resolve rustc
from the Exact3 root. The stock library baseline passed 89 with 4 ignored.

[observed] The benchmark is 500,000 colours per sample with alternating
shadow mode, one warmup, nine alternating-order pairs, equal checksums,
and median elapsed ns including the ABI. On Linux x86_64 the initial
medians were 15,732,108 Rust and 8,807,732 K. See [pairs](oracle/bench.tsv).
Both paths use scalar temporaries, zero per-call heap allocation. K spends
an additional 1,024 bytes in ROM. The standalone K Wasm module was
3,204 bytes. These are storage baselines, not process RSS or a shipping
comparison. The algorithm differs and this shared machine supplies no
noise control. Keep production Rust.

[observed] A native consumer imported CeStackInput from types.lsrk and
passed a three-arm probe at dc92ac9b. The same declaration is usable by
other groups without copying the type. Passing a whole row to a helper
across a file boundary still requires joining or scalar parameters.

## Scene visitor before the pull parser and failure replay

[observed] The scene build request loop in paint/sides.lsrk chooses Cargo
directives and paths. The adapter supplies the requested environment values
and file operations. In scratch the stock build script and adapter produced
identical stdout and identical 7,683-byte visitors on all eight flag settings.
Twenty-two small catalogues exercise empty and missing tables, Unicode,
duplicate keys, omitted fields, ordinary and sparse features, and invalid
JSON. Unsupported features and malformed inputs refuse publication. The
adapter reports the failed step, losing the original panic text. The schema
compiler has a 64-level nesting bound. The oracle compares failure status
and absence of output on these inputs. It does not assert equivalent stderr.

[observed] The JSON image comes from the unchanged schema compiler,
schema types, number and common helpers, and base snapshot 002 (text
and number). Dynamic field lookup reads the image in K. The schema
reader for immutable SC_ROM cannot take a runtime image. The lookup
here accepts a slice instead. The working buffers are host loans. A
failed generation discards them. K selects the size and checks lengths.
ce_build_next holds progress and the failure latch in one u32. The
effect-only driver treats it as opaque. Completion checks include
missing OUT_DIR, missing file, invalid UTF-8 and missing write directory.
The comparison covers stdout, success and published bytes.
The budget is 16 times the input plus 1,024 bytes each for two byte
buffers, plus a u32 reference buffer. This is a build-time path.

[observed] The adapter replaces bodies in scratch only. The first
dependent run passed 41 exact-engine-worker tests. The unmodified engine
suite failed at compilation, reproduced with stock Rust alone.

```text
error[E0063]: missing field `clipboard` in initializer of `Links`
 --> engine/core-engine/tests/../../core-link/tests/fixtures/body.expr:1:1
  |
1 | exact_core_plan::Links {
  | ^^^^^^^^^^^^^^^^^^^^^^ missing `clipboard`
```

[observed] The pinned emitter supplies a fresh fixture in a separate
diagnostic run. That run does not establish rung 3. No tests are edited.

## Paint rows and roles

[observed] The capture driver links the stock crate and includes its
private border module by path. It includes the verbatim test a second
time behind a forwarding capture, including the publication side helper.
There are 39 calls per configuration with and without scene colours. It
compares errors, presence and every published paint and colour field.
The three-arm replay also checks short loans, text ink, inheritance,
raster refusal and development literal selection. A second driver captures 140 vector selections, 50 raster
calls and nine development plans. It runs both scene modes, checking a
default ink, a colour, a light-dark pair, CanvasText and a non-label role.
All 199 results also run through the compiled forwarding bodies with
the same readers. A multilevel ancestor lookup has only a K test. A requested ancestor and style declaration
still come from Rust plan readers. The adapter retains the Rust scene
container and projects K's fields into its public types. Production
replacement would also need the core-plan reader.

[observed] A 44-word borrowed input and 31-word output require 300
bytes plus scalar temporaries. No K allocation occurs in ce_paint.
Width and corner data travel as raw bits so negative zero and NaN
payloads survive. Explicit roles, authored pairs and resolved pairs
are distinct cases. The dynamic scene role range is 0 through 44.
The schema spells border_color_top and its counterparts differently
from the development match in border.rs. The latter recognizes only
background_color and text_color at this pin. The bridge has no external
platform callbacks. The first inset-only adapter diagnostic passed 326
engine tests with six ignored after fixture regeneration.

## Stacking

[observed] The reference driver links the stock crate's Cargo artifacts.
It includes the original private stacking modules and appends observers
in scratch. Two opacity fixtures and the eight and 64 extra rows from
work_tests supply declarations. Inputs::read is observed at the root
with both button settings. Another 104 observations use all 36 schema
materials, a non-material, current and negative z, sticky, scale,
translation, opacity, grid, symbols, tint, canvas, dialog and popover. The no-std unit implementation is called
independently in the same driver. It always has an empty map. Each of
the ten operations has a separate seeded mutation. This checks the
behavior of the module without running a no-std product.

[observed] For retained edits the oracle reports the generation-qualified
lookup, equality after cloning, count, emptiness and cumulative writes
after each operation. In 32 seeded scene projections it records the
whole paint-order map and charge. The replay compares by node ID and
compares every signed rank, isolated bit and policy bit. Scratch order
is reverse parent order. The receiver's scene map defines enumeration.

[observed] Retained inputs and candidates use a sorted K index. A word
count and two u64 words per live row cost 8 + 16n bytes before spare
capacity. A full insertion returns the requested capacity, preserving
the live prefix for retry. A clone copies the prefix. Search is logarithmic
and insertion can move a linear suffix. A reverse-order workload can
therefore cost quadratic time. Projection also borrows eight bytes per
parent and 33 bytes per child for IDs, flags, mask and output triples.
A failed projection discards the candidate. A successful one transfers
its returned prefix and releases scratch. No raw address is retained.

[observed] The adapter still owns Vec backing and the shared debug Rc.
Core-plan supplies declaration and reader lookups, core supplies layout
and properties, and scene accepts the result rows. The K projection
uses the unchanged schema node and paint_order helpers. The first local ce_material
and ce_can_change stood in for the schema vocabulary and the core-plan
literal predicate on validated plan bytes. The local role bounds, label
IDs and diagnostic style IDs are pin-specific. ce_stack_read has private
tests for z clamps, authored and policy interactions, invalid UTF-8 and
out-of-flow controls. Parent display lookups on live nested readers
still lack independent vectors. The standalone projections use original
Rust visits with synthetic Own values.

## Dependency snapshots and scope

[observed] The lead merged port/exact3 at a4758abd. The changed engine API
types were refreshed verbatim. Base 002 is the unchanged coherent snapshot
used with the pinned schema helpers. Base 003 changes imports. Its adoption
guide permits keeping 002 together. The driver needs the schema-specific
JSON image and types. The vendor directory also carries the published
declarations for core, core-plan, engine API, plan and scene. They remain
separate from the engine's declared layouts. No function in this group
requires a remote service.

[observed] The no-std stacking module has unit state. Each of its methods
maps to a ce_absent_ function. Default and Clone of that unit require no
allocation. Retained::get always misses. A change to any such operation
must change the trace or the unit encoding. This one complete source row
has no implication for the rest of the product. The core-plan reader and
the attributes of a real scene remain Rust inputs for the other paths.

[observed] The native sibling test uses a declaration import in packing
and another in the caller, which imports two scalar functions. The private
projection build joins schema helpers, types, packing and both stacking
files. The private border oracle compiles the original Rust module with
its peer side insertion function. Generated unsafe ABI code is isolated
in a scratch dependency. The engine's unsafe-code prohibition remains in
place. The executable adapter is test scaffolding.

## Joined build baseline

[observed] The final joined native paint library ran the same inset
benchmark again. The [nine pairs](oracle/bench-joined.tsv) had medians
of 25,964,202 ns Rust and 11,369,404 ns K. All 18 checksums matched
985408221561424. GNU time on the combined executable reported a maximum
resident set of 2,304 KiB. This includes both implementations, runtime
and benchmark driver, so it cannot apportion memory to either path.
The earlier and later medians differ even on the Rust side. Measurements
on this shared runner do not establish a stable speed ratio.

[observed] On 378c10b8 a repeat of the same 500,000-colour benchmark
under load gave [nine pairs](oracle/bench-current.tsv) with medians of
37,847,698 ns Rust and 23,660,945 ns K. Both paths again produced the
same checksum in every pair. The combined process peak was 2,304 KiB.
The large timing spread reinforces the need for separate controlled
measurements before drawing a performance conclusion.

## Paint-only integration

[observed] The lead scope reached rung 2. See [the report](REPORT.md)
and [raw results](evidence.json). On each platform the production join
had 298 approved sites and 179 residual checks, and the build visitor had
364 approved sites and 259 residual checks. These are separate joins
with shared prerequisites. All 154 tests passed on each of four execution
paths. The sibling probe passed separately on three. All 81 mutations
were rejected by value tests. Surviving untested behavior could still
include deeper ancestry, extreme storage sizes and platform-specific
configuration combinations.

[observed] The paint bridge passed 41 worker tests and 89 engine library
tests with four ignored. The stock and adapted full-check blocker remains
E0063. The diagnostic with regenerated external input passed 326 tests,
six ignored. Its total includes library cases. It does not show that the
other 19 groups run in K. The combined check returned 1 and recorded
the two Cargo exit codes of 101. See [blockers](BLOCKERS.md).

## Lifecycle admission and ordering

The public Rust harness takes the lifecycle regression's contract, drives
119 operations and checks activity records against the turn at entry.
It compares callback selection, held completions, changed activity and
the visible viewport after each step. The wrapped engine supplies pending
event counts before and after. Direct engine calls can reduce that prefix
between viewport requests. K subtracts the drained prefix from the oldest
requests first, preserving the order of later arrivals. One fixed loan of
68 u32 words holds the two flags, counts and sixteen queued samples.
The spent-wake set reuses the sorted K store from paint. Storage growth,
publisher effects, sample validation, session records and turn execution
still need the adapter. A raw NaN width denotes a refused sample in the
trace. This does not check general viewport conversion.

The four link combinations are compared against public edits and routes.
Retirement uses the hello fixture of initial_tests. The first probe
records the external trace. Private checks exercise poll and release order.
No test file is credited. The initial engine group check passed nine tests on all
three native arms and Wasm, and refused nineteen changes. The paint timing
baseline does not measure this queue.

## Posted event queue

The engine group uses a 16-slot ring. K assigns a slot on push, resolves
an offset on read and releases the oldest grant on pop. A full push and
empty pop preserve both cursor words. Rust supplies the payload storage
for QueuedInput and its non-copy event, clock stamps and capture metadata.
The adapter replaces the engine VecDeque in scratch, including iteration,
queue transfer, clear and destruction. The unmodified public API supplied
99 observations of pushes, pops and inspection of transferred events,
using clock intervals as distinct payloads. The K test inspects the same
order by index. Transfer into the carrier is checked in the Rust adapter.

The queue baseline replays those 99 operations and a final drain 10,000
times per sample. The two implementations start with storage for sixteen
u32 payloads. Each checks every returned value. The harness warms both
paths once and alternates order for [nine pairs](engine/oracle/bench.tsv).
The median was 1,342,386 ns for Rust VecDeque and 2,553,794 ns through
the optimized K ABI. All checksums were 19,420,000. GNU time reported
1,536 KiB maximum RSS for the combined process. The measured path pays
one checked K boundary per operation and includes no heap growth, clock
effects or event dispatch. This is a loss on the measured boundary.
Use `engine/check.sh bench` to reproduce the comparison.

## Launch and turn sequencing

The lead adapter links libcombined.a and uses the generated Rust entry
points for the build visitor and runtime. It replaces CoreEngine's
queue, post filters, run and sync scheduling, dynamic mask, kept launch
policy, one-shot image selection and retirement loop. Lifecycle now uses
K for activity, presentation, suspension, wake tracking, viewport order
and drain progress. SessionRecord payloads, publisher calls, engine
callbacks, validation and projection into Rust return types remain Rust.
The spans of lib.rs and lifecycle.rs in coverage include this work still
to do. The Rust const edits and routes selectors remain available for
compile-time use. Their four input pairs have separate K comparisons.

A post returns a slot to the caller only when there is room. On run the
event is removed before wake or shown admission. Timed input processes
due work before target validation. Invalid targets skip the event log.
A dispatched event is logged after settlement and optional masking,
even when a due verdict wins. The order tests exercise private requests
and completions. The external oracle replays clock queue transfers on a
live session and the adapter compares the whole captured output. Callback
bodies in input, state, data and publication are still Rust.

The launch vectors include the root-only case before and after a
successful boot. Six saved-image cases use the note resource fixture from
kept_answers_tests.rs, with and without an account key, empty input and
an unreadable image. The harness records cold and repeated takes around
a successful response. K chooses whether to decode, boot with the image,
retry cold, install a fresh account image and encode a dirty image.
Decoding, resource type checks, actual boot, installation of a Rust
KeptStore and encoding still use the original dependencies. Failure
injection at the boot boundary uses private K action checks.

The engine API and scene declarations were refreshed from ff3c572c6.
The checked schema helpers retain their original snapshot. The newer
schema common file reserves SC_NONE minus one for short writes. That
value already names unsupported features in the visitor. Adopting the
new capacity result requires changing those two cases together.

## Mutation sampling

Run `oracle/mutations.sh` to apply kmutate's default seed and at most
40 mutations per implementation file. Each isolated copy replays the
committed inputs. The [file totals](oracle/mutation-results.json) include
the source hashes. Before adding the revision controller, 373 of 382
generated changes failed their commands.
The [nine survivors](mutation-survivors.tsv) are equivalent on the tested
input domain. The audit checks line content and refuses unexplained
survivors or stale explanations. These figures are separate from the
targeted behavioral mutations refused by value assertions in check.sh.
The generator offered no changes to the constant colour table. A direct
table regeneration check and exhaustive RGB sweep protect that table.

The first engine launch check stopped on an ambiguous mutation of
`return 6`. The retirement test now matches the preceding ready check
too. The isolated audit initially lacked RUST_TREE and failed before
seeding. It now supplies that environment variable. An earlier shell
loop encountered an unexpected EOF while the launcher was being edited.
The affected files were rerun after fixing the script. No mutation gets
credit for a failing baseline.

## Joined library checks

The combined graph built from 21 inputs with 636 approved and 452
residual sites on each target. The [engine evidence](engine/evidence.json)
records 15 passing tests on each arm and 39 refused targeted changes.
The joined library matched the public Rust trace byte-for-byte for all
235 observations, including six root opens and six saved-image cases.
The raw event and publication callbacks still run in Rust. The K trace
compares the order and the decisions for which it has K owners.

An additional scratch overlay made with oracle/adapter/run.py and
the same joined archive ran `cargo test --offline --locked -p
exact-core-engine --lib --features development`. It passed 94 and
ignored four, including the debug workload and generated fresh-session
comparison in the passing set. This extra feature run is outside the
default check and does not advance the coverage rung.

## Seven-group integration at 95645d51d

The preceding 21-input graph and base 002 observations describe the
lead-only check before this merge. The join now shares snapshot 004
and the updated schema common file verbatim with native. SC_SHORT
indicates insufficient capacity. SC_NONE signals an unsupported
feature in ce_cfg. The short configuration test distinguishes them.
The evaluator's ce_valid checks UTF-8. The original stacking predicate
with that name checked a slot map, so the paint function now has the
private name ce_stacking_valid. The state group computes its reachable
dependency declarations once and qualifies the private evaluator span.
The 52-input graph passed laser check with zero diagnostics.

The first native build of this join approved 2,280 sites and retained
1,577. The combined Rust adapter uses each group's implementation
snippets with the same archive. The state method transforms are
applied only in scratch. Windows contributes waker decisions, route
digest and EXNV. Fields contributes video flags and development sites.
Native contributes dialog, menu and tab packet operations for builds
that select native. Snapshot contributes the development index.
The tests exercise only code selected by the configurations built.

The seven-group development library run on the 52-input graph passed
94 tests with four ignored. This included original generated fuzz
turns. The first sample on the updated visitor accepted a mutation that
ignored key lengths and one that dropped the catalogue watch message.
The new tests use a longer key starting with tables and check the
exact rerun directive. Both changes also have targeted mutations.

The revision controller adds a 53rd input to the production join. Its
three new public observations use a closed session, an initial render
and a held revision. A private test checks the operation sequence for
all 256 flag combinations. The first trial used the reserved identifier
project, which the parser rejected with LSR0002. With action as the
local identifier, the standalone case and all 16 engine tests passed
the three-arm replay. Delta generation and scene publication still
require the publisher.

The 53-input join built for both targets with the same Lean totals.
Running oracle/exercise.py --test multi_window_1212 --features development
passed all eight unmodified cases. This verifies that the test lanes can
use the partial runtime. Their per-file claims still require inspection
of the exercised K bodies. The sampled revision audit rejected all 40
faults. The stacking and visitor sampling command hit a shell parse
error after writing both reports because the running script was replaced
during the revision update. Auditing stacking separately confirmed
39 rejections and the documented equivalent empty-string change. Both
visitor survivors were reproduced with targeted mutations. The updated
suite passed 32 cases and rejected both and the two short-buffer faults.


The revised visitor subsequently rejected 40 of 40 kmutate changes.
The aggregate hash and line audit for 13 lead implementation files
records 422 sampled mutations, 413 rejected and nine explained.
The combined adapter reproduced the 238-row engine trace and the
dependent passed all 41 tests. Cargo again refused the original
contract fixture with E0063. The repository check passed all four
gates at 734f8bda6 including all 22 budget tests.

## Expanded group dependency closure at d45a2a5d3

The 75-input graph has 16,653 lines. state/join.list now includes
the group's checked subset of evaluator, base and engine API helpers.
The combined graph follows that list, native/modules and the ordered
window, fields and snapshot sources. It reuses the groups' selections
of vendor functions. It verifies the identical libm bodies before
keeping the state copies and compares the two common evaluator
constants by value and declaration. This fixes the initial duplicate
ea_reading, base_m_integral and base_ceilf failures. The slot map
search is now ce_stacking_lower so that snapshot can use the evaluator's
ce_lower. One shared types.lsrk still defines all engine layouts.

The Rust bridge runs fields, native and snapshot source transforms in
private trees. It transfers changed implementation files to the combined
tree only if they have no previous writer there. It discards the separate
package manifests and archives. The window adapter uses the separate
route archive requested by that group, including its JSON conversion.
State lends ce_queue_at grants for take, checks each grant against the
head before popping, and uses new grants on restore. The unmodified
carrier still owns the typed Rust events.

The expanded graph built on both targets with 6,026 approved and
6,996 residual sites per target. The first linked multi-window run
failed on duplicate symbol laser_route_hinge, present in both the
combined graph and separate route library. The route build now uses
a separate C symbol prefix with the compiler's generated Rust bindings.

After applying --symbol-prefix window_route_, all eight unmodified
multi-window cases passed in development on the 75-input graph. The
carrier probe imports seven frozen records and crosses the end of the
physical ring and the 64-bit fence in one transfer. It passed the
three-arm test. The prior 53-input adapter report is archived in
[previous-join.json](oracle/adapter/previous-join.json) with its
source hash. That check reproduced the fixture failure on both
trees and passed 326 tests with six ignored only after replacing the
external fixture in scratch. Its results do not cover the later join.

## Joining the five group updates at 57ddbe47c

[observed] The 121 production inputs give 17,638 source lines in scratch.
Both target builds reported 6,314 Lean approvals and 7,209 residual sites
per target. Both native record consumers read all 68 records. The carrier
probe passed all three arms. See LEAD-NOTES.md for the stale base 002
path and the two redundant declarations. Group joins now specify their
own production subsets and the lead no longer cuts up their dependencies.

[observed] The first adapter trial stopped at
`AssertionError: style_snapshot/harness.rs` on new module aliases.
The bridge redirects the builder and harness aliases to the same generated
bindings as direct calls. It projects the window operation numbers and
schema word from K, imports the state refusal payload types directly,
and builds fields loans from the scene declaration Cargo actually used.
The updated fields installer writes to stock in scratch. The bridge checks
that each installer changed a source file. Eight unmodified development
multi-window tests passed. The root ledger now carries only paint and
the aggregate comes from the fixed inventory and each group's own ledger.

## Finite colour transfer with base 005

[observed] At 57ddbe47c, base 005 includes binary32 powf. The previous
offline decimal generator did not establish libm equivalence. The new
K program in oracle/srgb/channel.lsrk uses that snapshot unchanged.
Wasm generated all 256 committed words. Eight tests on all four runtimes
match the Rust libm oracle exactly. All three targeted mutations failed.
The first harness attempt parsed a Cargo progress line as a channel
(`ValueError: invalid literal for int() with base 10: 'Finished'`).
Run Cargo with --quiet. Compare raw words as integers. Text-mode awk
missed channel 125 because both words looked like decimal exponents.
See [comparison](oracle/srgb/comparison.json).

[observed] Linux x86-64 platform powf differs on 23 of the 245 nonlinear
inputs by one ULP each. No RGB triple changed luminance region. No triple
hit the upper threshold exactly. The new table matched every stock
paint output in 33,554,432 native inset calls. The 264-vector comparison
passed all 18 tests per arm including Wasm, refusing nine targeted
mutations. The committed table still occupies 1,024 bytes. Generation
cost is outside the runtime measurement.

## Raw viewport admission

[observed] The lifecycle replay had used an input-validity boolean and a
comparison against one NaN payload. The new path passes the three raw
words to K. It calls ce_windows_point from windows/bounds.lsrk for each
dimension and tests the positive word interval of BodyFont::at. That
interval is a local substitute for core/src/style_ir/range.rs until the
core group publishes the same predicate. No allocation or extra retained
state is needed. The wrapper can refuse without querying the event count.

[observed] The stock lifecycle accepted 16 of 48 admission requests.
The 48 rows include null, negative, subnormal and nonfinite sizes, both
sides of the representable point and font limits, queue exhaustion and
invalid samples after exhaustion. The entire trace contains 286 rows.
The 17-test replay passed all three arms. The isolated engine built on
both targets with 264 approvals and 183 residual checks each. Adding
the windows source initially stopped the mutation pass with
`AssertionError: ('closed revision', 'if not opened: return 0')`.
The anchor now includes the indentation of the revision branch so that
the windows modal check remains untouched. The extended audit is pending.

## Product selection

[observed] The product trace adds twelve initial host samples and four
products made from the pinned TYPED routing fixture, including all three
combinations in links_without_the_tabs_of_their_plan_are_refused. Both
signed zeros give the generic size error. A negative font gives the
font-range error only after the dimensions pass. The 302-row trace ran
in 18 tests on all three arms. The isolated native and Wasm builds each
had 267 approvals and 183 residual checks. The group mutation and
integrated gates still need this revision.

The local ce_plan_tabs implements the tab-presence query from
core-plan/src/panels.rs until that query lands. It borrows one byte per
route. The bridge pays for a temporary Vec to project the flags. The
loan mask has private order tests. The harness still uses Rust to
construct the actual window, check plan admission and own the reply
epoch, generation and scene. The evidence does not establish a
complete constructor or a performance win.

## Reading literals with the core-plan scanner

[observed] The merged bytecode group now supplies cp_literal. Both
ce_can_change and ce_literal_id use it. The latter requires the string
tag and keeps all 32 payload bits for the one-based string lookup.
The old local instruction widths and two copies of the string shape
check are gone. The immutable inputs in vendor/engine are exact copies
of core-plan/types.lsrk, bytecode/scan.lsrk and the bytecode group's
core-eval wire and strings files. The join selects ce_instruction,
CE_WIDTH, CE_BAD and CE_SPACE as the bytecode writer does. State
already supplies the two sentinel words in the full join.

[observed] Comparing the committed vectors took 66 tests for stacking
and 45 for border and palette together on all three arms and Wasm.
Mutations of number recognition, effect classification, string lookup
and the returned tag all failed. The scanner uses three caller-owned
u64 output words. Scanning every instruction can cost more than the
previous constant-time shape check on long nonliteral bindings.
No integrated speedup is claimed. Rust still lends the binding range
and bytecode and resolves the resulting string from its plan.

## Joining 9a723f226

[observed] The changed fields list relies on the lead to select scene,
Markdown and integral providers. Its earlier explicit list included
files that no longer exist. The lead now uses the group's Python
selector if these providers are absent. A fresh interpreter prevents
the two join.py modules from shadowing each other. State supplies the
matching integral and ceiling functions. The result at this merge was
93 inputs and 18,867 lines. The 2f0700f0 compiler reported zero
diagnostics and removed 3,407 of 10,410 checks in laser check.
These figures precede certification.

[observed] The previous 302-observation standalone run and 122-input
constructor build crossed the change of compiler on disk. They rejected
62 targeted faults and passed the missing-tabs test and eight
multi-window cases respectively. The earlier 286-observation runs were
superseded before completion. None is current pin evidence.

## Background material and index reuse

[observed] The native group already supplied schema/rom.lsrk and
schema/rows.lsrk. The rows file matches kernel/schema/build/rows.lsrk
byte for byte. Decoding the two source spellings of SC_ROM produced
the same 270,453 bytes, SHA-256
15c87cd85f3d96c4f7ed064bc62027202250f8e17b3906d7252ed45cd40bf5e2.
The paint reader uses sc_group and sc_locate with column zero. Only
that column names the material. This removes the local word list. The
full join shares the existing image. A separate paint build now carries
its own image and looks up the group on every query.

[observed] The material change replayed the 234 Rust observations and
the provider's row check, 67 tests per arm including Wasm. Changing the
column, policy or constant recognition failed a value test. The removed
word list also removes the old empty-key mutation. The ordered index
now lives in paint/index.lsrk and the lifecycle check uses it directly.
The engine group no longer brings in the plan decoder and paint tests
to exercise wake ownership. The stacking suite still checks both.

## Whole record calls at 2f0700f0

[observed] The one-field probes for parameter only, result only and
both together passed laser test and a wasm32 build. In the full graph
read.lsrk now inspects a record supplied by app.lsrk and returns one
by value through a second function. Both modules import the same
types.lsrk. All 68 tests passed on three arms and as Wasm exports,
including every one of the 323 fields. Native builds with and without
an explicit target also passed. All builds used Lean. The check now
requires both explicit target builds to succeed.

## Activity and admission history

[observed] The activity trace now consumes after_turns, the last word
of each observed step. For each logged activity the K replay appends
and reads the entry, comparing turn, tag and verdict. Five more inputs
post armed deadlines to the suspended wrapper. Two mismatched sessions
fail before recording. Three retained wakes cover owner zero and the
largest u64, a negative zero reading and distinct tolerance and times.
The Rust driver checks the actual SessionRecord including the issued
stamp. The vector omits that process-local identity. The reply ticket
case is a private test.

[observed] In addition to the used-word count the K history needs
16 bytes per activity, 24 per reply and 72 per wake before spare
capacity. The record counter is a cursor in the prefix. Growth doubles
when possible. Short output, invalid tags, truncated rows and exhausted
space fail without publishing a partial row. The Rust cache adds one
typed SessionRecord per entry. It preserves the stamp for each wake and
serves the public borrowed slice. This extra memory is an adapter cost.
The K comparison alone cannot establish stamp validity.

[observed] The fresh 307-row run passed 17 tests per arm including Wasm.
The narrower provider closure accounts for the changed site counts,
200 approved and 167 residual on each target. The two removed provider
tests remain covered by stacking. The joined and mutation runs are
tracked separately.

## Plan tab flags at 9a723f226

[observed] The sites group supplies cp_tabs. The lead copies its
panels.lsrk verbatim and selects that one function from the copy for
both builds. A projected sites image costs 104 header bytes plus four
bytes per route. The engine writes the header into the scratch loan.
The caller supplies the tab booleans. The earlier ce_plan_tabs scan
and its configurable return bit are gone. The provider owns both.
The comparison ran all 307 inputs on three arms and Wasm, 17 tests
each. Changing the route count, result bit, missing-link refusal, route
condition or scan request failed a value test. Both targets have 204
approved sites and 173 residuals in this engine build.

## Joining the state clock floor

[observed] The 95-input graph built both targets with 6,527 approved
sites and 7,278 residual checks each. Its first development adapter
build failed with the following output.

```text
error[E0277]: `&InputQueue` is not an iterator
   --> engine/core-engine/src/clock_arm.rs:217:21
217 |         for item in &self.queue {
    |                     ^^^^^^^^^^^ `&InputQueue` is not an iterator
```

The state clock adapter uses VecDeque in isolation. For the lead's
physical ring the combined adapter borrows queue.iter(). That iterator
asks K for each occupied slot in logical order. The arrival bits stay
in the borrowed event payload.

## Subsets after the scanner change

[observed] Loading a group join.py before importing the lead assembler
failed with `AttributeError: module 'join' has no attribute 'bytecode'`.
The lead now imports ce_providers with no eager reads from the working
directory. Both the native subset and the fields subset need window
bounds. Fields also needs the schema image from native. Running the
selector in the fields, native and state directories gave the same
source hash per subset. The full graph is byte-identical to the
96-input source before this fix. The independent graphs have 50 and
51 inputs. Assembly alone does not establish a successful build.

[observed] Retrying with that iterator and the same 95-input archive
passed 94 development library tests with four ignored, all eight
multi_window_1212 cases and all nine audit_p2p3_regressions cases.
The three suites include overlapping subjects. The command log and
source hash are in oracle/adapter/development.json. The file retains
passed=false for the whole crate because these selected suites cannot
establish the full gate. Adding cp_tabs made 96 inputs, 6,531 approved
sites and 7,284 residual checks for each target.

## Scene catalogue at the serde_json recursion boundary

[observed] Tested the original Cargo build script, the earlier schema
adapter and the new K adapter on a catalogue with an extra nested value.
At 64 containers all three succeeded. At 65 and 127 the old adapter
exited 101 while the original and the new adapter succeeded. At 128 all
three exited 101. For an unused value of 1e999 the previous scanner
accepted the number and returned zero. Stock and the new adapter both
exited 101.

The new visitor consumes base 004 pull events. Its 135-word parser state
contains 127 container slots. Each container owns a suffix of the offset
stack. On close the visitor writes the directory and releases that suffix.
The lookup order continues to use the last field of each name, including
escaped duplicate keys. Nonstring values for a row name or feature need
only a tag. Nothing commits before the trailing-space event. The schema
string decoder reads a span already accepted by base_pull. The unchanged
pull.lsrk snapshot imports the same text and radix files as the rest of
the build. An older schema compiler is still available to the group join.

[observed] The generated Rust oracle copies the original sides_visit body
to scratch and replaces only input and Cargo watch output. It treats an
unwind as a refusal and a K trap as a failure. Using seed 55cf090b, all
1,000,000 cases agreed, 585,410 exact visitors and 414,590 refusals.
The corpus varies duplicate keys, escaped strings, malformed UTF-8,
all byte values, nested arrays, skipped values, extreme numbers, flag
types, sparse extensions and truncation. The original host comparisons
still cover eight flag combinations, four host faults and 25 small inputs.
The generator compares output and admission. It does not compare the
wording of Rust panics.

[observed] Both targets built with 531 approved and 359 residual sites.
All 37 tests passed on three arms and Wasm and all 18 targeted faults
failed value tests. The extra host probes compared 1e999, 1e-999 and
the two documents just inside and outside the recursion limit.
See oracle/catalogue-comparison.json for this slice.

## Whole declaration invalidation

[observed] ce_stack_bindings receives twelve bytes per binding and an
unchanged bytecode pool. The Rust bridge projects identifier and style
kind, offset and length in plan order. K checks the extents, walks the
chosen instructions and stops at the first possible change. The bridge
previously performed the any reduction. An empty declaration and list
view both yield false. A malformed loan returns SC_NONE. The controller
must discard that result. The bridge still pays for a temporary byte
vector and asks Rust for the node and binding rows.

[observed] The first seeded driver failed with
`attempt to calculate the remainder with a divisor of zero`.
The opacity-only fixture contains no string pool. The replacement
uses opacity-label.contract and checks the pool before generation.
Seed 7a0149c9 produced 400,268 dynamic bodies, 199,799 string literals
and 399,933 other literals. All three K entries matched the Rust plan
literal reader on these one million assembler expressions. The test
includes a nonzero offset and trailing bytes outside the selected span.
The Rust reader assumes validated instructions. Invalid descriptor
spans have separate K tests. Number classification does not compare
NaN payloads.

## Shared check directories

[observed] Independent root checks can meet in a group's fixed
CARGO_TARGET_DIR subdirectory even when CE_CHECK_RUN differs.
The 96-input run stopped at the second Windows check, which had
replayed 117 cases. The earlier group run continued. Both group
launches and root run IDs now take advisory file locks. Two processes
using the same group passed an exclusive-directory probe. The snapshot
wrapper still rejects evidence for a checkout that changed during a run.

The state differential on this graph passed with 321 tests per arm.
Stock contract still failed with E0063. The first worker run failed.

```text
---- tests::shutdown::queued_payload_destruction_leaves_terminal_mailbox_readable stdout ----
engine/worker/src/tests/shutdown.rs:96:41:
mailbox read waits for a queued destructor: Timeout
test result: FAILED. 40 passed; 1 failed; 0 ignored
```

The same `cargo test --offline --locked -p exact-engine-worker`
in the state scratch workspace passed all 41 on the next attempt.
The retry used the existing two test threads and unchanged timeout.
The cause of the first timeout is unknown. The full command remains
unsuccessful. npm run check passed with 22 budget tests.

[observed] The updated paint archive has 452 approved and 225 residual
checks in the native build. Across all three test arms and Wasm 68
stacking cases passed. Mutating the extent, stride, style bit or code
slice failed a value test. See oracle/expression-comparison.json.

## Launch continuation and route declarations

[observed] The session installation in lib.rs is conditional on a second
operation after boot. A successful boot can still fail the projection.
In that case the layout must reach the closing queue before the journal
records failure. A repeated routed open instead needs the nearest
navigation handler or a direct go. The lead port puts these decisions in
ce_launch_next. The scratch bridge retains the typed payloads and still
calls Rust boot, routing::projection, the initial writes encoder and the
window target update.

The route declaration prefix comes from engine/core-route at 9a723f226.
The 17 location files, order, declarations and two oracle adapter sources
are unchanged copies. The combined build takes the prefix through
declarations, normalizes indentation and drops the private dependency
export just as the route lane does. Five location helpers also occur in
the group closure. Their definitions must match before the build drops
a duplicate. The Rust overlay takes Wire and the upstream canonical
resolver, including its fix-string projection. This covers URL resolution
before boot and navigation. It does not install a K router in the session.

## Observing lifecycle count reads

[observed] Stock CoreLifecycle exposes lifecycle_posted_len as a method
of the wrapped engine. The earlier adapter sampled before a suspended
run and after a publisher run without a queued viewport. It also read
the count while checking direct operations without scoped input. These
extra calls do not change a CoreEngine queue but a custom implementation
can count them. A probe in engine/oracle/capture.rs now packs each call
order in octal, using 1 for a count, 2 for a run, 3 for applying a posted
viewport and 4 for direct resize. The 96 cases vary pending count, a
queued viewport, stalling, suspension, scope and the requested operation.
The first 307 existing answers are preserved when filtering out these
additional rows. ce_lifecycle_drain and ce_lifecycle_recount now control
the count requests. A late scoped reply feeds the next progress check.

## Sampled channel comparison

The generator has four sites in the seeded run. Three faults failed.
Replacing <= with < in the transfer cut survived. Enumerating all
256 channel bytes under binary32 rounding places the cut strictly
between consecutive samples 10 and 11. The actual words are recorded
in mutation-survivors.tsv. The K table and original Rust transfer also
agree at all 256 points.

## Session growth audit

[observed] The first 40 seeded changes in session.lsrk left ten
survivors. Empty cursors, invalid wake tags with full-length payloads,
truncated headers and maximum offsets lacked observations. The growth
policy now has a pure capacity function so the test can reach the u32
sentinel and both sides of the doubling cap without allocating billions
of words. Changing the doubling comparison from >= to > alone is
equivalent. On equality both returns have exactly the requested value.
The updated tests require a new sampled run.

## Pinned debug libraries

[observed] Reusing a prior Cargo artifact list across a group overlay
failed with E0460 on exact_core_eval. A fresh capture also lost
libexact_kernel_style and libexact_core between Cargo and rust-lld.
Cargo serializes compilations. It does not keep a library available
after returning its path to a separate driver. The lead now reserves
core-engine/stock under CARGO_TARGET_DIR for the pinned --lib --no-run
command. The engine, stack and paint drivers use its artifact list.
The joined adapter has its own cache with a lock held across package
checks. A two-process probe verified exclusive entry.

## Development colour warnings

The development bridge formerly iterated each node's bindings, qualified
each string with a scalar K call and accumulated warnings itself. The
new cursor walks borrowed node spans and binding words in K. Each request
lends just the referenced interned string. A rejected colour continues
from the following binding without another lookup of the previous string.
The bridge retains the typed vector and maps the CSS property tags.
The cursor cases exercise empty nodes, a shared range, two warnings in
one node, a skipped non-style binding and a nonmatching word.

## Generated route comparison

[observed] With seed 71d89b55 the 100-input joined archive matched the
stock declaration resolver on 53,659 accepted and 946,341 refused URLs.
Each refusal compared the reason, detail and suggested fix. No table,
missing parameter, placement or limit errors occurred for this plan.
The independent admission check uses the same stream with byte inserts,
truncation, suffixes and all eight route, router and opened combinations.
Its six counts include 329,201 invalid byte strings. The first attempt
failed before execution due to a stale rlib. Refreshing the list with
Cargo and relinking the identical K archive allowed both million-case
checks to finish. The embedded Rust policy in the admission harness
takes the conditions from lib.rs. It does not construct an engine.

## Build script failure payloads

[observed] The replacement now compares stdout, publication, success
and the entire panic payload. Rust's location and the backtrace note
depend on the executable and are outside the comparison. A failed
read or write supplies the operating system error's Debug text.
ce_build_failure chooses how it appears in the panic. ce_sides now
publishes a counted UTF-8 diagnostic to the abort path only. The
adapter reuses the expired JSON image loan to receive the message.

A parser rejection replays base_pull to get the first error tag and
byte offset. K renders the exact label, counts bytes after the most
recent LF and prints decimal line and column. An invalid UTF-8 stream
fails before JSON parsing. The generated stock visitor reads the bytes
through std::io::read_to_string to preserve file decoding errors.

The million-case comparison with seed 55cf090b again accepted 585,410
visitors and rejected 414,590. This time every error payload matched as
well. Both targets had 595 approved and 369 residual sites. The harness
also compares 26 pinned rejection messages, including control bytes,
surrogates, depth and unknown features, and exercises host failures.
The u32 workspace bounds and host storage loans remain as before.

## Base snapshot 006

[observed] At aa1a78cb3 the root inventory found 36 vendored K files
under base. All 19 lead files match 006 byte for byte. Ten older files
in the independent groups still match published snapshots. LEAD-NOTES
identifies the writers. The combined graph takes one text, radix, number,
fields, pull, checksum and digest provider from vendor/base/006. This
keeps the strict JSON escape reader with its matching radix source.

The check lists every matching snapshot for every original copy before
building. If a copy matches none, it exits with the path. Appending a
newline to a private scratch copy of radix.lsrk exercised this refusal.
Standalone group runs retain the dependencies selected by their writers.

## Post order

[observed] The previous bridge read refuses_raw_clock before the shown
capture and native submit checks. The pin can finish without this read.
A probe substitutes observable method calls around the pinned post
body and changes the capture bit during sync_auth_fence. Its four cfg
combinations exercise both kinds of submit, ordinary shown input, a
native event and other input. The adapted method and K replay matched
all 640 results and call sequences. These are isolated synthetic peers
for the gate, not evidence for the implementation of the receiver.

## Tracking spent clock owners

[observed] The drive fixture captures all 338 combinations of clock
selection and two optional turns. A turn varies cause, step presence,
schedule and verdict. Before the run an accepted wake is already in
the engine, outside the suffix. The pinned drive method and K driver
agree on the call order, the returned publisher result and the spent
owners, including zero and u64 maximum. The fixture uses synthetic
engine and publisher peers. The K table remains the sorted key store
from paint/index.lsrk. The adapter holds the borrow while K indexes it.

## Storage boundary mutations after the snapshot refresh

A 40-site sample on the old stacking index timed out after 600 seconds
when lower_bound used <= on an empty interval. The suite now starts
with a loan containing only the count word. Six changes survived.
They affected invalid storage, count growth or equality. The capacity
function now has direct tests at the last usable count and the doubling
cutoff. At 1,073,741,821 entries the doubled size plus nine is exactly
4,294,967,293, the clamped size. Equality cases now include the same
count with different values and the same count with different keys.
The earlier sample is not a pass.

The stacking sample left eleven changes including four eligibility
comparisons. The new tests exercise every style ID in the list,
malformed UTF-8 in each field, node metadata, invalid and decreasing
spans, truncated scratch and a missing child with an existing parent.
Field 65536 has ID zero under both tags and neither accepts it.
All 72 stacking tests passed on the three native arms.

The border sample missed two loan checks and an early parent refusal.
The 20 border checks on native and Wasm include all 256 role bytes,
with three targeted changes refused. The lifecycle sample also missed
a truncated queue and an empty progress token. The added assignment at
the outstanding count tie has no effect. Seeded reruns are pending.

## Vector paint parent chain

[observed] The old bridge retained six more words for every parent
and ce_parent rescanned the prefix after each lookup. The live K
request loop now retains a twelve-word header and two channels, with
six incoming words reused for every step. Once a channel is present,
more distant rows cannot overwrite it. Failure to find a site advances
to the next row. Failure to find the parent ends the walk. The Rust
reader still supplies the node, site and paint on request.

The oracle compiles the original resolve_vector_paint and the adapter
against the same synthetic reader. It records reader calls in base four
and compares call order, the exact refusal or all eleven result words
on 256 four-edge chains. The first K replay used the reserved name out
and failed with LSR0002. Naming the output resolved fixed the parse.
The K failure formatter uses base 006 base_digits for tint roles and
catalogue line and column numbers. Repeating the generated catalogue
comparison matched 585,410 visitors and 414,590 refusal messages.

## Catalogue workspace requests

[observed] The old ce_sides path treated a failed image or offset
reservation like malformed input. On a valid document the error formatter
could then produce the Option unwrap panic. The build adapter hid this
by reserving two byte arrays of 16 times the input length plus 1,024,
and one u32 per input byte plus a sentinel.

ce_catalogue now distinguishes syntax from both storage failures.
ce_build_render grows just the loan that ran out. It repeats only the
pure translation using the existing immutable input. No file read or
Cargo directive repeats. On a refusal K requests room for the error,
and the bridge reuses the expired image loan. The conservative
ce_build_capacity helper remains available for single-call clients.

[observed] The 67 tests now include empty loans, terminal growth and
independent image, offset and output retries. Thirty targeted changes
were refused. Both interfaces reproduced all one million Rust results,
including complete failure payloads. Additional host comparisons forced
wide arrays, dense visitor output, an 8 KiB invalid feature and 64 KiB of
leading whitespace. No data above the previous size ceiling was allocated.

## Pending counts on custom engines

[observed] The built-in input ring has a bound of 16. CoreLifecycle
also lets a publisher supply a usize count. The earlier adapter narrowed
this value with try_into().unwrap() and the earlier K drain packed its
progress marker into bit 40. A 64-bit count could not survive this path.
The private queue now retains 68 u64 words, an increase of 272 bytes per
wrapper. A direct drain borrows a pair of u64 words for the previous
viewport and event counts. Each count can only fall while draining a
viewport prefix. A change to either count establishes progress without
adding the counts or reserving any high bits.

The public probe retains its 96 low-count read traces and adds 116
high-count traces, including 2^32, 2^40 and usize::MAX minus 16 on
native64. Direct cases at these counts exercise suspension and stalled
producers. Successful drains with billions of independent publisher
calls are excluded. Single-step runs include producers that consume
one event. A private test crosses the 32-bit boundary with two
viewports and a large external drain.

## Turn effects across product configurations

The adapter previously made the post-journal arrival decision in Rust.
ce_turn_next now requests the effects and next index, the optional write
count, the journal transfer and any post-journal work. Accepted and
CommitRefused both commit arrival on hosted builds. ce_forget_next
orders developer and session cleanup after the log reports its new
index. ce_install_clock checks retirement before borrowing a live clock.

[observed] The test compiles the three pinned methods and the adapter
against the same trace publisher. The eight builds vary hosted versus
freestanding, development and product. Each observes zero or one session,
both retirement states, arrivals present or absent and four verdicts.
The 256 results compare the effect trace, journal payload, forgotten
index, clock callback and return value. The K replay checks action order.
The adapter supplies typed Rust loans. The real arm and journal use the
state group's implementations in the aggregate overlay.

## Short-circuit binding reads

[observed] The packed ce_stack_bindings client above still copied
every descriptor before the first K test. The live client now lends
one descriptor in response to ce_stack_query. The cursor holds the
absolute ordinal plus four as a u64 so the protocol fits even the last
binding in a u32-length table. The packed client uses the same predicate.

The trace wraps the real plan in a reader recording each binding lookup.
Both methods receive that reader in the probe. For 85 declarations from
the opacity fixtures, the original and the adapter read the same 111
binding IDs in order, skipping 156 further lookups. The list view
sentinel made no binding reads. The old temporary descriptor buffer
is gone. Rust retains the live plan and supplies the requested rows.

## Development colour lookup

[observed] The previous bridge built two words per node and three
per binding before it could report a single colour. The live bridge
now lends only the requested node range, binding and string. Packed
callers use the same ce_colour_step controller. Its four-word cursor
keeps the node, local binding offset, requested ID and style. String
replies precede publication, and a skipped colour immediately resumes
the binding walk. Both Rust configurations still produce 199 matching
rows. The targeted stale-cursor change resets the offset when yielding
the string request, the same state transition as the old packed loop.

## Resource eligibility before opening

[observed] The old bridge evaluated has_kept_declared eagerly even
when session, data and image state ruled out a saved-image boot.
The pinned ordinary method checks for an empty image before touching
the plan. The account method checks the key and can still create an
empty account store. The new ce_kept_scan tests the same gates through
ce_open_kept, then requests one resource at a time. The unmodified
cd_kept_declared from vendor/engine/core-data/kept.lsrk checks the
other flags before requesting a fetch. The second call uses the actual
fetch presence bit. The adapter only looks up the named source when
requested and stops at the first qualifying row. The dependency
remains responsible for image decoding and conformance.

The oracle compiles the original open methods and both core-data
eligibility functions against a counted resource table. The image
fixture supplies empty bytes, failed decoding, successful hydration
and a seeded boot failure followed by a cold retry. The probe checks
the returned URL or complete refusal, the stored image and the exact
order of count, row, fetch, decode and boot calls. All 960 combinations
matched. The two resource tests plus the shared Unicode test passed on
all three arms and Wasm, and eight targeted changes failed value tests.

## Product links and launch refusals

The stock constructor selects a style column independently of its
measurement column. The eight combinations of explicit column,
route selection and linked routes give the host exactly when the
style column is absent. Only selected, linked routes request the
checked wrapper. The differential probe gives the host, explicit
column and route distinct integer identities and observes both the
resulting pair and the measurement index. It keeps another field
untouched to test the struct update. The stand-in used for this probe
only increments a route ID. The disposable engine uses routing::checked.

The same probe copies the stock projection error expression for five
URLs, including NUL and non-ASCII text. It compares all bytes. A
short destination must remain untouched. The typed adapter lends the
K result to String::from_utf8 and still supplies Rust reason and fix
constants, layout refusals and verdict formatting. The check is
recorded in engine/oracle/selection-comparison.json.

## Suspended requests

The public probe calls sixteen methods in each state with a custom
publisher, one pending event and scoped input. The stock engine
reported 10 for one run and 4,748 for a successful direct drain in
the octal trace encoding. The latter is 11214 in base eight. It reads
the count twice, runs the publisher, reads once more, then invokes
the direct call. A suspended direct call reads nothing. Cancellation
and the passive deadline query still reach the wrapped engine.
Suspended delivery and wake each produced one journal row. The open
refusal also matches the table reason, detail and fix.

The K tests use the same event count trace for all five direct
operations. ce_lifecycle_request selects each result before Rust
materializes the typed value. The adapter holds the borrowed clock,
reply or viewport only for this invocation.

## Synchronous question effects

The stock method returns an empty node for a missing test ID. A
mounted slot with no external number instead returns AppRefused.
Missing metadata produces an empty Sources list, but a Site request
must resolve its number, site, table and declaration in that order.
A development inspector can supply the answer without those reads.

The probe extracts the original sync method from lib.rs and compares
it with the bridge over the generated library. Each path gets 128
combinations of session, inspector, table, lookup results and pending
work for each of five questions. The four builds cover default,
development, development with a product, and development without std
through the corresponding cfgs on the method. These are isolated
methods with instrumented typed loans, not four complete Cargo builds.
The reader stamps each lookup in order. The probe checks the borrowed
arguments, refusal, answer tags and payload identities. All 2,560
traces matched. The independent K replay refused seven targeted
changes. See engine/oracle/query-comparison.json.

## Observable reads during dispatch

The previous bridge called back_top_visit after every popped fence.
The reference short-circuits on a pending native dialog, absent routing
or a fence carrying no visit. This can avoid a tab-return lookup. K
now requests the visit only on the remaining path. It also controls
whether to read a displayed target, security or development details
before examining the fence.

The probe extracts the complete run method. It instruments the queue,
displayed target, due and live clocks, wake, dispatch, redaction,
record and development hooks. Each of eight configurations runs
512 combinations with nine event forms and three data, timer and
routing selections. Comparison uses the entire ordered trace and
verdict. The retained digests cover 110,592 rows. The K replay also
checks all 4,096 target and drop observations drawn from the native
development build with fences. Test doubles implement the called
effects. The probe checks the scheduler, leaving the semantics of
the effects with their respective groups.

## Constructor dependencies at 3b5476346

The product constructor now uses the same vendored core-route resolver
as launch. Admission mode 2 validates the table without selecting a
path. Eight changes of the routed saved-image plan include an absent
router, duplicate names and patterns, a non-path pattern, a tab,
two notfound markers and an empty table. Four calls refused. The
reference, the thin adapter and K agree on the success bytes or on
the reason, detail and fix. See oracle/admission-comparison.json.

The core-plan group table still assigns admission_support.rs to
admission. That group has yet to publish cp_uses_data. The temporary
ce_usage implementation in engine/resources.lsrk mirrors needs_data
and uses_data. Replace the data inquiry with the upstream operation
once available. The viewport inquiry belongs to core-engine. The
probe compiles the stock predicate against logged table loans. It
varies the product link, count keys, resource and fetch presence,
package prefix and position of the first matching view. K requests
exactly the same reads in all 1,600 cases. The bridge still lends
the admitted plan and performs the requested count and string reads.

## Dependency refresh at 3b5476346

All 37 files under the lead vendor directory outside base now match
their upstream paths. The seven refreshed files are schema/common and
schema/build/json, core/types, core-eval/wire, and core-route/order,
declarations and oracle/adapter/wire. The join uses the declaration
prefix of the route order. The new route projection preserves the
original declaration bounds when its public table relocates.

The full runner now snapshots base, route and kernel/schema before the
first group. The second copy under each group's temporary Exact3 root
has the same content fingerprint. This keeps the dependency checks on
one revision throughout a long run.

## Borrowed stacking text

The previous bridge copied image, semantic tag and material strings
from their Text handles. The new bridge lends all three through
with_str. Rust only holds the loans until the call returns. K requests
no semantic tag or popover on metadata or SVG rows. The exact dialog
tag stops before the popover lookup. The comparison runs the original
Inputs::read and the adapter on each row. A separate observer still
captures complete facts, including the fields the bridge may skip.
The additional predicate test compares six requests for each of the
256 byte values with the schema's NodeType methods.

## Bare posting

[observed] The no-std enqueue method reads a schedule before testing
for a clock event. Security is queried first, only on native products
and only for an unmarked event. The clock callback may return a NaN.
The [probe](engine/oracle/enqueue.rs) checks the bits of the sample
in the committed queue and counts calls by recording their order.
Across both native configurations, the two data policies and three
ring sizes, all 1,536 [traces](engine/oracle/enqueue.jsonl) match.
The fixture selects the bare method with cfg on the Linux host.
No cross-target product build is implied.

[observed] With release LTO disabled, the Linux inset benchmark on
9d7587d8 returned the same checksum in all [nine pairs](oracle/bench-9d75.tsv).
Median elapsed time per 500,000 colours was 16,592,189 ns for Rust
and 8,673,541 ns for the K path. Other checks ran concurrently.

## Row replacement through scene

[observed] The scene crate has a K matcher. The engine now uses
[its unchanged source](vendor/scene/row_pairs.lsrk) with one copy of
SceneWindow and ScenePairWork in the join. The [engine owner](engine/pairs.lsrk)
keeps the completion cursor. It asks for the published row only after
a successful number lookup. This preserves the short circuit on an
unknown mount. A missing row is encoded as u32 maximum. A present
out-of-range position saturates one lower so the matcher distinguishes
an invalid index from a miss.

The [probe](engine/oracle/pairs.rs) generates revisions with the pinned
scene producer. The 36 calls cover generation changes, spacers, mixed
row shapes, missing and misdirected index entries, duplicate list
parents, absent numbers and empty parent lists. The replay compares
70 lookup requests, including four unknown numbers, and nine pairs.
The current adapter copies the held scene into the packet. Its cost
still scales with all held rows, even for an indexed lookup. The
index and number directory are Rust loans owned by projection.

## Earlier lifecycle equivalences

The 3094322dc run sampled a different set of 40 lifecycle changes,
all rejected. Three equivalences from the previous sample are retained
here for comparison if selected again.

* In ce_life_remove the assignment at equality preserves the current
  outstanding count.
* When left reaches zero, scanning the remaining entries subtracts
  zero, leaving the result and all words unchanged.
* When the previous and current pending counts are equal, removing
  zero returns success with no write visible to the caller.

## Calls outside the event queue

[observed] The [method probe](engine/oracle/direct.rs) uses the original
delivery, resize and deadline methods. It compares 60 standard and 40
bare calls with the generated bridge and the K requests. The tape
records the fence call before both kinds of delivery. Recorded resize
preserves the original verdict even when it is idle. Ordinary resize
maps idle to accepted. Both arrival extremes and the sign bit of a
negative zero clock reading cross the bridge unchanged.

[observed] The [retirement probe](engine/oracle/retire.rs) uses the
original viewport combiner. A session can relinquish its layout
before the old queue is ready. The queued work is then polled in
order after the session is dropped. In 128 scenarios the probe
observed 400 retirement calls. Each scenario includes one more
call after completion. The Rust closures still supply the underlying
layout work. The probe compares transfers, callback order and the
presence of a pending queue at every return.

## Construction with the viewport provider

[observed] At 49a000de2 the viewport group supplied ce_sample.
This replaces the initial constructor's temporary dimension and font
checks. The [adapter](oracle/adapter/product.py) uses the returned
layout units and exact body bits to construct typed values. The
[comparison](engine/oracle/product.py) uses the scene host sample
boundary from the pinned viewport.rs and checks all three output
words, including untouched words on rejection. In addition to
189 committed samples it scans one million binary32 inputs, changing
one coordinate at a time from the initial 390 by 844 with a 16-point
font. The generator starts at 0xc07e125a. The posted sample path
still uses the windows bounds helper at the viewport group's request.

The native measurement owner now limits a lower-bound query to 32
halvings. A u32-length interval has at most 2^32 possible insertion
positions. Each comparison retains at most half of the positions,
rounded up. The suite probes every prefix length from zero through
33, with 68 queries per length, and also checks repeated zero and
the largest revision number.

## Initial style comparison

[observed] The [probe](engine/oracle/initial.rs) reads the original
measure_style and measure_paragraph declarations and the published
unnamed control constant from the pin. The [four rows](engine/oracle/initial.jsonl)
combine the original and changed stretch and clamp. The check uses
the unchanged schema text and control sources with the two edge
accessors from enums. It compares all scalar fields, empty feature and
variation spans, and the original style and paragraph equality results.
The suite is separate from the integrated runtime graph. The original
Rust tests still exercise the runtime paths in the engine library.

## Sizing stacking scratch in K

[observed] Only one sibling set uses flags and mask at a time.
ce_stack_room verifies cumulative offsets before the first edit and
selects the widest sibling set. Both requests go to the allocator
alongside a worst case of one output triple per child. This reduces
the two temporary arrays in all 32 replay trees from 35 to 20 bytes
of requested payload. The map, output and allocator overhead are
excluded. A separate generator computed counts before converting
them into offsets. Across 500,000 trees the two arrays each asked
for 58,398,323 elements in total for 540,153,537 children. Another
500,000 malformed tables all returned the failure token. This is a
loan size comparison, with no inference about process RSS.

[observed] The first test build failed with LSR0010 on shifts in
two comparisons. Parentheses around the shifts resolved it.
All 234 stock observations matched, 76 tests passed on each native
arm and Wasm, and four focused mutations failed. See
[workspace comparison](oracle/stack-room-comparison.json).

## Host measurement and engine preferences

[observed] The earlier synthetic column identities exercised the
link choice. The revised fixture also takes Column and column_index
directly from kernel/schema/src/metrics.rs. All six host columns, all
six overrides or no override and four routing combinations gave 168
matching rows. Material and Terminal measure using Web. The selected
style can still be Material or Terminal. The production join selects
sc_column_index from the unchanged schema metrics file in vendor.
This lookup has no metric row dependency. The five projection refusal
payloads also matched.

[observed] ce_configure edits the four resident flags through a byte
loan. An existing session must see a sizing update even if the bit
is unchanged. An open request sees rooted already set and keeps this
state on refusal. The canvas-disabled product ignores symbol requests.
The fixture takes the five methods from lib.rs. Its session and open
callbacks record the effects. All 1,280 traces matched with and without
canvas in the two products combined. BorderGrid still contains a
private Rust function pointer. The settings store remains an opaque
Arc held by the admitted plan. Neither crosses the four-byte loan.

## Settings and stacking sample at 8f437cf65

[observed] The sample refused all forty changes to each file. The
first audit exited 1 on an obsolete allowance for stacking line 27.
The old comparison of field >= 65536 against field > 65536 changes
only a field with ID zero, rejected for both style and property. The
new sample did not select that line. Removing the obsolete row and
checking both unchanged TSV files again gave exit zero. The audit
still requires an exact match to the surviving mutations.

## Saved-image admission

[observed] The lead joins core-data's cd_decode_for_account with the
plan's reader, value slots, binary decoding and conformance. The plan
types and reader match the snapshot group's copies. The evaluator's
width and scalar helpers match the state group. The adapter borrows
core-data's plan table projection and supplies flags and fetch headers.
ce_image_room checks the original u64 length before any byte loan.
A minimum 38 bytes per entry after the eight-byte header bounds the
private index. K expands the validated rows backwards after checking
the whole image. The Rust projection now requires no conformance test
or image parsing. It still needs to materialize the typed values from
their admitted byte ranges for the pinned session.

[observed] At 91ed8193 the real decoder and the bridge agreed on
1,000,369 inputs, including 101,961 accepted and 898,408 refused.
The comparison includes trimmed validators, duplicate names, account
scope, secret-bearing fetches, nested lists with a maximum, truncations
and an LCG sample of byte edits. It compares all four entry fields and
the account on success. The separate 960-case scheduler probe still
uses a synthetic decoder peer to observe the order of effects.

## Dirty image output

[observed] cd_kept_begin and cd_kept_append write the wire header,
counts and entries. ce_image_begin and ce_image_reserve size their
loans using the wide host lengths before passing any field bytes.
The evaluator writer helpers match the copies used by state.
The original values remain Rust objects in the live plan. The
adapter borrows a serialized value from Value::to_bytes and asks
K for its place in the output. This preserves the ability to omit
an oversize row and include a later small row in key order.

[observed] The accepted 101,961 images in the decoder probe matched
on re-encoding. Another 20 constructed images matched at the field
and value bounds. The probe checks the complete output including
empty headers, scoped headers and the contents after a skipped row.

## Exactly sized image loans

[observed] At f77a32a63 two sampled faults survived at image.lsrk
line 29. The comparison changing > to >= loses every image that
exactly fills the index. The earlier two-entry case had spare space.
The new cases use eight bytes and no slots, then 56 bytes and exactly
nine words for one legacy entry. Both are valid and need no validators.

[observed] Changing the disjunction to a conjunction had no effect.
CD_NONE exceeds every possible row capacity. Every other return from
cd_decode_for_account counts entries costing at least 38 bytes after
the header. The preflight reserves nine words per such entry. The
capacity check now handles the failure token on its own.

## Full saved-image prefix

[observed] At 605467e0d the sampled comparison changing > to >= at
line 72 treated a cursor at 524,288 bytes as invalid. The new case
encodes two text entries with one-byte names and no validators.
Their payloads occupy 262,139 and 262,045 bytes before plan framing.
The full image has count two. A third entry leaves both the count
and bytes unchanged. The stock and adapted encoders now agree on
101,982 outputs including that boundary.

## Saved values at the boot boundary

[observed] The first dirty take borrowed Rust Value::to_bytes.
The current adapter instead uses the vendored plan transport. The
Rust bridge visits a typed value in postorder. The plan importer
builds the slot and cell arenas. The plan writer emits canonical
bytes, with a second loan when the first is too small. On boot
the core-data decoder already admitted each value. The plan decoder
reads that range again to supply typed events and sharing identities
to the Rust session. Both passes use K. Integrating a K boot store
could remove the second decode.

[observed] The pinned Rust and K decoders begin caching eligible
objects at number 64. The first two equal records each have their
own allocation. Four runs of 70 equal records compare every adjacent
pair for shared records and shared strings. The texts span the
inline limit at 14 and the sharing limit at 24 bytes. A separate
million values at seed a2ea15b0 exercise both directions, including
signed zero, nonfinite refusal, nested options and repeating rows.
The adapter matched the stock image checks on 1,000,369 inputs and
101,982 outputs using these codecs.

## Sibling workspace reuse at 335a4d45

[observed] The scene projection supplies children and a destination
with three words per child. During reverse traversal the committed
count never exceeds the number of children already visited. Each
next sibling group fits after that prefix. K stages IDs and packed
inputs there, then replaces each child ID with its schema flags.
The schema sees one contiguous slice per group and a K-owned
isolation mask. The second pass reads staging slots in ascending
order and emits at most one triple per slot. The output cursor
cannot overtake the next unread slot. This also removes the second
sorted lookup for every child.

[observed] ce_stack_export needs one byte of initialized sibling
mask per child of the widest parent. The earlier live adapter needed
five bytes per sibling in two separate vectors. Both counts exclude
the input, output, candidate, allocator overhead and spare capacity.
ce_stack_publish still accepts disjoint storage. The replay compares
the candidate words, restored child IDs and every published triple
between the two calls before checking Rust's ranks and policies.

## Borrowing the shared rows at 335a4d45

[observed] All 68 records from types.lsrk passed through an imported
function that appends the echoed value to a K arena lent by its caller.
The caller read the inserted row and compared all fields. The record
probe now checks scalar and row transfer as well as storage. Both
explicit targets approved 74 sites out of 74. See
[record loans](oracle/record-loans.json). The arena lives in the K
invocation. A session crossing Rust calls still needs an external
owner for non-Copy event objects and callbacks. The graph still joins
private functions from unchanged providers.

## Joining owners across files

[observed] The ring carries all four order variants as values, including
the original worker stamp bits. The typed queue driver compares event,
arrival, wake, order, legacy time, capture and secure state after every
removal. Five omissions in the real adapter made the comparison fail.
The Rust payload slots retain only objects from the API owner. They
cannot be reconstructed from their wire encoding without losing
construction authority.

[observed] An invalid caller can fail a later precondition even if the
first precondition was deleted. A contract test for an empty conditional
map originally followed the constructor with a deliberately invalid
length. Both programs stopped. Returning directly from the constructor
probe made the missing precondition observable.

[observed] Letting a test instance have only four Wasm pages is enough
to force a genuine allocation refusal with a modest number of records.
The composition test then verifies every committed row and the clone
test checks the owner and write count. The caller must discard scratch
rows from a failed clone. A partial scratch allocation is possible
before the failure. No partially built clone is published.

[observed] A foreign plan can have more derives than the plan retained
by the snapshot. Its extra-step cache belongs to the individual call.
Only a same-plan request requires both persistent tables. The sibling
version of the selector borrows one entry at a time through the
snapshot group's existing ce_snapshot_derive_source. Two different
short-table tests distinguish both boundary checks.

## Joining the six incoming groups at e8e8008207

A declaration can be imported and still need a separate native provider.
The 70 public layouts pass the two-consumer arena probe. The routes
group had independently declared CeRoutesVisit. The production join
compares that complete declaration to types.lsrk and emits it once.
An incompatible local declaration fails assembly. The router packet
transport, canonical location reader, input drop payload reader and
drawing dependency selection each use a private symbol prefix. The
input composition owner also has its own persistent session. The
archive for windows keeps its route module unmodified.

Reusing the full isolated installers would reset the package manifest,
build script and lockfile, overwriting earlier adapters. The joined
overlay uses their individual transformations, limits drawing edits to
the core-engine sources, remaps only whole module names and shares the
same ce-bindings package. The stock and native-feature tests remain
separate. Scratch inputs include the scene and core-route sources for
the groups' provenance comparisons. The full command retains fresh
group reports even if a later phase fails.

[observed] On compiler 3214567e both consumers can loan a local
two-element array of every one of the 70 numeric layouts. The probe
checks edits and the untouched element across the module boundary.
The 195-input joined graph has 12,932 approved sites and 8,063
remaining checks on each target. Its 21 sibling suites have 60 tests.
The 189-input graph already included all fourteen production groups.
With their bridges in place the original engine library roster and
the worker pass. The original contract fixture still stops compilation.

[observed] A memory limit on retention of the scene roots detects
failures to reserve those rows. It misses a failed push on the separate
drawer name table. A second Wasm instance receives strictly increasing
two-byte keys. Its first failed insertion must leave every earlier
key searchable at its old position and the refused key absent.

## Web and the joined graph at 03cc742837

Web's request spans four files with 2,295 group lines. Its build-time
settler consumes work in batches. Saving a cursor alone would consume
new work before the next take. The job saves the end of the current
batch and the dictionary marks an answered URL across all batches.
A later non-GET or nonempty request for that URL has a different error
from a repeated GET. The driver exercises both. A nonzero verdict stops
delivery even at the last item. A failed-resource handle precludes
projection.

The cached web boot passes an empty override list. Its slot evaluator
can read earlier initializers, so a table of independent successful
results is insufficient as the calling protocol. The new job loans the
current array after each result. A failed initializer preserves Unit,
a failed URL launch requests slash, and a failed slash launch terminates
the job. A single builder and one mounted arena belong to each boot.
The root evaluator request carries the frozen plan and evaluation
handles with no instance frame. The head helper supplies inactivity.
An unmapped view remains representable separately from authored site
zero. This interface still needs real plan and session producers.

[observed] The first web sweep refused 33 of 40 changes. Seven weakened
preconditions were invisible on valid inputs. The added Wasm probes
check phase, ID, bounds and work cursor rejection as well as a valid
last row. The second sweep refused all 40. An isolated four-file
consumer passed all four cases on the three test arms and Wasm,
including a separate bounded-memory check for a failed mount. The
vendor test used just the four production files listed in EXPORTS.md
and the sibling test module.

The first adapter build failed because publisher.lsrk also needs
scene_table_bit and base_validate. Selecting the prefix of its own
join.list supplies both. The drawing provider selector also needs
oracle/adapter/values.lsrk, so it now runs in the group's staged
directory. Its posted operation invokes shared/hooks via actions.
Installing the lead's older drawing transform first removed the
method body that the new transform expected. The lead retains the
core hook and uses the drawing group's replacement for the wrapper.
Routes now consumes providers.bundle so ce_routes_render reaches
the same packet module as the other router operations. That resolved
E0425 at routing.rs:291. Snapshot's private session has a separate
native archive. The joined declaration has an unambiguous owner name
and the public record stays unchanged.

## Test cases outside the ordinary event path

The generators in traces run 28 tests including four ignored cases.
Comparing every post and revision works for those campaigns. The
scroll tests also consume the scene producer, linker and schema
directly. The [scroll observer](scroll/research.md) checks those
inputs separately and preserves the allocation assertions in Rust.

Seven portable contract and column cases never post or poll. The
[contract replay](contracts/research.md) also checks property masks,
URL decisions and terminal effects. It retains the failing stock build
and compares a separate generated fixture with one added field.
Expanded native runs agree on 16 missing revisions. These limited
comparisons leave projection, session handling and the provider
operations with their current owners.

The scratch copy preserved original Rust modification times. On a
second run Cargo reused a successful binary even after restoring the
failing fixture. The harness rejected the apparent success. Updating
the copied sources' times before compiling the reference restored
E0063. The trace and scroll reset helper also invalidates the previously
instrumented library on each run.

## Joining the session and retained stores at aa4e82d684

The first ordinary native build emitted calls involving CeEvalState,
CeEvalResource, CeEvalMutation, CeTailCell and CeEvaluation without
the necessary session definitions. Selecting CeSnapshotMount for the
archive brought those rows into the binding generation. The Rust adapter
now uses the generated session in the same archive. The shared record
import experiment remains independent of that selection.

The next joined trace compiled after the consumer transforms were
reconciled, then stopped at a second mutable RefCell borrow. Two
command-count reads shared the lifetime of an array initializer. Each
count now returns through a method so its borrow ends before the next
read. The trace matched all 551 rows. The library then passed 91 tests
and ignored four on that 253-input build.

Two separate native sessions supplied modules called ledger. Only the
drawing module is feature gated. Compiling its Resources source against
the joined crate gave E0599 on lookup. The scratch bridge now binds the
alias to drawing_ledger and uses the original ledger for projection.
The source compiled against both generated Rust libraries.

Two additional shared modules exercise the actual retained stores.
The joined archive's direct ticket operations matched the data provider
on 640 calls across five capacities. The header probe compared ordered
membership differences against ce_publish_headers and used the input
path to select the scroll removals. A test deliberately repeats an
index in two generations. The shared store sorts by slot before
generation and retains both. These comparisons do not supply a live
reader, scene or session from another crate.

## Saved schema and scene providers at aa4e82d684

Five lead-owned dependency copies differed from their current upstream
files. The refreshed copies and new dependencies are byte-identical
to engine/api, engine/core, engine/core-data and scene in this merge.
Core's style operand now comes from its own shared declaration.
The saved-image adapter formerly assigned name offsets with a Rust
BTreeMap. Core-data's cd_schema_names now chooses the first occurrence
of each ID across both type and field rows and writes the compact pool.
Rust lends the Plan columns and counted bytes. The engine's materialized
KeptImage and value objects still belong to Rust.

The staged lifecycle archive passed the engine's saved.compare check.
Of 1,000,369 images, 101,961 were accepted and 898,408 refused.
The same driver checked 101,982 encodings and a million value cases.
All 36 row-pair observations from the pinned callback matched the new
scene provider. Its shape cache uses extra scratch when available.
The shortened loan in the existing adapter remains supported. The
nine K provider cases passed optimized native, ASan/UBSan, Pilot and
Wasm with 251 of 474 Wasm sites approved. The combined check runs
these cases using oracle/ce_providers.py.

## Core-route update at 9103dc16d5

The upstream declaration prefix now includes location/index,
location/input and location/hooks. The prefix also selects
vendor/base/007/text. Its bytes match our existing 006 text provider.
oracle/ce_providers.py selects that provider once for the standalone
replay and reuses the already staged definition in the production
and URL archives. The updated core types depend on the stamp records
in core/shared/journal.lsrk. The lead copies those owner files intact.

[The isolated URL check](shared/urls-evidence.json) ran stock.artifacts
and urls.test with seed 0x71d89b55. A million candidates matched the
pinned core-route answer, including every refusal reason, detail and
fix. There were 53,659 accepted URLs and 946,341 refusals. The same
inputs reached all six admission outcomes. Both targets had 2,513
Lean approvals and 455 residual checks. The 33 tests passed on all
three arms and Wasm. All three fixed substitutions failed.

## Journal handoff at 9103dc16d5

The origin adapter implements DerefMut for a contiguous API payload
loan. A function accepting &mut Vec<Turn> can silently bypass the
handle update when passed &mut OriginTurns. The data installer copies
the state recording function before origin changes its parameter.
Three callback and timer tests failed on the next append with handle
zero. In the combined adapter the copied function also accepts
&mut OriginTurns. This preserves the journal's live prefix across
ordinary and timed writes. The clock driver separately indexes the
new suffix. The dependent passed all 41 tests after the change.

## Retained owner trials at 2eb275736a

[observed] The caller-lent slice and owner arena use the same
CeCoveredSlots. The latter can look up a key by binary search without
first copying the live prefix into a scratch slice. The generation
occupies the high half of the key. Numeric u64 order alone would put
slot one before slot zero of the next generation. The new provider
compares low words first. Removal shifts only the suffix. Replacement
compares both ordered prefixes, publishes each difference into the
original caller grants and writes the new prefix into reserved words.

In a scratch copy of publish/oracle/run.py's source_code() output I
substituted the three shared arena calls for the old slice calls and
removed the three loops copying out and the two loops copying back.
I kept the old scratch length checks so all short-grant assertions
still applied. The original 238 tests, including both new header
tests, passed on optimized native, ASan/UBSan, Pilot and Wasm. The
CePublishView archive built. The trial does not change the group's
published owner or measure a speedup.

[observed] The previous byte-arena lookup returned a handle too early
to accumulate a rank over more than one page. ce_drawer_page_rank
counts each page's strictly smaller entries and carries an equality
bit until the final page. The shared tests cover both pages containing
the same name, earlier-page matches, strict prefixes and invalid
spans. In drawing/oracle/owners.py's staged ledger test I replaced
ce_drawing_rank with the new sibling import. All nine cases passed
on the three arms and Wasm. The native CeDrawLedger archive also
built with the function body joined as for ce_drawer_add.

[observed] The new shared module rejected 39 of 40 sampled changes
at the fast Wasm stage. The survivor on line 21 changes the comparison
of the first unequal bytes. Changing the separate length guard on
that line instead produced a bounds trap for an empty key. The sweep
receipt identifies the exact sibling graph and scripts. The aggregate
verifies the existing Input manifests separately. I tested rejection
of nine changes to source, scripts, manifests, tests and saved evidence.

## Imported K at 6af607bf61

[observed] The lead verified 34 provider files byte for byte against
their owners and pinned the generated kernel/style/api.lsrk separately.
The original generation failed with AssertionError on storage. In
a scratch copy of kernel/style I restored only storage/coverage.csv
from 0949981a2e^, which lists the 12 assigned paths, then ran the
unchanged shared/vendor.py with tree value variables theme projection.
All production sources came from the merged head. The ledger only
provides the path list. No upstream or group file was changed.

The staged K imports in shared/adopt use the original modules, including
the evaluator's reply continuation and trap and the kernel's transactional
graph. An initial assertion expected two reads of one token. The kernel
deduplicates repeated names even when the first lookup missed. The
test checks the miss and hit separately and requires a one-name span.
The Wasm module exports two more tests from eval.lsrk than the native
consumer root. The runner checks the exact set and executes both.

The imported modules replace requests for independent value, binding,
code, scope, tree, mask, token, settings and data read operations.
Live session ownership and property patch resolution still require
owner completions. No producer coverage is inferred from import tests.
