# Bake observations

MIDI uses the plan-analysis directory, with names in a side column at
the end of its extent. The adapter copies rows without filtering them.
K checks table extents, IDs and UTF-8 before traversal, selects the
first invalid declaration in plan order, and writes the ID and message
separated by NUL. The caller publishes only a successful prefix.
Vendored plan-analysis readers and constants come from plan/analysis
and its vendor/plan. The join selects declarations from unchanged copies.
Base snapshot 006 supplies text validation.

The first 66 Rust vectors passed three-way replay. Negating the sent
test left only 12 passing cases. Cases include malformed element types,
absent elements, irrelevant resources and seeded unknown names. Rust
still supplies compilation and the rest of the runner. The harness
links contract and includes the unmodified private module by path.
A first harness build failed with E0463 for exact_plan_analysis and
contract because Cargo emitted multiple locations for the same crate
name. Keeping all artifact directories fixed the lookup.

The activity validator adds 47 vectors. The shape rule accepts any
non-activities boolean field at this stage. The driver enforces the
separate vocabulary check first. All 113 shape vectors passed in the
three test arms and a separate Wasm replay. The first kmutate command
used Bash source in a POSIX subprocess and exited 127 before seeding.
Using the POSIX dot command fixed setup.

Clock and store analysis share raw bytecode traversal. The projection
copies slot, derive, resource, action, page and argument ranges, flags,
names and code. K selects pagination keys, follows derive chains, and
tracks monotone marks in a local arena. The maximum active branch end
preserves the Rust nonempty branch predicate because instruction PCs
increase. No Rust closure computes dependency sets. Ninety results
include both in-module pagination tests and the release and refresh
fixture plans. Store and readiness evaluate every row per call, so the
scalar adapter costs more than Rust's single-row search. A mutation
that unconditionally marked an already marked slot hung the first Wasm
audit. The rerun bounds each Node process. Surface and session work
remain outside that comparison.

The host pass writes exact-plan Value bytes, distinguishing absent
answers from argument and availability errors. It borrows viewport,
page, canvas, surface-name, bytecode and scalar implementations from
plan/analysis. Surface defaults walk a 33-entry stack and report the
path at excessive depth. The page pass checks string restrictions.
Some malformed schemas are refused before bake by contract::compile.
The oracle builds those declarations with a regular source and installs
the reserved name in the input plan before invoking the unchanged
private function. The original fixture refusal was
`[bake-page-field] exactPage() has no field \`unknownField\``.
402 vectors passed all three arms and Wasm.

The initial integrated adapter for shapes, host answers and dataflow
matched all test identities. Both runs passed 2,275 contract tests,
failed 116 and ignored four. The MCP dependent passed all 19 twice.
Rung 3 requires a passing suite. The 5/5 MIDI cases include compilation
and grant checks that never reach these K adapters. Six runner cases
already failed on stock, one release and five refresh cases.

The [MIDI baseline](oracle/bench.csv) alternates nine 100,000-call
pairs. The Rust allocator recorded zero bytes during each measured
batch. K uses no dynamic storage for this call and borrows 441 input
and 256 output bytes. This excludes input packing, compilation, startup
and the resident plan. Rust borrows the typed plan. K validates and
rescans a packed string pool. Typical batches took about 5 ms Rust
and 52 ms K. Machine load and the extra validation limit attribution.

Layout lint borrows a preorder projection with raw parent IDs, style
variants, frame bits and ordered properties. K checks ancestor display,
placeholder navigation, descendant images and canvases, extent with
point padding, the half-point threshold and explicit zero dimensions.
It renders the diagnostic, including ties-to-even decimal formatting.
At this stage Rust still scheduled root layouts. K now issues the requests. 22 lint traces include
the crate's unbounded, bounded and horizontal scroll examples, controls,
hidden ancestors and canvas descendants with both answer policies.

Tree construction starts with stable mergesort over the four mixed
child tables, preserving insertion order for equal keys. K builds
the per-parent each index and the ordered slot lists. The private
probe reads Rust's actual maps, sorting only the unordered map keys
for comparison. The 21 cases include matching authored orders,
scrambled orders, duplicate regions and the in-module framed source.

The layout pass borrows exact3/layout/unit types and lib unchanged
at bcc4404d9. It selects nearest-away saturation and writes the size,
ordered intrinsic contributions, baseline and optional unrounded
aspect ratio. Fixed cases cover raw half units, NaN, infinities,
saturation and known-size overrides. Text cases use the host's three
Monospace measurements. The solver and text shaping remain in Rust.

Settlement reads the original plan bytecode. Successful ready rows always
settle, and failure aborts before the next row. This permits precomputing
the round and resource transcript even when the data source is stateful.
K marks cursor and member resources first, walks ready rows in order,
rebuilds derive marks after each completion, stops on a stalled round,
and closes store provenance over actual read flags. Rust still executes
the effects. An iterative wire scan finds the first non-finite argument
in lists, records and options. A first Wasm refusal test treated unused
code bytes as required. The projection deliberately bounds referenced
ranges, so truncation assertions now cover the required table prefix.
The scratch adapter passed all four internal tests after these changes.

K now consumes a flat view-indexed forest for preorder and requests
root layouts in order. The host executes the requested layout and
returns a completion or its error. The first refusal selects the
failing site. A synthetic missing root exercises both skipping absent
nodes in preorder and returning the real Rust layout diagnostic.
The full three-arm replay at this point passed 632 vectors.

