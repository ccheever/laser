# Kept rows experiment

## Run selection

The standalone comparison compiles the original private steady_runs
function without editing its body. The state_work_tests list walk supplies
the pairs of orders. The harness matches occurrences by ordinal and passes
unit runs, plus synthetic weighted sequences and ties. This projection
does not measure template calls. The flags and both tie choices match
on the three test arms and Wasm. K owns the chain arena and refuses
short destinations before editing. The caller supplies initialized flags.
The Rust implementation creates its output inside the function. See
baseline.json for the alternating optimized batch measurements including
both output allocations. RSS includes process startup. This experiment
cannot establish whole-turn performance.

## Positions and subscriptions

The unmodified word-key AVL from engine/core/storage is under vendor/core.
vendor/read.lsrk extracts CoreColumnRead from its types. The map indexes
UTF-8 trie edges and their subtree counts. A root clone adds a reference.
A failed edit drops its trial root. Removing a last descendant returns
prefix ids to the snapshot's free list. Directory and membership iteration
use unsigned and byte order respectively. The 100 map steps compare copied
private Rust modules linked to the pinned crate and its actual Ordered.
Coverage includes shared prefixes, an empty key, U+0000, Unicode,
replacement, repeated erasure, snapshots, rollback and both sides of the 32-bit boundary.
The K-only small arena check refuses a partial edit and then succeeds on
a shorter key. Path splitting costs more operations per byte than Rust's
string-key tree. Arena capacity is retained for reuse until owner drop.

## Additional providers

Standalone builds project base_scalar and base_validate from the
unchanged base snapshot, ce_instruction from core-eval and cd_cell
from core-data. The parent supplies those symbols. The rows manifest
supplies core Ordered, core-data projection and core-regions delivered.
The stack compiler accepts a nested CpRowsRoot. The owner needs a
single executable entry file, so the build joins helpers in manifest
order. Calls inside the group share no Rust source at K build time.

## Rendering, install and run order

The source walk is kept_rows_equal_a_cold_boot_after_every_edit in
state_work_tests.rs. The differential uses 23 order changes including
compacted and expanded versions, with the original private structure_runs,
stage_order and increasing. Each identity in the small model has one leaf
slot. The stub Turn returns exactly that leaf. Comparing a move mask
alone missed a risk in the temporary destination. The replay now checks
every Delete and both Move targets in order, the inserted indices, selected
order, surviving identities, visits and capacity decisions. K owns the
cursor. It walks gaps and unsteady run offsets without enumerating a
stationary prefix. A separate K queue walks generation-tagged slot pairs.
Search is last in first out, removal is breadth first. A short queue
request leaves the traversal retryable. The Rust adapter lends the typed
collections and grows the scratch buffer.

The updated RunPatch stores triples and insertion bytes in K. See the
run patch section for details. Install still owns typed move storage,
recursive instance application, grouping of nested patch edits, and
publication in Rust. K chooses strategy, room, source, subscription
differences, duplicate and width updates. The adapter exposes the
original typed placement slots and the committed and candidate
membership roots separately.

## Bytecode and remakes

The harness compiles the three subjects in the FEED fixture from
state/list/work_tests/page_tests.rs, projects actual code and calls the
original lengths and alias functions. The 159 trace records contain 79
bytecode, 6 alias, 23 order, 37 owner, 8 address and 6 charge records.
Identical records share a replay assertion. Generated comparisons use
the same Rust bytecode decoder, delivered::own, lengths and Rust owner
parser with a fixed seed. The scan covers malformed prefixes, tagged
loads, valid and split UTF-8, numeric lengths and suffixes. The generator
does not synthesize arbitrary valid mounted sessions. It checks a million
inputs per operation, including address encoding and two raw-bit
comparisons. The integrated calls exercise the
original landing, cache, evaluator, keyed forest, and subscription sinks.
K performs instruction selection and charge arithmetic. Landing and
committed-value completion still cross the typed provider in Rust.

The adapter uses K to measure whole renders, classify item identity,
choose render paths and compute accepted charges. Raw binary64 is carried
in integers, including signed zero. A heap handle stands for the actual
allocation identity during one call. The native integration exercises
the original allocation and failure assertions. It cannot prove a second
K session can safely retain the same loans. Writes, nested rendering,
instance retirement and remounts still need the mounted owner. See
[the handoff](NOTES.md) and [the precise rows](coverage.csv).

## Findings from negative checks

Short loans, a full epoch, alias table endpoints, the exact u64 charge
limit, decimal overflow, equal heap keys, overlapping selectors and
invalid cursor offsets required extra tests after mutation. The selective
[sweep](oracle/sweep.tsv) exercises each implementation file. The
manifest commits to the source, compiler pin, vectors, scripts, shared
providers, vendor copies and the individual results. It accounts for 540
refusals and six equivalences in 546 samples. The audit refresh covered
index, readers, roots, owner, runs, patch, patch_store, retained, payload,
sequence, install and moves. Eight unchanged implementations retain
their earlier sample under the same compiler pin. [The survivor ledger](mutation-survivors.tsv) records
the reasons. Repeat a changed sample with `./check.sh sweep runs` or
omit the name to check all source digests and sample changed sources.
The two tie failures must be actual test failures. The 20 named faults
must compile, then fail at runtime.
The native audit also skips each generated call separately. A second
control runs the real map wrappers on the 100 inputs with each of 16
operations disabled independently. The run wrappers have 12 such checks.
The trace also substitutes the original Rust map_old function on borrowed
spans. The method guard requires a position call and detects the bypass
even if Rust computes the correct answer. These controls do not establish that
every mounted call site can be bypassed independently.