## Reuse and scope

The local K includes a decimal writer for rounded lint dimensions,
a stable merge over table IDs, a stack for preorder, a canonical
Value scan and the CLI projections. The base snapshot supplies UTF-8.
The vendor files under analysis match plan/analysis by name except
decode, scalar and types from its vendor/plan directory, values_page
from vendor/plan/page, units from layout/unit/lib and unit_types from
layout/unit/types. A byte comparison against the merged checkout
confirmed all 15 copies. The native record import update did not
eliminate the join. The routines share private arena state and do
not copy any records from the lead schema. There is no floating-point
platform math in the implemented subset beyond IEEE arithmetic and
numeric conversion.

[Measurement samples](oracle/bench.csv) have median batch times
5,073,963 ns Rust and 52,919,469 ns K, a 10.43-fold ratio. These
are MIDI validator numbers only. The Rust allocation counter observes
Rust allocation calls. The K hot path has no arena and no allocating
calls. Other workloads allocate scratch and are unmeasured.

The replay covers the two message-shape sources from the original
MIDI test, the release and refresh plan fixtures, the internal
pagination and framed examples, and selected layout-lint fixtures.
The scheduling probe computes an observable trace with the original
private readiness predicate, assuming a successful completion per
scheduled row. The adapter runs the real callback bodies and stops
at the first refusal. This comparison does not expose every live
runner history or every possible intervening failure. A successful
private computation gives no evidence about the unpublished session
API or K ownership of the remaining Rust stores.

An additional [timing run](oracle/bench-repeat.csv) during the
parallel audits gave medians 10,301,223 ns Rust and 86,858,994 ns K.
It used the same inputs and batch sizes. The load sensitivity is large.
Keep the first sample set as the baseline.

## Mutation checks

The [seed log](oracle/audit-seeds.tsv) records 40 faults per local
implementation file, 480 across 12 files, with the unchanged program
passing first. Campaigns ran as the port grew. Each log's source
lines were checked against the final implementation. The command
builds the joined K for Wasm, replays the Rust vectors and probes
loan handling. The Node subprocess has a timeout to stop infinite
loops. A refused mutant can include a compiler refusal or a process
failure. The separate named faults in check.sh must fail a replay
assertion under laser test.

455 were refused initially in the retained campaigns. All 25 others
were rebuilt against added tests. The [recheck](oracle/audit-recheck.tsv)
refused 18 more. These tests cover empty and missing nodes, padded
and flexible scrolls, siblings, NaN formatting, absent flags, final
nested values and overflow. A sparse zeroed Wasm loan reaches the
32-bit output bound with about 54 MiB peak resident process memory.
Seven remaining [equivalences](mutation-survivors.tsv) include two
extra fixed-point scans which can cost time without changing the trace.
The earlier exploratory campaigns also exposed missing clock, grant
and surface cases. Those files were rerun with the missing cases added.

## First integration

The initial 15-writer check compiled and verified K writers on native and
Wasm with 766 accepted of 1,395 checked sites on each build. It
reharvested all 632 answers, passed all three arms and Wasm, then
rejected all 18 named faults. The integration step exited nonzero.
The original and adapted runs each passed 2,275 contract tests,
failed 116 and ignored four. Both passed 19 dependent tests. The
five failing targets were it, llp1248_wave1, pages, ported and vnext.
The failure identities match including multiplicity. Sorting the six
scoped panic excerpts after normalizing thread IDs also gives equality.
The error output and case lists are preserved in evidence.json.

Two early probe compilation mistakes were local to the harness.
The standalone harvest and the scratch copy of bake define distinct
BakeRunError types. Matching the scratch probe with the crate's enum
gave E0308. The probe now matches its own type. Initial wiring also
required the actual CLI trait signatures. The scratch adapters leave
the original tests, test support and public driver unchanged. A
matching failure list cannot validate live ownership in K.

## Steering pass

The refreshed arm selection probe runs the original Rust match and
list iteration bodies with a recording child sink. K selects the
When, Bound or Row frame, its arm and the number of entries. The
adapter borrows the corresponding payload by index. The 162 cases
include no arms, an absent second arm and list lengths 31, 32 and 33.
All 794 vectors passed three-way replay after this step.

K now lowers intrinsic keywords, authored basis points, raw fractions,
calc terms, viewport products and finite environment lengths. The
adapter maps variants and supplies the kernel's environment lookup.
The numeric basis-point reader and record come from byte-identical
copies of num/lib and num/records. The 70 Rust cases check values near
decimal round trips, signed zero, saturation and order of f32 operations.

The BakeScope port uses tagged frame rows, slot and argument IDs, and
indices into the active stack. The nearest binding wins. Cut uses the
carrier region of a component and a checked u16 depth. Item, bound and
index use the exact requested depth. The Rust probe generates active
frame stacks and calls the original Scope implementation. All 168 new
cases including wrong frame types and empty scopes passed.

ResourcePart and mutation reads now use a closed tag dispatch. A
borrowed value stays in the evaluation store. K supplies every new
Value including the three-string failure record. The probe exercises
the original scope on present and missing rows. Its 84 cases cover
all request kinds. A scratch library test passed the four internal
bake tests with the expanded adapter.


## First steering comparison protocol

The assembled source on 9d7587d8 checks without unresolved calls or
duplicate definitions. It has no Slice[i64] or unbounded stack arrays.
The live variable needles have explicit length checks. The new guards
test equal, longer and same-length unequal keys as well as native
arena byte capacity. The Rust whitespace predicate supplies the set
for 68 three-arm sweeps across the entire Unicode code point range.
The addition of arm, scope, dimension and resource tags brought the
committed corpus to 1,116 Rust answers. Five more K guards exercise
comparison, storage, malformed inputs and capacity. The Wasm replay
also probes every truncated prefix of the four new loans, unknown
tags, invalid UTF-8, arm overflow and both sides of the u16 depth limit.

The generated native comparison uses xorshift seed 0x5ae71dcb.
It varies plan rows, names, arbitrary float bits, nested Values, bytecode
including all 256 opcode bytes, grants, frame slots and request states.
Each of 1,000,000 rounds compares all 19 entry points. Three closure
comparisons per round give 21,000,000 calls including repeated cases.
These are comparisons of individual operations. They do not represent
a million distinct complete plans or session histories. The Rust probe
captures child frames and layout requests at the callback boundary.
A typed Rust Plan cannot contain invalid UTF-8, so invalid byte loans
are a separate ABI test. Numeric NaNs compare by class in generated
metrics and dimensions. Encoded values retain their byte comparison.

The binding generator wraps each actual export. In the probe build,
a selector bypasses one call with a zero length. All 19 bypass trials
reached an expected mismatch with a committed Rust answer. The normal
integration build omits the selector. No adapter derives a serde codec.
The native and Wasm builds each recorded 846 Lean approvals out of
1,502 checks. Remaining sites keep runtime checks. The compiler's
record imports do not replace the join of functions sharing private
helpers and in-module state. No shared record is copied into the join.

## Mutation audit of the expanded port

[The current campaign](oracle/steer-audit.tsv) seeded 40 changes in
each of 16 local implementation files. The nine files used by complete
rows rejected 359 of 360 on the first pass. Across all files 627 of
640 were refused and none timed out. The seven earlier equivalent
changes survived again. Changing the list cap test to inclusive also
survived. It writes 32 over an existing count of 32.

The other five revealed gaps in boundary coverage. Env clamps extreme
lengths before loaning them to the dimension writer. Component argument
and slot IDs in the probe coincided. The text failure cases lacked a
valid final empty reason in the Wasm tests. Added raw inputs distinguish
all five changes. The [recheck](oracle/steer-recheck.tsv) runs every
possible column for repeated tokens, so two mask edits each have two
rows. All eight remaining changes match [the explanations](mutation-survivors.tsv).
The expanded Wasm tests were also rerun directly against the full
check's module after adding these inputs.

## Integration on 9d7587d8 and Rust 1.100.1

The complete unfiltered check exited 1 with failed steps reference and
adapter. Both failed the it, llp1248_wave1, pages, ported and vnext
targets. The stock run passed 2,276 contract tests, failed 115 and
ignored four. The adapter passed 2,275, failed 116 and ignored four.
Both passed all 19 exact-agent-mcp tests. Each passed all four internal
bake cases, five MIDI cases, two of three release cases and two of
seven refresh cases. The scoped test files, core_runner.rs and the
inline tests were checked against the pin. The six scoped failures
match after sorting and normalizing thread IDs in panic output.

The single additional failure was
`forma_rows_check::a_worst_case_write_is_checked_within_the_budget`.
The breaking-write case took 12.514296 ms against a limit below
10 ms of thread CPU time, best of ten. It calls exact_forma and
contract_lower directly. It also failed on stock at the previous
checkpoint. Neither the full comparison nor its failure list is
adjusted for this observation.

The [19-writer benchmark](oracle/steer-bench.csv) used the same command,
`./check.sh bench`, with the 19-writer library. Medians of nine pairs
were 12,155,950 ns Rust and 149,941,339 ns K per 100,000 calls.
Both had zero counted Rust heap bytes. The sample variability across
the three sets limits conclusions about speed.

For the [isolated timing comparison](oracle/timing-recheck.csv) I
rebuilt the unmodified integration test binary with
`CARGO_PROFILE_TEST_DEBUG=0 cargo test --offline --locked --no-run -p contract --test it --message-format=json`.
I used Cargo's executable path and the adapted test executable from
the full run. Each pair alternated which binary ran first. Both ran
the exact case above with `--exact` and `--test-threads=1` in their
respective CLI crate directories. Eight of ten stock and ten of ten
adapted trials exceeded a budget. A passing run prints no duration.
This reproduces the failure independently of K. These trials cannot
explain the pass-rate difference or establish performance parity.

## Independent audit follow-up

The [response](AUDIT-RESPONSE.md) maps F1–F4 to the changes and tests.
The clock predecessor bug matters even though the validator excludes
backward jumps. The K pass sees arbitrary instruction slices, so it
now follows the Rust join on those slices too. A direct Wasm check
varies the preceding Jump around the target and the subsequent store.
The maximum live end still describes whether any prior interval is live.

The frame probe holds the layout callback fixed to expose f32 neighbors
of both half-point endpoints. It also supplies a virtualized List
directly through StyleTree operations. These are lint inputs and do
not establish which constructed views a source compiler can admit.
The sparse preorder loan includes one ID per view. Sorting the input
rows in the adapter makes the projection deterministic. K resolves
each edge by binary search. Missing nodes are skipped. The returned
values are the original IDs even for a sparse forest.