The compiler rejected an edited word arena slice, so the second sort
uses a caller-provided loan. A single large loop failed the Lean cutpoint
gate in both the planner and the command replay. Separate coalescing,
removal and command comparison functions verified. The new compiler
identified the loop in the replay. A concurrent ABI rebuild in scratch
also produced an unresolved symbol during development. The adapted build
now takes a frozen copy of the archives and generated bindings and uses
a separate Cargo target. Stock and adapted tests preserve all assertions.

## Timing and memory

[The paired samples](baseline.json) use 188,000 selections per arm with
equal checksums. On the shared Linux host the Rust median was 43.87 ms
(range 35.94 to 73.06 ms) and K was 36.03 ms (35.21 to 49.33 ms).
Median peak RSS was 10,752 KiB for each arm. Rust
allocates the weights, predecessor and flags vectors. K allocates the
chain in one arena and the caller lends flags. Each K call also crosses
the generated ABI. Pair ratios varied from 0.49 to 1.16. Alternating
the order reduces systematic warmup effects but cannot isolate machine
contention. There is no independent noise control or integrated timing
claim. The typed snapshot adapter performs extra row ID copies. The
retained trie can cost many tree searches per long key. These need
separate integrated measurements before any shipping change.

## Joint build

At integration commit aa4e82d684, the parent oracle/ledger.py --all
treats a session path in clocks/coverage.csv as relative to clocks.
The rows-only validation matched all seven assigned paths, their pinned
line counts, kinds and K files. The [full build](oracle/combined-evidence.json)
passed 100 of 110 steps. The first failing line is the two-space
indentation of cp_direct from admission/direct.lsrk in the tab-indented
combined file. The same issue prevents the library and eight owner
builds. No other group or shared source was edited.

A diagnostic rerun of combined.build excluded only admission.
It passed 112 steps including a second whole-archive link with
libcohort.a inserted just before --no-whole-archive. Verification
approved 10,218 of 17,746 sites across 19 groups. The result is
under without_admission in the same evidence file. The joined
owner list still lacks the kept and loan modules. The extra link
checks symbol compatibility with the actual group archive. Cargo
uses the isolated rows overlay.

## Update 7 retained storage

Before this change the full check again observed the same 637 Cargo
outcomes on each side under Update 7. CpRowsPayload now owns the
ordered cells, slot generations and numbers, key charge, body charge
and own-key bit of each kept occurrence. Refused growth rolls back.
A new nested charge is applied inside K. The Rust object keeps a
session handle and converts transient loans. The reverse index also
stores the dirty set and its union with indexed and nested updates.
The two visit sorts now request a K permutation. This adds per-record
session overhead and temporary copies at renderer calls. The previous
benchmark covers only run selection. A separate generated comparison
now includes binary64 identities with both zero signs, subnormals,
both infinities and two NaN payloads on either side.

### Mounted site grouping

K now indexes the own and nested sites by occurrence and child. An own
hit overrides nested work. Each group drops only consecutive equal
sites in its own subsequence. The adapter supplies string loans using
indices from the result. A comparison against the private Rust grouping
loop passed 4,096 generated batches. Mutation testing distinguished two
occurrences with the same child index and two children on one occurrence.

### Installation order

The entries map now uses the K position owner. Instead of cloning and
sorting inserted strings, K writes sources by destination and gives
the host the exact position updates. In-place append passes an empty
survivor table, so its work stays proportional to the tail. Generated
comparisons use the original stage_order body and inspect the actual
sources and capacity across 4,096 permutations and prefix changes.

### Run patch ownership

The run row now qualifies at rung 2. A native CpRowsPatch session holds
the triples in CpRowsSpan records, each inserted position and UTF-8 range
in a CpRowsAddition, and the identity bytes in a third arena. The only
Rust field in RunPatch is a session handle. It can supply temporary
buffers to the installation ABI. Remake takes its str loans from the
existing kept and candidate records using K selectors and a temporary
K name index. A refused seal clears all arenas and a second successful
seal is prohibited. The adapter translates value tags and raw bits for
the unchanged core-eval ce_equal implementation in vendor/eval.

The trace checks 4,096 generated transitions against the original runs.rs
module including moves, visits, deletions, identity reads, owner contents
and indices. The same cases exercise stage_order. It checks all 64
recurring flag combinations plus present and absent indices, nested
values and the binary64 pairs. The portable tests exercise malformed
spans, output lengths, cursor states and retry. A two-byte text arena refuses
a three-byte insertion after the span and addition were staged. The
retry checks all three lengths and a complete lookup. Structured keys in
the adapter are encoded on demand and can cost more than pointer equality.