The slot probe borrows the exact lookup expression from collect_children.
It checks nearest-match shadowing by component definition, including a
missing fill. The layout probe runs the original lower_style selections
for block text, intrinsic or replaced sizing, and for default dimensions
on a Canvas whose width and height are both automatic. Rust supplies
kernel bases, lays out the tree and performs style binding
outside the operations in coverage.csv. These probes are differential
tests of selected blocks. They do not prove complete view publication.

On compiler 91ed8193 the new generator compared 25 million results
in one million rounds. Each round includes two clock calls, two host
fact calls, three closure calls and one call to every other writer.
The generated single-field numeric viewport comparison checks NaNs
by class. Its first payload difference was a font with bits 0x7f8e24b5
at round 142. Both results were NaNs with identical container headers.
The fixed vectors still carry the Rust bytes.

The [new mutation campaign](AUDIT-RESPONSE.md) exercises the limits
of the input representation. The count overflow tests use sparse
Wasm memory for descriptors that fit below 4 GiB. Resource failure
encoding needs five more bytes than its input. The first overflowing
input leaves no room for Wasm descriptors. A native test maps anonymous
zero pages, touches only the length words and flags, then runs the full
UTF-8 scan on those bytes. The two-byte output makes storage failure
observable alongside arithmetic overflow. The native and Wasm tests
also call the actual result finalizer at and beyond u32::MAX through
a separate test-only entry. Production exports are unchanged.

## Full comparison on 91ed8193

The full command ran in an archive of d105bf59d with the Rust tree
set through the environment. The two suites failed exactly the same
116 contract tests. Each passed 2,275, ignored four and passed 19/19
exact-agent-mcp tests. This time both exceeded the Forma budget
(13.233505 ms stock and 11.749919 ms adapted). All six scoped failures
have identical panic text after normalizing thread IDs and ordering.
The check returned 1 and retains both failure lists in evidence.json.
The path formatter now emits `$CLI/oracle/adapter/integrate.py`
for the lead helper. Applying that formatter to the archived command
changed only the checkout prefix. I checked that expanding the prefix
restores the original command exactly.

The [21-writer benchmark](oracle/response-bench.csv) used
`./check.sh bench` after the suites. The median of nine alternating
pairs on 100,000 MIDI shape checks was 7,960,961 ns for Rust and
105,750,522 ns for K. No timed loop allocated through Rust's allocator.
The K writer used a 441-byte input and 256-byte output. These timings
exclude marshalling and do not measure an end-to-end bake.

## Update 6 on 335a4d45

Before editing any bake source I ran the whole check on the merged
checkout b2b5cb8c9d. [The unchanged run](oracle/update6-baseline.json)
records 1,455 vectors, 74 K guards, 25 million generated comparisons,
21 bypass refusals and 31 named fault refusals. Native and Wasm each
reported 878 approvals and 668 residual sites. Stock passed 2,274,
failed 117 and ignored four contract tests. The adapter passed 2,275,
failed 116 and ignored four. The extra stock failure was the growth
budget at growth.rs line 104. It measured 1.449327606 seconds for 250
uses and 6.936458644 seconds for 1,000. The six scoped failures matched.
Both dependent runs passed 19/19.

### Storage and interfaces

I started with bake/mod.rs. The old adapter sorted all view IDs and
scope keys. K now builds an open-addressed index from arbitrary view
order, and the scope pass already supported unordered membership.
The fixed input recorder orders its fixtures for repeatability. The
adapter never orders the rows. [view_index.lsrk](view_index.lsrk)
defines one public CliBakeEntry record and edits the caller's arena
through an import. Its key and generation distinguish anonymous nodes
from ordinary nodes. A vacant entry uses the row field as the sentinel,
so the entire key space is available. The backing lasts for the K call.

Four retained session vectors became a K-published table of metadata
and UTF-8 names. It supplies pending rows in declaration order, first
matching names and the clock exclusion column. The session no longer
clones the evaluator's resource Values. The evaluator's derived-value
cache now lends a single K table across calls. K assigns consecutive
handles, suppresses caching for local bindings and drops all links on
reset. Rust retains the live evaluator Values behind those handles.
This keeps the evaluator's borrowing rules for nested payloads, with
no serialization depth limit added to a cache hit. The Rust probe
changes an input slot between reads of actual compiled derives and
observes the original cached numbers. Wasm also checks a sequence of
separate calls on one backing and malformed table states.

For layout.rs, the adapter enumerates FragmentArena child rows with a
queue and lends raw layout units. K indexes the original node bindings,
computes absolute coordinates in parent order and uses its own stack
to select the last depth-first visit for each view. The Rust oracle
calls the original walk_fragments. A case where a grandchild and its
parent's later sibling bind the same view distinguishes traversal
orders. The published frames enter the Rust map required by the CLI.

For tree.rs the K wire index stays intact through the builder lifetime.
A five-word query header selects a parent and arm, a slot owner, or
an Each region. K uses a lower bound on child pairs, retains declaration
order for the slot suffix and indexes the per-node region column.
Rust converts the returned rows to the caller's enums. It no longer
creates the children and slot HashMaps or an Each vector. Values for
local scopes and the operations consumed by the style kernel still
belong to Rust. The source rows stay partial.

### Float comparison

The added 8 by 8 grid covers both zeros, both infinities, a NaN, both
signs of the smallest subnormal and the largest finite positive value.
It exercises f32 dimensions, viewport basis, leaf sizes, viewport and
frame sizes for lint, root font size and the f64 clock and viewport
fields. A single-field numeric record may differ only in a NaN payload,
with the option and record tags checked exactly. A raw number used as
an opaque request argument retains its bits.

At generated round 2 the input `060000000000807f00000080` was an
infinite percentage with a negative-zero pixel term. Rust returned
NaN for the pixel term. CalcTable::insert in layout/api/src/style.rs
reserves infinite fractions for comparison expressions. Four new
fixed cases failed before the K change (1,745/1,749 on the three-arm
run at 83a8705051). Both infinities now publish a NaN pixel term and
retain the signed fraction. The adjacent finite extremes still keep
their pixel bits. The calc_infinite mutation removes that rule.

### Mutation runs by compiler

* On 335a4d45 the eight new or edited files were walk, view_index,
  catalog, fragments, dimension, members, memo and text_leaf. I used kmutate
  with seed 2 and 40 changes per file. The command in each private
  copy was `./oracle/audit.sh`. Of [320 trials](oracle/update6-seeds.tsv),
  309 failed immediately. [Rechecking all 11 survivors](oracle/update6-recheck.tsv)
  refused nine more. A bounded arena test checks the first insertion,
  a full index, lookup in an empty index and the exact largest count
  before multiplication. An empty resource name at the end of the
  query covers the four-byte equality. The remaining two equivalent
  fragment bounds are explained in [the table](mutation-survivors.tsv).
* For the other 16 implementation files I retained the [91ed8193
  campaign](oracle/response-seeds.tsv) and its [rechecks](oracle/response-recheck.tsv).
  Excluding walk and dimension leaves 640 changes, 609 refused on
  first run, 22 on Wasm recheck, one on the native size test and eight
  equivalent. These historical figures have their original compiler
  pin. The native size test also runs on every new whole check.

### Measuring text leaves

The kernel interface names ks_monospace_measure. Searching the actual
implementation found the usable ks_pt_measure under properties_text.
I replaced all three Monospace calls and both Paragraph constructors
in the adapted layout file. The [six vendored files](vendor/mono) match
kernel/style/properties_text/mono.lsrk, its vendor/kernel/schema files
common, enums, text and types, and vendor/num/utf8.lsrk under kernel/style.
The join drops the export marker for the internal measure helper and
selects the schema and validation declarations it uses. The same
base/text copy matches snapshots 006 and 007 byte for byte.

The solver lends known dimensions. The K function uses the resolved
font size, raw line-height tag and payload, letter spacing, clamp, trim
and edge, whitespace and wrapping fields. It supplies the three default
monospace factors, applies the textarea default, computes the effective
line height and builds a single run. Min-content, max-content and offered
width share scratch. The final leaf metric conversion stays in K. The
caller gives one mark and one advance per UTF-8 byte. A small fixed
array would put a new length limit on a Rust string.

The 96 added fixed cases and seeded native generator compare the entire
44-byte leaf record against the pinned TextLeaf implementation. The
float grid sends each size, spacing and height extreme through both
authored height tags. Tests include all five whitespace policies,
forced breaks, a zero-width space, empty runs and multibyte scalars.
The named text_leaf mutation reverses the order of offers. The Wasm
check also supplies invalid tags, invalid UTF-8 and short scratch.
All 40 text_leaf mutations were refused on the first run.

The remaining dependency for leaf creation is the inherited font size.
The same computed-row provider resolves direction for box lowering.
The minimal layout caller now asks for that provider.

### Full verification after text measurement

The final run used 0469dec303 with documentation and an isolated
arena caller added during the run. I compared the installed files to
a separate scratch installation byte for byte. Of 1,421 original lines
in mod.rs, 1,047 remain. The corresponding counts are 487 of 631 for
layout.rs and 245 of 419 for tree.rs. These counts include unchanged
tests, documentation and Rust-owned integration code.

The native generator checked 46,001,152 answers for 26 entries, of
which 1,000,128 exercised text. The 2,166 Rust cases and 75 K guards
passed all three arms. The optimized Wasm module replayed all 2,166
cases. Each optimized build had 1,192 approvals out of 2,002 sites.
Every skipped entry and all 37 named mutations failed a comparison.
The eight changed files have 318 refusals and two equivalent changes.
The [per-file record](oracle/mutation-files.tsv) links both campaigns.

The [complete suites](evidence.json) used the same pinned fixture
tree and unchanged test modules. Stock contract passed 2,275, failed
116 and ignored four. The adapter passed 2,276, failed 115 and ignored
four. Both passed 19 exact-agent-mcp tests. The common 115 failures
were present in both baseline runs too. The six scoped messages matched
after normalizing thread IDs. Forma's breaking write exceeded the 10 ms
budget in stock (10.511451 ms) and passed with the adapter. Growth
passed in both runs. The full command still returns 1.

I ran `./check.sh bench` after the suites. The [nine paired
samples](oracle/update6-bench.csv) have median elapsed times of
5,254,598 ns in Rust and 56,089,177 ns in K over 100,000 MIDI shape
checks. Packing precedes timing. The Rust allocator counted zero
bytes in both loops. The K call borrows 441 input bytes and 256 output
bytes. This result measures one diagnostic path only.

## Adoption of the shared bake modules