### Page append

The projection ABI passes derive bodies, page IDs, type rows, resources
and fields in core-data's existing layout. The adapter uses the same
argument conversion as core-data/oracle/adapter/project.rs. The
standalone join selects the required definitions from unchanged copies
of the parent plan provider. cp_rows_projections checks their results
against Rust page_derive for the validated fixtures in the trace.
On each of a million iterations the generator also varies a projection
body, changing opcodes and operands, truncating, adding tails and keeping
some bodies valid. It checks the original page_projection and item type
against the K derive on the same plan tables. The tables stay fixed.

The landing protocol selects the provider request, distinguishes a
miss from a fresh render and charges only the chosen answer. The first
boundary test used an empty body as an invalid key. The original own
predicate accepts an empty instruction sequence, so the invalid vector
now supplies a truncated instruction. The K tests cover a missing
landing, suffix win, suffix miss, fresh render, overflow and bad reply.
The provider still holds the actual cache and write authority.

The first combined verification failed with LSR0102, unknown K function
plan_bytecode_page_derive. The parent includes the plan types, layout
and basic reader but omits that operation. vendor/plan/rows_page.lsrk
now supplies only the missing group-private declarations. The build
checks each against a selection from the unchanged vendor files with
local names. No parent file or public ABI changed.


### Direct run adapter checks

The reference trace also includes the real runs and position adapters
in a separate module. The model lends one slot per old leaf to both.
The comparison covers both move destinations, deletion order, address
replacement, old and new identity lookup, str loans, visit accounting
and all five Recurring calls. Disabling each of twelve methods in turn
has to fail the comparison. The count of transitions comes from the
calls that finished. The million raw-bit key pairs are also embedded in
up to five alternating option, record and list layers.

## Kept batch migration

The native owner build resolves the published record imports and joins
the executable helper text from the lead for owner mode. The shared
portable tests import the exact same providers normally. Wasm arena
loans reject custom linker arguments. Building this separate suite with
the parent flags and using its boolean-aware Node runner solved that.

The adapter converts aggregate children in postorder. The plan store
takes their existing holds on successful construction. This avoids
routing non-finite numbers through a wire decoder that rejects them.
The original Rust allocation remains pinned when identity is observable.
The first abort mutation exposed an untested stack after unpublished
discard. The new test opens a later generation and publishes again.
The first generated metadata expectation transposed own and bytes.
The published CpKept layout and the independent owner test confirmed
the field order, so the trace now reads key bytes, own, body bytes
and nested count in order.


### Frame and replacement tests

The generator publishes a number pair in every iteration. Every
sixteenth iteration also publishes an aggregate or scalar pair and
a string and boolean pair. This totals 1,125,000 batches in a million
iterations. In the first 4,096 iterations all 4,608 calls also check
frame paths and replacement. Depth ranges from zero to twelve. Cases
distinguish absent values from Unit, absent indices from zero and
check usize::MAX. An extra pin reads the original row, item and frames
after replacement. A weak reference checks retirement on final drop.
The direct native probe also checks branching, stale generations,
refusal with a short destination, unpublished discard and reuse.

The bridge allocates a separate plan store for each occurrence. That
is additional allocation and conversion work outside the selection
benchmark. Heap strings, Some, lists and records still need the exact
Rust allocation to preserve pointer identity across providers. The
bridge keeps those pins, contexts and lazy calls until final release.
K returns row and frame facts. Rust converts them at the renderer.
CpKept records the charge at publication. Later nested repricing uses
the existing mutable CpRowsPayload.

### Append provider

The same 4,096 run cases also compare the appending length query and
lookup of each supplied identity without incrementing row visits.
The first isolated rerun used the main build directory for the trace
and a second directory for the skip check. The next lacked walk.rs.
Running the trace and skips together with the original walk fixture
passed. The actual suffix path calls unique_len and identity_index
through dyn Kept, including list::Standing and Fresh. Retained frames
are created only at render time. The ledger, suffix and committed cache
stay in the data provider. No per-row scan was added to the append path.


## Wide logical positions

The Rust oracle returned None for an old position of 4,294,967,299
against a one-element span starting at 3. The old adapter wrapped the
index to 3. Triples, map queries, insertion positions, cursor offsets,
weights and length arithmetic now use u64. An optional run index can
reserve the largest value because an index is strictly below the length.
A position map stores arbitrary values, so it needs an independent
presence flag. Both zero and the largest usize round-trip. Reader cells
use the same two-word directory and an optional next cursor so iteration
can finish after the largest cell without wrapping.

The wide tests represent huge runs with a few records. They exercise
logical sizes without allocating billions of kept objects. Native owner
bindings still check physical slice lengths against i32::MAX. No
measurement here covers a multi-gigabyte single key or a resident
collection of 2^32 rows. Each empty snapshot also allocates a session.