I merged 3dfd1fda9d and started with the 1,421-line session file. The
group stages the lead's current shared.lsrk and seven modules alongside
the entry. The compiler checks the imports on both targets. No group
copy of a shared declaration is needed. A mutation sandbox locates
these modules with BAKE_CLI, set by the campaign and recheck scripts.

The session transfer contains a 48-byte header, 16 bytes per resource
and 12 bytes per derive. The first two words are status and next
resource. The remaining fields in order are viewport dimensions,
epoch and offset as f64, font bits and the resource count. Resource
and derive words follow the shared field order. K restores the typed
arenas, updates them, and returns a replacement transfer. The host
keeps one loan per living typed value and executable. Reset and save
are K operations. A failed refresh retains earlier writes and the
previous derive results. Successful completion clears derives.
The index of the next provider request comes from cli_refresh_fact.

For the frame stack, K restores the shared frames and cells from
28-byte events. Tags 0 through 3 push a frame. Tags 4 through 6 set a
slot, argument code or precomputed argument value on the top frame.
Map IDs come from the frame position. Popping or selecting a prefix
removes its suffix before a sibling can reuse an ID. The adapter holds
typed Code and Value loans behind handles. It does not keep a second
binding map. cli_bake_dispatch handles slots, properties and derives.
Only the supplied live prefix is visible to an argument evaluation.
The old memo, slot and scope byte entry points retain their original
regression suites. Live evaluation now uses the shared operation path.

### Layout frames

The fragment walk now carries the imported CliLayoutFrame inside each
pending position. cli_layout_child adds converted offsets. A mapped
visit calls cli_view_frame_set in depth-first order so the last visit
wins. The frame transfer is merged into the published table by K.
Both the session getter and fit_content_height ask cli_view_frame_get
for a view, including the zero box on a miss. Rust lends initialized
bytes and the solver's raw child edges. The adapted session and layout
job no longer keep a Rust frame map.

### Tree builder and publication

The adapter packs a node ID on entry to emit_node. cli_view_site_add
returns the allocated view ID. It calls cli_builder_alloc internally.
There is no subsequent sites.insert. Attached roots go to
cli_builder_root. The dense sites, ordered roots and view frames share
one opaque transfer with three counts. On publication the session's
previous table stays live while cli_builder_publish consumes the
kernel result. Success publishes the staged rows with an empty frame
table. Failure returns the previous table. The Rust probe forces a
kernel refusal with a negative document font and checks retention
against the original project method, including the old journal.
The 29 entry points rejected 29 skips and 29 changed results in a
short native run. All four inline test cases passed in the adapted
scratch copy. No shared module or pinned Rust file changed.

### Applying the kernel graph

The style provider now exports a tree batch. Staging its unchanged
`tree` module in vendor/style_api.lsrk lets K apply the fresh batch,
reject unknown destinations, select the ordered root set, commit child
lists and route payloads by operation ordinal. The probe compares the
result with the Rust tree after apply, including duplicate roots, empty
batches, both missing-ID messages and the full u32 ID range. Bake assigns
each node a fresh view ID. The conversion relies on this invariant and
does not support replacements of existing views across sessions.
The typed Rust consumer still needs a StyleTree. Its private storage can
only be constructed through apply. The adapter reconstructs that input
from K's answer. It retains typed property and patch values by handle.
Root-font installation is a separate missing provider.

### Counter exhaustion and compiler update

After merging e8e8008207 I checked the unchanged lead instructions
and read compiler update 7. The driver invokes laser test once per
entry. It requires successful exit and the exact native count for
the valid suite. For each named change it requires a failing exit,
a parity summary and a named failing test. No multi-entry invocation
or empty entry is involved. The update's small fixed arrays do not
replace the arbitrary-size graph, text and resource loans.

The projection initially rebound a local slice to select old frames.
LSR1013 led to scalar offsets over the whole loan. I moved serialization
to cli_projection_write after a repeated Lean cutpoint failure. Details
and the attempted code are in [BLOCKERS.md](BLOCKERS.md).

A serialized table cannot contain enough u32 sites to reach the final
reserved view ID. [The exhaustion probe](oracle/site_refusal.py)
sets the local counter to that ID just before the shared allocation in
a scratch copy. The real allocator returns zero. The guard returns -1
to the caller. Removing it incorrectly returns 16 bytes of success.
Neither the shared allocator nor the pinned Rust source is modified.

### Mutation coverage after the merge

Only session, live, projection, fragments and batch changed in K.
I ran kmutate on those five files with seed 2 and
`--run './oracle/audit.sh'`. Of [200 changes](oracle/seams-seeds.tsv),
184 were refused initially, with no timeouts. The log lacks column
numbers. [The recheck](oracle/seams-recheck.tsv) exercised all 21
possible locations for the 16 remaining changes. All four comparisons
on live line 87 now fail a row or bound lookup. The private graph
test rejects inconsistent roots, child spans and payload slots.
Short destination and child scratch cases exercise the ABI. Together
these checks caught ten more seeded changes. One further refusal
comes from the [separate allocation probe](oracle/site_refusal.py)
described above. Its Wasm result is included in the projection row's
recheck count. The other five changes preserve results on the admitted
domain. For session line 95 one of three positions is equivalent,
so I counted that change as equivalent.

[Per-file counts](oracle/mutation-files.tsv) identify the exact source
hash and compiler for each campaign. Seven unchanged files on 335a4d45
account for 280 refusals. The 16 files on 91ed8193 retain 632 refusals
and eight equivalent changes. The current 28-file total is 1,107
refusals and 13 equivalent changes out of 1,120. Earlier historical
reasons remain in [the explanations](mutation-survivors.tsv).
The superseded fragments bounds are in the prior revision of that
table. A refusal count includes compiler and run-time failures.

### Public layout API correction

The first full run completed all K comparisons. Stock contract passed
2,275 and failed 116 with four ignored. The dependent passed all 19.
The adapted integration build stopped before vnext ran.

```text
error[E0308]: mismatched types
   --> contract/cli/tests/vnext/../support/test_kernel.rs:170:13
170 |             &mut self.frames,
    |             ^^^^^^^^^^^^^^^^ expected `&mut Projection`, found `&mut HashMap<u32, Frame>`
error: could not compile `contract` (test "vnext") due to 1 previous error
```

The inline tests use the private session and did not reveal the
re-export through contract::testing. I restored both public signatures
and kept the private session on the K projection. Each public call now
borrows a fresh frame-only K output and copies those rows into the
caller-supplied map, preserving existing unrelated entries. The
correction changes only the Rust adapter. I restarted the full check
and kept the mutation results for the same K files and tests.

The separate vnext compile first reported two instances of
`error: missing documentation for a function` for the restored
public entry points. With the API docs in place, the original vnext
binary built. In a direct run, 17 of 21 passed. Its four failing names
all occurred in stock as well. No test source changed.

## Shared evaluator cache and session catalog

The next merge (03cc742837) published three more bake helpers. The
first two address mod.rs. I used the lead's stage_bake.py on the
group sources for bake_wire.lsrk. The three wire implementations are
compiled once, imported by the public entry points and the lead's
modules. Named mutation tests that target those implementations
import an isolated changed wire module. The ordinary build imports
the originals. This keeps the original marker locations for kmutate.

The cached_derives table and its private list of value IDs now form
a CliBakeMemo pair. The K transfer keeps both rows and a pool of
length-prefixed Value encodings. The table occupies 8 + 4n bytes.
The next 4n bytes hold the private IDs, each an offset in the pool.
K resets the pair on boot and invalidation, records successful
unowned evaluations and resolves a hit back to the original bytes.
The adapter no longer holds a Vec of cached Values. The trusted VM
conversion must preserve nonfinite numeric bits and deeply nested
values. exact_plan::Value::from_bytes rejects these on its untrusted
plan path. The adapter converts the VM's own encoding directly.

The initial memo reset used d.fill(pair.values,4*n,0). The second
argument is the end offset. A prefilled native output retained 0xa5
in its unused ID words. Changing the end to 8 + 8n fixed the failure.
The fresh Rust probes consult eval_derive and the real resource getters.
The first short run after this change passed all 32 entry points and
64 fault controls, plus 2,756 fixed Wasm cases.

The catalog now takes ordered observations and the source reader bits.
K reduces the reader column for the store closure and builds interleaved
flags for publication. The adapter adds names, calls cli_catalog_publish
through the public entry, and retains only the prefix selected in the
CliCatalogSession. K finds the session and reads flags by resource ID.
The old four-column constructor remains available to the Rust oracle.

### Rechecking layout.rs

The lead marks FixedLeaf, TextLeaf and key_to_view adopted. I traced
the two callback paths in oracle/adapter/measure.rs to cli_layout_measure
and cli_layout_text. The temporary node and generation pairs enter
cli_layout_fragments. The K index does lookup and the K view table
retains frames. I kept all three implementations unchanged as advised.
The public map conversion is still required by the unmodified tests.
The new layout job API expects a solver continuation and a LaSolverReply
per turn. The Rust layout job returns an accepted layout, a budget yield,
a shaping batch or refusal. It does not expose those internal solver
turns. An actual solver for each display mode and the inherited style
provider are still necessary for full ownership.

### TreeBuilder operations

The typed Rust operation vector has left TreeBuilder. The adapter
converts each event to words and borrows just the children, property
values and patches. K uses cli_ops_begin, cli_ops_push and cli_ops_write
on an arena of the kernel's KsStyleOp. Only the returned prefix reaches
ks_style_tree_apply. The projected payload handle now comes from its
operation's value or patch field, independently of operation position.
The Rust probe snapshots the actual graph and compares dense payload
IDs in source order. The already adopted K index supplies ordered
children and owner slots. Bake has no by-view search through past
operations. cli_ops_last is available for that query if needed.

### Evidence for the three revised K files

The style batch changed again. The earlier batch campaign is historical.
This sweep covers leases, publication and batch only. [The seed
log](oracle/revision-seeds.tsv) records 105 initial refusals out of 120,
with no timeouts. [Nine more](oracle/revision-recheck.tsv) failed under
augmented boundary checks. These include misaligned lease rows, invalid
payload references, missing operation storage, exact child spans and
the transition from 1,073,741,823 to 1,073,741,824 flag rows.

The normal fresh-session comparison cannot expose stale catalog IDs.
[The separate probe](oracle/catalog_refusal.py) advances the caller's
handle immediately after publishing an empty catalog in a private copy.
The accepted row has the previous handle. The unmodified check returns
-2. [Five more mutants](oracle/catalog-refusal.tsv) returned a length
of four, incorrectly indicating success. They count as Wasm recheck
refusals. The remaining size comparison is equivalent because one-byte
rows cannot reach u32::MAX after the header and four-byte rows have
length divisible by four. Across all 30 source hashes 1,188 changes
were refused and 12 are equivalent. The unchanged implementations
retain their original campaign pins.

The first named wire-fault probe tried to import a second changed module
beside the original shared dependency. It produced LSR0203 duplicate
native exports even after removing export markers. I stopped that run
and changed the harness to stage a complete private import graph per
wire mutation. The catalog fault then failed 12 of 170 parity tests
instead of failing compilation. I started a clean full check.

### Final comparison after the revised shared modules

The complete native generator checked 52,001,408 calls, with at least
one million per entry. The 2,756 fixed vectors and 76 guards passed
the native, sanitizer and Pilot arms. WebAssembly passed the same
2,756 fixed vectors plus the boundary assertions. Native and Wasm
each recorded 1,713 Lean approvals and 1,079 residual sites. Both
builds include the three new shared helpers. The total rose from
1,598 approvals in the previous 12-module build.

The final check rejected 32 entry bypasses, 32 changed answers and
43 named K changes by observed mismatches. The integrated command
exited 1. Stock and adapted contract each passed 2,275, failed 116
and ignored four. The two failure sets were identical. The scoped
outputs match after thread ID and test order normalization. This
includes one failure in baked_release and five in refreshes. The
four inline tests, all five MIDI tests and all 19 exact-agent-mcp
tests passed in both runs. The three test sources, core_runner.rs
and the inline bake test body match the pinned files byte for byte.

[The nine paired MIDI samples](oracle/revision-bench.csv) have median
times of 7,843,496 ns in Rust and 124,785,285 ns in K over 100,000
calls. No timed loop allocated through the Rust allocator. The K loans
used 441 input and 256 output bytes. This sample is slower than the
earlier baseline and the host load varied. It excludes packing and
does not measure the new evaluator or kernel paths.

## Independent review at 31a620780c

The reduced child-edge test uses the same original Rust lint body as
the half-point comparisons. The layout callback acknowledges the
requested root and leaves the supplied frames intact. The sequence
100, NaN, 40 leaves 100 as the extent. Replacing NaN by 120 makes 120
the extent. Both positive and negative diagnostics run in fixed replay,
as do positive and negative zero viewports and grants separated by
either LF or bare CR. The three newly named mutants failed focused
Wasm replay before the full run.

### Why wide trees scaled poorly

A hidden column with a label on each button has 2N+1 rows. Finding
the column separately for each button scanned all of the preceding
siblings. The new state is one arena of parent links, hidden and
placeholder flags, a replacement flag and direct child maximums.
When the current parent differs from the last row, following the
stored link removes that row permanently from the active stack. The
first pass makes at most N pushes and N pops for N rows. A reverse
pass propagates replacement, followed by ordered diagnostic selection.
Property and name validation cost is proportional to the lent data.
Frame maxima are read only for a strictly positive extent.

These medians of five calls use the same timed command with the
original and revised K. The Rust call includes layout. The K call
includes arena work and starts after the adapter packs the frames.
The timing check also verifies that all calls return success.

| Buttons | Rows | Original K ms | Revised K ms | Rust ms in the full run |
|---:|---:|---:|---:|---:|
| 1,000 | 2,001 | 1.560 | 0.345 | 2.381 |
| 4,000 | 8,001 | 31.835 | 1.395 | 9.252 |
| 16,000 | 32,001 | 330.506 | 3.205 | 27.908 |
| 32,000 | 64,001 | 1,117.846 | 6.530 | 59.778 |

### Computed rows

The kernel now publishes ks_style_node_ref_lend. I regenerated
vendor/style_api.lsrk with the tree and computed groups. The adapter
packs candidates nearest first, including document, platform and bare
text starts. Each direction is carried directly. Each font is referred
to by its word offset, always below 2^30. The kernel selects a carrier
without interpreting its magnitude. The layout writer returns the
original bits, including signed zero. This also avoids narrowing an
authored font to the provider's finite positive encoding.

The oracle creates three real Rust StyleTree nodes with independently
authored directions and sizes and changes the document font. Its fixed
cases cover all 128 combinations of six mask bits and a document bit.
Separate Wasm guards vary starts, bare text, written bits, either
scratch slice, short headers and invalid direction and mask values.
The smallest one-row loan caught the inclusive header mutation. The
mutation changing subtraction to addition in the row count only
differs at the top of the u32 domain. A 4,294,967,292-byte native
loan returned -1 with short scratch. The mutation trapped with status
2 before reaching that guard. The existing native resource boundary
remains checked in the same run.

### Verification on compiler 3214567e

The optimized native and Wasm builds each approved 1,824 of 2,924
sites. All 2,970 parity tests, 2,894 Wasm vectors, 99 controls and 47
named faults gave the required results. The native generator compared
53,001,408 answers. The three current sweeps refused all 120 mutations
after boundary rechecks. The [manifest](oracle/mutation-inputs.json)
covers the current joined dependencies, scripts, vectors and logs.
The earlier records keep their individual source hashes and pins.

The full comparison exited zero. Both Cargo runs returned 101.
The same 116 contract tests failed on each side. All six scoped panic
messages matched after normalizing thread IDs and ordering. Both
runs passed 19 dependent tests. The MIDI shape benchmark measured
5,051,282 ns in Rust and 56,906,591 ns in K at the median of nine
paired batches of 100,000 calls.
