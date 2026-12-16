# Replay port study

This is a chronological log. Initial coverage, compiler behavior and
provider gaps below describe the first pass. The current surface is in
[README](README.md), [coverage](coverage.csv) and [evidence](evidence.json).
The steering work starts at the [silent result audit](#silent-result-audit-after-the-steering-update).

## Digest and envelope

The primary workload for this stage is 10,000 length-prefixed hashes of
the 1,891-byte legacy fixture per arm. Compare elapsed ns within each of
11 alternating pairs and retain every sample. Both arms borrow identical
storage and allocate no heap per hash. Each streaming state comprises six
64-bit words. This is a logical memory baseline, excluding stack spills,
allocator and process RSS. K includes the checked native call. The first
run took about 6.7 ms per K sample versus 5.7 ms
in optimized Rust. In the [initial repeat](oracle/bench-initial.csv) median elapsed time
was 4,566,944 ns for K and 3,925,228 ns for Rust. Both showed substantial
variation under concurrent load. The benchmark covers this digest only.
For a process baseline I ran the paired bench's stock executable five
times under GNU time with format %M. Maximum RSS in KiB was 3108, 3036,
3232, 2944 and 3108. These measurements include both libraries, test
setup and the runtime. They do not isolate the cost of either hash.

The input is built with the pinned crate's malformed/cases.rs and legacy
fixture. Rust links the unmodified crate. Stock vectors are regenerated
under scratch and their SHA-256 is recorded. The comparison covers the
envelope up to its digest. A zero there does not validate a capsule.
Vendored game/data supplies streaming SipHash and byte matching. The core
types file is frozen. Both providers use private records or sums across
functions, requiring a fixed join even with native record import support.
The current harness queries the compiler checkout and hashes its binary. The source pin is supplied by
the lane because the reference tree has no .git directory.

Initial harness failures were missing transitive rlibs (E0463), missing
CARGO_PKG_NAME in components!, and 'clang: error: unable to execute
command: posix_spawn failed: No such file or directory'. Cargo uses
build/*/*/out on this host. Clang requests wasm-ld-21. A scratch link to
the toolchain's rust-lld supplies it. A nonunique mutation selector
also failed before the check targeted the replay call explicitly.

## Keeper

Keeper uses the directory example's reservation pattern. It inserts a pin
before releasing old pins, compacts in order and doubles spacing with
saturation until the cap holds. A K session owns the arena. Rust holds
opaque core Checkpoint objects in matching order and drops the pins K
released. The oracle compiles the unchanged reference keeper module and
feeds it real core checkpoints. Five traces cover history and replay
sizes, an offset start, cadence alignment and predecessor queries.
Freestanding C currently lacks LaserArena. Native parity includes the
keeper. Wasm runs the portable suite without the arena (reproducer in
the lane BLOCKERS.md).

## Record chain

K now owns both rounds of length-prefixed hashing, the two option tags
and the payload of each present fact. Rust still marshals core events
and constructs the tagged frame byte span. The legacy fixture exercises
pointer, axis, release and message payloads besides the pressed and
argument events in the current fixture. The local event reader walks
canonical game/core input bytes pending the events provider. It does
not implement Sim admission.

The first integration used RUSTFLAGS alone. Release replay and scenario
binaries passed, then rustdoc failed with E0433, 'cannot find module
or crate grbindings in this scope'. The adapter now supplies the same
external library to rustdoc.

## Tagged parts and divergence search

K classifies header, tick, crash and extension tags, measures counts and
writes the sealed envelope. Structural vectors cover both fixtures and
seven malformed binary inputs. This stage checks framing and record
invariants. It leaves full save inspection to core and chain verification
to a separate pass. The Rust adapter still maps fields, error arguments
and original bytes. The K search is a request loop. Rust answers calls
on two Probe values, including game-specific save differences. Eleven
traces compare requests, tick, chain comparisons and playback/fold deltas.
The K sort is vendored game/data. The first wasm build failed with
'undefined symbol: __multi3'. Boundary products now use explicit wrapping
within a bound established by division. No general wrapping policy changed.

## Reader and recorder

The first spill driver reported K and Rust archive lengths ten bytes
apart. Measuring the encoded event and record fields in the driver fixed
the expectation. Runtime replacements for the growth decision, supply,
slot bounds, archive sizing, replay and rollback gates passed 147 replay
and 68 scenario tests in debug, 101 and 61 in release.

Two fixtures and malformed line inputs exercised the text parser. The
first checkpoint requirement mutation survived with "2/2 passed" on all
three builds. Neither fixture held an optional checkpoint line. The stock
driver now records three ticks at checkpoint cadence one and requires
that it sees a checkpoint. The mutation is unchanged.

## Checkpoint handles and claims

An earlier adapter duplicated the keeper's sorted directory in Rust.
The revised K owner uses two arenas. One holds pins in tick order, the
other offers vacant handles by index. The live count divides the second
arena into scratch and available slots. A keep reserves capacity before
moving pins. When thinning, discarded handles are written backwards into
the new free suffix. The caller consumes only that release range, also on
release to the first checkpoint. The host transports opaque Checkpoint
objects by slot and never sorts or compares ticks. Four additional traces
test unsorted insertions, duplicate hits, vacancies, release, saturation
and a keeper that does not thin.

The claim policy now decodes a game/data shape, advances two readers and
compares every field except the pause field. A 28-row driver uses the
history test's Args and the stock private pause predicate. It includes
invalid booleans, short or overlong inputs, changing a non-pause field
and the index beyond the record. The driver first failed with 'cannot
find derive macro Data in this scope'. Importing the core reexport
brings both the trait and derive into scope.

The first full text integration passed release and then failed in debug.
Rust reported 'error[E0425]: cannot find function `digest` in this scope'
at tests/codec/checkpoint_order.rs:39:30. This test uses its parent's
import. Restored that import in the debug adapter. The stock test is
unchanged. An earlier scratch adapter check also failed with 'mismatched
closing delimiter' because a macro edit hit a helper's cfg branch. The
adapter edits the original macro before inserting its helpers.

## Rollback

The catch-up path offers one effect at a time. K holds the starting tick,
old and proposed frontiers, simulated progress, requested restoration,
slot budget and the decision to undo or publish. The host retains the
previous frame and staged checkpoints until K commits or cancels. The
driver uses the original rollback_refusal test's Idle game, driver,
presses and pause helpers. It repeats the 257th press refusal at two
target ticks, retries with a valid replacement, stalls, exhausts the
eight-slot window and resumes. The 48 added rows include the returned
error, tick, frontier, retained frame and resimulation count. The first
regeneration stopped at 'stock replay vectors changed'. Removing just
the new attempt rows reproduced the preceding 969 answers byte for byte.

## Providers and limitations

The joined provider files are unchanged game/core types, game/data
types, codec, digest, index, shape, text and refusal, plus text and number
from base snapshot 002. A fixed join is still needed across record-valued
functions and for the dual target build. The compiler's new plain integer
record import cannot remove that join. Files are ordered in modules.
The local stand-ins are the canonical InputEvent byte walker in events,
the save magic gate in codec, the checkpoint contract in replay and the
nested cause tag maps in cause. The local name escape and refusal template
interpreters implement replay-specific rules. Game/data handles UTF-8,
number display, shape traversal and hashing. The committed declaration
and template tables require no Rust source when building K.

At shared revision 4c2a6677, game/core supplies the base group. The
simulation, history, save inspector, input queue, game registration,
game-specific dispatch, first difference and full typed event walk
are still missing. A handle contains a slot and generation, with no
implementation of checkpoint, load, restore or step behind it. The
compiler does not support function-typed parameters or host callbacks.
The request loops handle the narrow Probe and rewind boundaries. They
cannot execute arbitrary Rust games. The full Rust API and fault injection
in lib.rs still bind to those games. The lane's BLOCKERS.md has reductions
and diagnostics for these limits and the missing Wasm arena runtime.

The stock harness covers selected case inputs, all refusal declarations
and the example outcomes. The 16 MiB oversized case passes only its size
to the Wasm validation gate. Typed text and saved game cases get a
request for more validation. The structural pass cannot stand in for
those effects. The crate-wide integration still needs the Rust owners
described in README.md. No test file has an exhaustive, independent K
replay claim. The examples' delivery
configuration and arbitrary metadata and allocation failures remain
weak spots. The negative controls sample branches and do not prove
exhaustiveness.

## Integrated evidence scope

The integration joins static libraries using generated Rust bindings.
It verifies all 21 test and fixture inputs in the scratch overlay against
the reference before building. Rust still presents the public API. The
original keeper module is entirely absent from the overlay. For refusals,
the declaration text remains available to include_str! and provides the
static string pool, while every constructor sends its name and typed
arguments through K. Its code, argument layout and development message
come from K at run time. No Rust formatting of those templates remains.

Only these two replacements are credited with partial rung 3 evidence.
The host retains the opaque checkpoint and Fragment objects. Other
modules have mixed bodies even where many individual calls reach K.
The final milestone would require eliminating that mixture for the
whole crate. The unchanged Rust tests of the actual dependent
exact-game-scenario use the workspace's overlaid replay library.
The production Rust reference tree is never an output directory.

## Standalone build

With RUST_TREE pointing at a nonexistent directory, `./check.sh build`
produced the two native libraries from the joined K. A release Wasm
build of that same portable join with Lean, excluding test functions,
produced 224,066 bytes. Node's WebAssembly.Module reported 80 gr exports
and zero imports. The two native archives were 255,950 and 9,696 bytes.
These sizes include the vendored code. The production Wasm module still
excludes the native session owner. The source joins matched those of the
differential run byte for byte.

## First-pass results before steering

The first-pass run regenerated 1,017 answers. It passed 38 batches on the
three builds, 36 on Wasm and rejected all 49 seeded changes. Lean
approved 950 sites with 564 residual on each portable target and
26 with 19 residual for the native owner. The tests ran without
tier restrictions. Release passed 101 replay and 61 scenario tests.
Debug passed 147 and 68 respectively. Counts include doctests.
Both profiles linked the K keeper, declaration, renderer and catch-up
functions. The coverage ledger credits 2 partial rows at rung 3,
12 partial at rung 2, none at rung 1 and 20 at rung 0. This includes
no completed source files and no test files marked replayed.

The first repository check passed but npm's automatic update notifier
made an unintended GET to registry.npmjs.org/npm, contrary to the lane's
network restriction. No package was installed. Rerunning with npm offline
and the update notifier disabled passed with zero HTTP fetches.

## Silent result audit after the steering update

I checked the production, native owner, test and Wasm joins before
editing them. The largest individual local was 780 bytes in production
and 4,096 in the tests. The largest function allocated 1,920 local
array bytes in production. There were no duplicate declarations,
unresolved calls or methods, computed eq_at needles, signed i64 slices,
budgeted arenas, exported edit arenas or f32 constants used in arithmetic.
The vendored decimal code converts x and p into locals before f32
arithmetic. All remaining f32 declarations were fields of frozen records.
The preflight now checks the joins and runs negative controls on each
build. Its explicit builtin and container method list was checked against
the compiler registry and lowering code.

## Keeper on both targets

Replaced the native arena session with a portable four-operation
directory over borrowed u64 storage. Three words per pin hold the active
tick, paired live and recycled handles and the retired tick. The K state
selects every assigned slot and the number of words needed to retry a
full store. An unsuccessful loan leaves the prior pin sequence visible.
The adapter supplies space, moves opaque game/core objects into selected
slots and drops the exact range K retired. Both keeper vector families
now run in the portable suite. The former arena lowering failure no
longer blocks the module.

### Typed refusal output

K chooses all 119 declarations and the type of each payload. gr_receipt
measures first, then emits the same bytes as game/data Refusal::write into
caller storage. Nested data replaces the child marker with tag 5. The bridge
projects offsets back into Rust static, owned and nested values. The stock
vectors now include every declaration's complete delivery bytes in addition
to code, slot signature and development sentence. Each case also checks an
undersized store. Both seeded writer defects failed the differential tests.
The previous native smoke check only exercised the renderer and declaration.

### Causes

GrCause carries row, ordered arguments, the core save version and a child
conversion request. The host projects Rust enum fields in declaration order,
runs the requested conversion and transports external Display text. 48 new
stock probes distinguish field position, passthrough and nested causes across
codec, registration, link, load and refused variants, including both resource
classes. The non-exhaustive link fallback is unreachable at the pin.

### Probe and divergence

The search requests carry both chain accumulators and all bisection bounds.
Local Probe boundary failures and fold counts go through gr_probe. K indexes
the external right-hand table with game/data gd_sort, requests a comparison
only at shared ordinals and advances both cursors. The host supplies Probe
calls, opens Replay and supplies core first_difference. The caller owns frame
objects and the callback used by the seeded comparison-count test. Five new
ordered and unsorted walks use the original private changed_frames function.
Six boundary probes and eleven search traces supplement the integrated tests.
An initial Rust metadata check reported E0308 for &GrFrames. The generated
binding takes this small record by value. The corrected build passed.

### Example driver

The example requests the original cases module's effects (including outcome
and across_limit), capsule reads, text round trips, open, step and hash. Its
K state selects the next request or terminates on error. An extra executable
checks the driver against the pinned exports with the same underlying Rust
replay library to isolate the example. It covered 10 cases, legacy replay,
three growth paths and the oversized start. This is separate from the K
wasm batches. The standalone trial initially lacked CARGO_PKG_NAME, required
by components!, now explicitly set. A base 003 helper made the original
limit mutation nonunique. Naming the accepted end in K isolated the same
seeded defect again. Both retries passed.

### Recording rules

K owns the first matching pause name and Bool check, Rule decision and
argument range, stale cursor restart and ordered supply requests. The host
transports the development field labels (not encoded in a Shape), invokes
the core log and supplies opaque events. The stock harness includes the
original Rule and take method with a cursor test fixture. Six cursor cases
include a drained cursor with retry enabled and suppressed. Four probe rows
carry complete before and after argument bytes. Rust E0277 in a first
trial identified that Shape needs its own encode method. The resulting
rows and all corresponding mutation checks passed on the three builds.

### Portable checkpoint tests

The initial 46-batch run passed all three execution arms but the wasm
build reported "Lean certify gate failed (1440/2562 sites Lean-certified)".
The four affected functions were gr_check_pins and gr_check_slots and
their callers. Local bindings for the retired and active ranges resolved
the cutpoints. wasm-ld then reported "undefined symbol: __multi3" for
the test's checked product. The test loop already bounds its index by
(end-start)/spacing, so the product fits. With the wrapping spelling the
full 46 batches passed under Node as well as the three native arms.

### Capsule

K now selects frame names and tags, encodes FrameData around core events,
assembles schema sections, handles sparse binary lookup, checks order and
interval coverage, and controls verification and rewriting of chain facts.
The bridge still owns the collection of Rust capsule objects, including
the original bytes and saved simulations. A mutation dropping resource
entries survived the first schema vector because Still had none. The
legacy fixture game adds a nonempty resource section and refuses that
same mutation. The five sparse probes cover gaps and missing endpoints.

### Text format

K emits line labels, ticks, ordinals, numbered players, scalar and hex
payloads, and the separators between event strings. K also scans CRLF
lines, event spans and Unicode whitespace in identity fields. The bridge
projects typed fields, calls the events module for one event and calls
the codec module for the resulting parts. Every original valid line
probe now has a reverse probe carrying its part and external event text.
Seven identity probes include missing and extra fields, overflow, plus
and whitespace. Both directions passed on all three builds.

### Binary codec

GrEmit requests header and tick fields in canonical order, including
optional saves, crash and pending markers. GrParts supplies decode actions
and required header lookups. The host projects the selected values into
the capsule graph and calls core inspect for save ticks. A bottom-up K
merge counts comparisons and sorts handles without moving save bodies.
The debug insertion seed retains its extra work. Six original decodes
exercise descending and duplicate saves. Four original encode traces
exercise the part writer. An invalid generator setup first hit the Rust
assertion "checkpoint spacing must be a multiple of the hash interval".
The spacing for the valid round trip now equals the hash interval.

### Archive and history

K publishes a four-word entry per committed chunk and requests overlapping
reads, rejects short or corrupt reads, encodes and reads the archive facts,
and drives sparse history playback. Keeper owns retained checkpoints. The
bridge supplies Sink, opaque objects, Recorder, game/data FrameData and
simulator effects. Six chunk vectors reuse the original round test's chunk
constructors and private decoder. Eight stock at() calls cover sparse
steps and out-of-range requests. Short reads are terminal even under the
digest fault. The integration still needs the real recorder and Sim.

### Recorder

The K queue cursor assigns a new ordinal only at a category change.
Log requests distinguish detach with and without access to the simulator,
resume, replacement, and history mismatch. The K growth and publication
records choose the lengths, destinations and state published on success.
Four queue runs and four attachment runs supplement the 330 growth rows.
The Rust recording and lifetime token still span calls, including the
RAII release of its shared simulator trace.

### Staged rollback

K now selects a duplicate ordinal, orders the merged handles, chooses the
stalled restore source, and drives content validation, growth measurement,
confirmation, publication and release. Fifteen stock traces cover empty,
repeated and advancing confirmations. Failed measurement cannot advance
to the confirm request. The initial test binding named fail was reserved.
Renaming it and disambiguating the tick mutation from gr_folded got both
negative controls to the intended assertion. The host still holds the two
live KeyMap instances of owned frames and simulator checkpoints.

### Replay

GrRun selects feed, step, verify and checkpoint actions. gr_restore
chooses the nearest save newer than the retained checkpoint. gr_shape_match
pairs fields by ordinal and variants by tag and reports an owner id.
The original private same() and content_shapes mutation helper produced
five schema comparisons, including a removed variant and reordered Ray.
Three request mutations and the field-order mutation were caught. Game
construction, load callback ownership and panic recovery remain in Rust.

### Event words and metadata

The K cursor follows preorder node indices, retaining repetition counters
on the borrowed schema. It requests discriminants, scalar values, byte
payloads and string loans. The shared base parser and Display formatter
handle floating point through unsigned bits. The 39 scalar rows include
signed limits, narrow overflow, NaN, negative zero and subnormals. Walks
use real event types and nested sequence / option / array values. Twenty
one metadata rows cover both generations of fingerprints. Rust still
collects the named declarations and maintains the sorted name index.

### Root and updated toolchain

Test builds send the actual selected and requested Fault discriminants
through gr_fault. Production requests the disabled branch. The oracle
runs the two cfg expansions of the original macro for all 71 tags,
including mismatches. A first call lacked named arguments (LSR0108).
The module list joins the exports, including partial providers.

After the provider refresh all 62 prior batches passed on all three
arms and Wasm. The mutation runner then stopped on a nonunique target
(q.comparisons increment in both search and checkpoint validation).
Commuting the search increment distinguishes the sites. The new check
queries the compiler checkout at the executable and records rustc output.

The independent mutation run removed the early return in gr_release.
A valid populated directory always has enough storage. The additional
loan checks release a newly created empty directory and lend only one
slot for two live handles. Both must preserve the caller's state.

Two recorder mutations exposed missing calls in the vector driver.
The detached log vector now checks observe as well as before. Every growth
case checks eligibility of its recording and checkpoint intervals. The K
misuse checks also cover zero and the first over-ceiling interval.

The replay driver used to assign the requested tick on any zero status.
Removing the continue request could then hide skipped work. It now uses
the completed run's actual tick, including the already-there path.

Independent codec mutations weakened the required flag on checkpoints
and the unknown-tag check. The harness now reseals seven extra part lists
using the Rust malformed fixture's own writer. They include required and
optional extensions, misplaced crash and pending facts, and optional tick
and event tags. The test compares the original Capsule::decode status.

### Event declarations

The game/data update supplies gd_sort_step. K answers each comparison
on two-word (id, tag) keys and borrows the permutation buffers. The
adapter projects static labels in preorder because Shape::encode drops
them. K selects distinct enum subtrees, print rows and variant names.
Both header fixtures and their reversed prefixes exercise the directory.
The first version missed a second edit marker (LSR0105). An 8448-byte
test frame tripped the size audit. Reducing the nodes to 768 words keeps
it below the limit. All 25 new rows pass and three changes are rejected.

## Earlier mutation audit and rerun

The full suite consumes oracle/mutations.tsv. Each old expression must
have exactly one match in the production join. A failed compile cannot
pass this check. Each mutant must fail its named K batch. The regenerated
stock vectors must also equal the committed bytes before testing.

The separate [kmutate sample](oracle/independent-pilot.tsv) has 44 refusals
across the 15 implementation files. The types file contains records only.
Each command used the default seed and one worker. To repeat on one file
in a sourced lane, set FILE to its relative path and use

```sh
kmutate "$FILE" --root . --max 3 --run '. "$LANE_ROOT/lane-env.sh" && python3 oracle/probe.py '"$FILE"
```

The probe takes each vector family whose call graph touches the file,
then runs the three-arm comparison on those batches in the mutant copy.
The tool counts nonzero exits including traps and build failures. This
small sample does not establish mutation completeness. The final sample
has no survivor or timeout. Previous samples exposed required-bit handling,
empty and short keeper release, detached observe, interval eligibility,
stalled replay, confirmation ordering, first supply and rolling retention.
The last keeps a record at the new start and drops a checkpoint there.
All received checks. Reseeding after the recorder edit exposed the rolling
case. Explicit controls in the regular suite preserve the earlier cases.

That build used the shared game/data and game/core files listed in
modules at ff3c572c6 and the unchanged four base 003 files (identical in
004). The earlier local event wire implementation is gone. The save
prefix test in gr_structure and the comparison of projected save metadata
are limited stand-ins. The replay-specific cause tags bridge to core
refusal records. Real world inspection and capture remain provider calls.
The six reductions in repro/ check the shared name inventory and LSR0102.
No new compiler feature is inferred from an absent provider.

## Case attribution

The crate's 19 Rust test files include 16 files with 142 uniquely named
tests and three supporting files. The default profiles omit the
two-contact steering and jumping case in tests/input.rs. The supplemental
release library run sets exact_game_two_contacts across its dependency
graph. Its trace requires this case to reach gr_enum_next, gr_walk_begin
and gr_run. oracle/cases.py matches names across all configurations and
refuses a missing Rust case. The counts in its output are distinct
successful entry points per named test thread. The adapter instruments
only generated wrappers after their checked return. It leaves Rust tests,
fixtures and assertions alone. Calls from unnamed worker threads are
excluded from individual test evidence. A named test can reach an export
while a different part of its workload still depends on a Rust owner.

The first trace join treated libtest's display suffix " - should panic"
as part of the worker name. The raw logs use the function name alone.
The final join removes this suffix for lookup and retains it in the test
list. For example, the seeded seek panic reached 54 K entries. This fixes
attribution without changing any test, result or wrapper.

## Baseline at 378c10b8

The [new digest samples](oracle/bench.csv) use rustc 1.100.1. The median
of eleven pairs of 10,000 calls was 5,111,582 ns in Rust and 6,262,315 ns
in K, including the checked boundary. K took about 22.5% longer on this
workload. Five more executions of the paired binary under GNU time with
format %M peaked at 3152, 3012, 2960, 3164 and 3024 KiB (median 3024).
These are whole-process values for both arms. Scheduling changed during
the run and neither time nor memory isolates replay of a full game.

## First integrated results at 378c10b8

The pinned Rust 1.100.1 harness produced 1,591 rows in 55 families.
All 67 batches passed the three native arms and Node Wasm. The 100
targeted changes each failed their named test. Native64 and wasm32 each
had 1,416 Lean-approved sites and 822 residual sites. The standalone
build returned the same totals with RUST_TREE pointing to an absent
directory. The largest audited production array frame was 1,920 bytes
and the largest test frame was 8,064 bytes.

Release passed 101 replay and 61 scenario tests, debug 147 and 68.
The separate two-contact library passed 99, including the additional
input case. These totals overlap across builds. The nine example exports
also matched on ten cases, legacy playback and growth and starting limits.
The integration used the same K library for the two-contact follow-up.
The follow-up and trace aggregation were run separately on the full
run's output directory while adding them to check.sh.

140 of 142 distinct named cases under tests/ reached a replay K operation
beyond gr_fault. The two exceptions were the idle core input log in fix2
and the synthetic wrong Fragment in refusals. These files remain uncredited
as whole rows. Three supporting Rust files contain no standalone cases.
Fourteen test files exercised the mixed library in every named case.
The trace does not establish that every internal effect ran in K, nor
that all recorded cases have standalone portable vectors.

Nine implemented units and the 14 test rows have integrated evidence.
The six partial owners remain at rung 2. The integrated example uses
the original library for example effects. The other suites use the
overlay with 21 byte-identical test and fixture files. K owns the
replaced operations. The remaining typed projection, game construction
and world storage mean that this is still a mixed crate.

## Provider refresh at d45a2a5d3

The shared core queue now exposes recording lease transitions. The
recorder uses its park and resume decisions, including idempotent calls.
The real guard retains its generation. The replay call observes only the
action from the K helper. The copied provider does not open a capsule
recording or manage a simulator lifetime. In the capsule, the shared
development gate now rejects reserved topics before save inspection.
The K cursor requests the starting save first and then every checkpoint.
Rust still lends the typed graph and performs the opaque inspection.

The event fingerprints for InputKind, PointerPhase and ContactSlot now
live in K, including the additional contact variant. The constants came
from the pinned Printed implementations. Thirteen stock rows include
the tags immediately outside the two default tables. The alternate
build exercises the contact declarations. Shape encoding omits the
original variant names, so the bridge still projects label loans.
The root exposes the nine protocol constants through gr_limit, compared
with the public Rust reexports. Unavailable world APIs still prevent a
complete root facade.

A panic may leave a changed clock. gr_recovery chooses the latch,
checkpoint reopen and attempted-tick refusal using the completion flags
without reading that clock. The host catches the panic and performs
the requested reopen. The same policy handles the final pending step.

Both rollback maps now use the unchanged game/data AVL implementation.
Each six-word node stores a tick and a stable object index. When an erase
moves a successor, the slot of the removed object follows the free link
of the vacated node. The successor keeps its own object. A full tree
requests capacity before publishing a new entry. A replacement at
capacity requires no growth. K decides which expired or speculative
handle to retire next. The host supplies word storage and a vector of
optional typed loans for each directory. It still owns the actual
checkpoints, frames and game. The retained index test fills a three-node
tree, replaces its root, removes a two-child key, reuses the slot and
checks all three retirement boundaries. Both slot and boundary mutations
failed in that batch.

## Portability and independent mutations

The four base files match snapshot 005. Replay uses the shared
whitespace predicate, verified for every Unicode scalar against the
running toolchain. No case folding or platform transcendental functions
are needed. Type 9 and 10 parsed NaNs compare by class, with explicit
payload and infinity controls. The Rust vector writer normalizes only
those expected NaNs. Other values, including the two zeros, keep their
bits. No existing vector was removed.

The first 360 default-seed trials left 55 survivors. The replay tests now
observe malformed field widths and order, private charge and capacity
decisions, exact record bounds, invalid labels and unsigned fields,
claim storage requests, tiny output buffers, inactive probing and example
limits. Checking only a policy refusal missed an unexpected store on an
unclaimed update. Observing the request and argument length rejected it.
In the rerun at 3225178a8, 356 changes were rejected. Four
[equivalent changes](mutation-survivors.tsv) survived. No timeout was
counted. These are 40 trials per completed implementation file. The tool
accepts any unsuccessful process as a rejection. The regular three-arm
mutation suite instead requires an assertion failure in the intended
batch. Neither sample exhausts all possible edits.

Cargo reports the artifacts used for each build as JSON. Parsing combined
output initially raised JSONDecodeError on the progress line. Keeping
diagnostics separate fixed the problem. A focused text test failed with
LSR0002, expected binding name, found out. Renaming the buffer fixed it.
The declaration audit caught a duplicate gr_check_limit before the new
constant rows ran. Their separate family is publiclimit. A supplemental
rustc metadata trial with release libraries reported E0432 and E0433 for
exact_game_drift and E0599 for debug input_log_usage. Linking the debug
test dependencies together fixed that trial. The full integration runs
through Cargo with the pinned lock file.

## Clean build of 3e730c25b

The check used a Git archive with fresh target and compiler cache
directories. RUST_TREE pointed at the pinned disposable copy, and the
lane variables were unset. A second build in another empty directory
pointed RUST_TREE at a nonexistent path. Its production join matched
the first one byte for byte. Lean approved 1,446 sites and retained
846 on each of native64 and wasm32. The largest local array totals
were 1,920 bytes in production and 8,064 in tests. The declaration scan
and its negative controls passed. Every copied K dependency matched its
provider in the merged checkout.

The regenerated 1,643 rows in 57 families matched the committed bytes.
All 69 batches passed on optimized native, ASan/UBSan, Pilot and Node
Wasm. All 109 seeded changes failed the intended batch. The example
matched the ten malformed cases, legacy, three growth limits and the
starting limit. All 1,112,064 scalar whitespace comparisons passed.

The release overlay passed 101 replay and 61 scenario tests. Among
the replay cases, 18 observed both gr_timeline_find and
gr_timeline_change, 44 observed gr_recovery, 49 observed gr_input_gate,
64 observed gr_inspect_slot and 80 observed gr_fingerprint. The counts
refer to test names that reached an operation at least once. They
overlap and do not measure the fraction of work performed in K.

Debug passed 147 replay and 68 scenario tests. The extra release build
with exact_game_two_contacts passed 99 replay library tests. The
integrated check recorded all three profiles and compared 21 original
test and fixture files. In debug, 29 replay cases reached the new
rollback directory and the development input case exercised gr_log.
The acceptance row no longer includes history.lsrk because speculative
retirement now runs in the rollback directory.

Across profiles, 140 of the 142 named cases under tests/ reached a K
operation beyond the fault switch. The two Rust-only cases and three
support files remain at rung zero. The nine implemented units and 14
replayed rows have integrated evidence. Six partial source rows depend
on a real simulator. All six provider name checks still reported
LSR0102 at the merged revision. The offline repository checks passed
22 tests, issue format and 1,522 references in 271 LLP documents.

## Independent audit preparation at 57ddbe47c

The merge did not supply the six missing game/core providers. The
first rerun used 378c10b8. The silent findings for replay matched
the audit's own deliberately bad input. The production join has no
arithmetic with an untyped f32 literal. No platform math was needed.

The latest verification counts Rust source lines by newline bytes,
as wc -l does. The previous split counted the empty string after each
final newline. This reduces the total by 34 to 10,469. Test files with
any unobserved case remain at zero. The inventory records each ABI
call observed in the integrated profiles or example by source file.
An entry without a direct trace can be an internal K call or a helper
exercised only by differential tests. Direct observation of one export
does not prove the other operations in the same module ran. The row
notes and interface table specify the division of work with Rust.

### Guard and mutation coverage

[The sample](oracle/independent.tsv) covers all 15 implementation files.
types.lsrk only declares records. Each run seeded 40 changes against
a successful clean control. Of 600 changes, 596 were rejected, four
were equivalent and none timed out. The four survivors are the already
handled kind 5 in cause, the empty read at the end of a history buffer,
an unused return field during recording attachment and a redundant
end-of-buffer check in text. The [explanations](mutation-survivors.tsv)
include equivalent mutations from earlier samples too. The tool counts
any failing run as a rejection. The separately seeded controls require
a failing assertion in the specified test batch.

New observations cover admission and refusal order, sparse checkpoint
publication, recording progress and overflow, claim shapes, rollback
windows, seek to the current tick, exact space for a hex byte, CRLF and
the final unterminated line. Width conversion now calls gr_length before
handing host counts to K. A control using as_u64 on the maximum integer
failed with LSR0105, integer literal 18446744073709551615 does not fit
u32. A typed u64 local fixed the control. Each of the 119 refusal rows
has declaration, rendering and receipt comparisons. These finite tests
do not prove all combinations of simultaneous faults.

### Generated reads

The first generated binary run failed at input 4 of seed 812c34febeef5678.
Both implementations returned E0901. Rust reported E0121 with offset
926 and the argument "a length within the bytes". K reported E0120
with offset 1092. A complete length word that exceeds the remaining
data is invalid at the word itself. Only a truncated length word should
give end of input in that comparison. gr_next now returns that distinction
to the bridge. The envelope batch checks both offsets and the targeted
mutation collapses the two causes again. The first archive after the
guard changes was stopped when this issue was found. A fresh archive
includes the correction and the generated reader comparison.

The harness links the unmodified library and the overlay against the
same Cargo artifacts. It mutates real recordings, re-seals binary parts,
varies flags, lengths, order and tags, and composes text lines from
headers, tick records, player frames, escapes, integer limits, control
characters and Unicode. Invalid UTF-8 can enter the binary interface or
escaped fields. The public text interface takes a Rust str. Success
comparisons include the decoded graph because encode can return preserved
original bytes. Refusal comparisons include the nested Fragment and
Display. The hidden debug entry that intentionally trusts corrupt counts
is a negative control in the original Rust tests.

## Queue integration at 9a723f226

The hourly merge published gc_sim_check_capsule_inputs and
gc_sim_record_capsule_inputs. The 20 copied K files match their
providers byte for byte. gr_pending_gate now submits the canonical
pending queue for the core check before the frame or saved-state
checks. Development recording and delivery retain their separate
diagnostics. The lease controls exercise a valid new generation, a busy
guard, exhausted generations and a reserved message preceding both.
The first draft of those controls accidentally replaced the QUEUE
substring in three constant names. The log batch failed with LSR0001,
expected a closing parenthesis. Restoring the names fixed the controls.

The new core operation takes a pending slice, an active bit and a
generation. These are private to the running Rust simulator. The K
lease tests can supply all three, but the integrated recorder still
needs the real trace guard and the lifetime of its simulation. The
recorder reduction therefore checks gc_sim_lifetime. The earlier
missing name gc_sim_record_capsule_inputs is now resolved. All six
current reductions still diagnose LSR0102.

The pinned environment changed to 2f0700f0 during the preparation.
The no-source and full builds use that compiler. The extra provider
bodies raise the counts to 1,692 approved sites and 1,014 residual
checks on each target. The standalone production join matches the
archive's full join. The previous benchmark remains dated to its
original compiler.

The first run of the early-return check stopped at the required entry
list with AssertionError on gr_claim_field. This helper now runs inside
gr_claim_select, the call that also checks the record shape. The list
now names that entry and requires gr_binary_gate, gr_history_cut,
gr_window_valid and gr_record_interval as well. All 168 injected early
returns failed the selected tests with the corrected list. The next
archive was stopped during debug compilation to pick up the new queue
provider. This produced a nonzero Cargo exit. The following clean run
also requires the new gr_pending_gate call.

The new capsule export changed the population sampled by kmutate.
The next capsule sample missed a hash or emitted flag inconsistent
with the tick interval, a missing end anchor and a short topic error
buffer. Seven assertions now distinguish those cases and valid
neighbors. The verification run with the earlier assertions was
superseded after native parity. All tests run from the updated join.

## Integrated run from 814c90f41

The Linux x86-64 run started with a Git archive, empty Cargo target
and compiler cache directories, the disposable Rust reference and
unset lane variables. All 107 crate files had identical hashes after
check.sh returned. The evidence file is copied from its output directory.
macOS arm64 was not available. The independent mutation sample for
capsule rejected all 40 faults after the seven additional assertions.

The compiler was 2f0700f0 and rustc was 1.100.1. All 1,643 vectors
in 57 families matched the Rust oracle. The 69 batches passed on
optimized native, ASan/UBSan, Pilot and Node Wasm. All 120 targeted
mutations failed in their named batches. The generated comparison
accepted 114,293 binary inputs and 35,376 text inputs out of one
million each. All successes, refusals and both binary size probes
agreed with Rust. The example passed ten malformed cases, the legacy
recording, four limits and the complete Unicode whitespace check.

All 21 test and fixture files matched the originals. Release passed
101 replay and 61 scenario tests. Debug passed 147 and 68. The extra
two-contact library run passed 99. For each of 166 replay entries
and three example entries, the selected passing case failed when the
binding returned the injected error before calling K. Of 142 original
test names, 140 entered replay K beyond the two excluded helpers.
The two previously described Rust-only cases remain at zero. The
coverage inventory is unchanged at 23 files on rung 3, six on rung 2
and five on rung 0. The crate remains partial.

The offline repository check passed 22 caps tests, issue format and
1,637 references in 271 LLP documents. The six provider reductions
were checked again at 9a723f226. The next integration work depends
on the missing simulator operations described above.

## Response to the two audits of 334ed4384

Both reviews identified the same refusal ordering problem. A pending
buffer can start with a perfectly valid development message, then end
with extra bytes or another event missing a field. The Rust decoder has
to finish the whole list first. A reserved prefix is insufficient to
select the delivery error. The stale copy of core stopped at the prefix.

I added stock answers for the three reproductions, their delivery variants,
valid reserved and empty lists, and four radix inputs. With the previous
providers, test_gr_pending_0 and test_gr_radix_0 failed in the three-arm
run. They passed after replacing the published files byte for byte. The
provider check compares the actual join list against the checkout before
either build mode runs. Base 006, input_recording and log came from the
integration branch. The source files and test inputs stay local to the
crate or its output directory.

A matching error string did not establish who selected it. Previously
Rust's UTF-8 conversion could repair a missing K check. The K token now
carries the decoded prefix length and error length. Direct comparisons
use the original private helpers in a separately compiled copy. Four
negative runs stand in the Rust answer for one helper at a time. The
counter covers only the invocation in question. Separately, a manifest
records all calls by enclosing Rust function, and early-return controls
exercise observed ABI entries through the unchanged tests and example.

A second problem with aggregate traces was scope. A Rust FrameData decode
projects real owned InputEvent variants in three bridges. I reduced the
codec, history and text claims accordingly. A gr_frame_data vector protects
the standalone frame scanner, while the integrated reader calls
gr_frame_open and then uses InputEvent::decode. The Vec sink now receives
one bounded loan at a time. A generated comparison crosses both sides
of the loan boundary and checks the untouched suffix of the destination.

The performance observations also reproduced in the old source. Each
new enum scanned all preceding enum ids. A balanced tree now stores the
encountered ids. After an existing id, the cursor skips its nested nodes.
The independent fingerprint lookup takes triples in sorted order and
halves the remaining interval at every step. The integrated schema path
uses the pinned fingerprints separately.

## Provider refresh at a12f43a78

The merge of 7ed7c602a changed three dependencies. The data codec now
checks lengths through gd_limit. The sort loop tracks its width. The
shape traversal can borrow a stack for declarations. I refreshed all
three vendor files before the final run. The previous archive at 2c8a538b3
had already passed the 71 three-arm batches and Wasm link and execution.
I terminated that obsolete run during integration (exit 143). Its output
does not supply the counts in evidence.json.

The old provider check stopped on gc_sim_lifetime. The core history group
has private lifetime and checkpoint operations on its own GcSim. Its
README documents the remaining binding of payload roots and game
callbacks. Neither private function can take a live Rust simulator's
handle. The reductions now check that both internal definitions still
exist, and test two other missing dependencies from these files, the
live save used by Recorder and the counters used in RollbackReport.
All six missing names produced LSR0102 under the current compiler.

## Clean run of 7c93c2913 with compiler 335a4d45

The environment moved to Update 6 before either archive was built.
The compiler binary SHA-256 in evidence matches the installed binary.
Merge a604898da brings in the compiler revision. Its upstream diff from
7ed7c602a has no changes under replay, core, data or the base snapshots.
Both provider and reduction checks passed again after the merge.

The new cross-file loans support scalar storage and fixed-width records
in a linked invocation. Replay already uses a single definition of each
record, indices and lent storage. A general live Sim, checkpoint roots,
typed callbacks, Strings and Vec-backed event payloads still need real
owners that survive calls from the public Rust API. A per-invocation
arena does not supply those bindings. The three new partial rows mark
that boundary explicitly. The remaining private callbacks use requests
and completions because they require a captured game or a sink.

All 113 archived files had identical hashes before and after the check.
The separate Rust-free build produced the same source join. Both targets
had 1,720 approved sites and 1,021 residual checks. The maximum local
arrays per function totaled 1,920 bytes in production and 8,064 bytes
including tests. All 1,657 vectors in 59 families regenerated. All 71
batches passed native optimization, sanitizer, Pilot and Node Wasm.

The generated comparisons agreed on one million inputs to each of the
two public readers, both escaped token readers and the pending gate.
Each pending input ran in both delivery modes. Binary decoding accepted
114,293 inputs and text accepted 35,376. Checks also exercised a
duplicate pending part, a sealed capsule at the byte limit and one byte
past it, and windowed sink transfers. The example agreed on ten malformed
cases, legacy replay, four limits and every Unicode scalar's whitespace
classification.

The two packages passed 101 and 61 release tests and 147 and 68 debug
tests. With two contacts enabled, the replay library passed 99. The
archive kept 21 test and fixture files unchanged. Of the 142 named
cases, 140 entered K beyond the generic fault and width functions.
The manifest covers 206 call sites. The check rejected 169 early returns
and four individual Rust substitutions. All 138 targeted mutations were
refused. The independent sampling campaign spans the provider refresh.
It exercised all 15 replay implementations, 40 trials each, with a
successful unchanged copy per file. After the extra event and text
checks and rerunning the one timed-out capsule trial, 596 failed and
the remaining four are equivalent. See AUDIT-RESPONSE.md for details.

## Frame event ownership on compiler 3214567e

The third audit at 549c1a092 verified the six completed units and fourteen
test files. Integration had changed one event provider, two data files and
the base snapshot name. The join now includes those peer files from
e8e8008207 and the four matching files from snapshot 007. It grew from
1,720 Lean approvals and 1,021 residuals per target to 1,749 and 1,056.
The pinned compiler changed at the same time as the join, so these totals
cannot isolate an effect of the prover alone.

The Rust capsule reader and Data reader both consume an ordinal followed
by a list. Their count policies differ. Capsule checks for at least 17
remaining bytes per event. Its debug seed deliberately skips this check
and reserves against the count, which the original malformed test detects
by measuring peak allocation. Data bounds count by the number of bytes
left and can then report a short event. The new reader preserves all three
paths. It never derives an index into the variable fields until the core
event reader accepts the event.

The ABI lends 32 GrEventRow records per call. Each row contains the
scalar fields and two offsets with lengths into the original input. Byte
payloads can span the whole frame independent of the row window. K returns
the next byte and remaining count, or the first typed refusal. The two-row
K tests and the 65-event comparison both exercise the continuation path.
The ABI test also lends no space and checks that a nonempty cursor stays
put. A final truncated event tests refusal after two successful loans.
The overlay retains the public Rust Vec, InputEvent and owned payloads.
It still has to deliver them into a live Rust Sim.

That sample used 40 changes each for search and payload. All 80
failed in the copied K tests. The other 560 outcomes follow their earlier
compiler pins. Of 640 samples, 636 failed and four are equivalent. The
two independent audit survivors on search are separate from these 640.
The interval tests now include both sides of the equality, equality
itself and the largest reachable multiplication. See AUDIT-RESPONSE.md
for the successful-answer substitution controls and linker limitation.

## Replay tables, headers and text on 3214567e

Before the first edit the clean check of de4f83dc77 passed 72 tests
on all three native arms and Wasm, 1,682 rows in 60 vector families,
144 named mutants and 170 early returns. Lean approved 1,749 sites
and retained 1,056 checks per target. The Cargo totals were 101 replay
and 61 scenario in release, 147 and 68 in debug and 99 two-contact
library tests. The first changes addressed the largest files first.

### What moved

* Replay supplies one immutable declaration slice. K keeps the first
  match for each of the tag and fingerprint, including duplicate and
  absent keys. The Rust projection keeps the registered game's labels.
* Recorder and history lend lengths. K computes the prefix charges,
  record charges and total. Seven bytes belong to each tagged part.
  The u64 maximum is a saturation sentinel. Actual admitted capsule
  sizes are bounded by the 16 MiB wire limit.
* Rollback lends both the tree and its backing words to a bounded K
  walk. The inclusive upper tick becomes an exclusive end after K
  excludes u64::MAX. Only indices for the matching range return to Rust.
* Events uses index and width slices to select fields and reject empty
  names. K compacts the sorted adjacent comparisons to retained indices
  and reports conflicts. The owner of a static label is still game/core.
* Codec uses the K data reader for identity, tick rate, ticks, hashes,
  counts and chain values. The corresponding writer also handles frames,
  tagged bytes and all InputKind variants. History and capsule use it for
  the archive, record chains and pending events. The host lends raw
  strings, blobs and label spans and constructs the public Rust objects.
* The public core save reader now checks saves on all three paths.
  Replay imports unchanged copies of the core LZ helpers and decoder,
  chance id, pending input and four save files. The join selects the
  declaration prefix from the encoder and chance file. Including the
  entire encoder would add an unused 16 KiB hash table. The stack audit
  remains in force. A short workspace returns a retry size. The adapter
  exposes argument bytes only after validation succeeds.
* Text uses a K cursor for the active tick and input-shape selection.
  In particular an optional part with tag 20 must never establish a
  required tick. K owns delimiter positions, line endings, field widths,
  frame and part budgets, escaping and numeric conversion. The Rust
  bridge lends byte storage, builds the public String and calls the
  codec and event providers requested by K. Their use here gives no
  credit to the remaining Rust graph in those other files.
* The root has K limits and fault dispatch. The reexports still need
  the actual game providers. No replacement game or new local model of
  the public Sim has been introduced.

### Evidence and limits

There are 295 additional stock vector rows. The axis matrix crosses
positive and negative zero, both infinities, two NaN encodings, positive
and negative subnormals and one. Every serialized byte must match,
including the canonical NaN bit pattern. The older text atom parser
compares NaNs by class, as required by R4. The events row remains partial.

The generator now compares the rendered text of every accepted capsule
as well as binary and debug output. A seventh million-input stream
corrupts a real checkpoint and compares ordinary and capsule inspection
with Rust, including the tick, argument bytes and debug representation
of failures. The fixed seed f63ed136f31614a4 accepted 530,710. Fixed
and generated tests sample the format. They do not exhaust all schema,
content and checkpoint combinations. The in-memory ABI still expects
individual borrowed objects to fit u32. No 4 GiB allocation was tested.

The first declaration test failed on all arms. Its reader used offsets
56 and 57 inside the fingerprint. The final reader checks bytes 60 and
61 of the same Rust vectors. A temporary vector driver initially missed
CARGO_PKG_NAME and compiled the debug-only seed against a release
library. Using the stock release configuration resolved both errors.
The first overlay compile got E0308 for a borrowed GrTextCursor.
The generated binding takes that record by value.

The first independent sample of encoding rejected 32 of 40 changes.
All eight survivors were in the save status translation. The added
probe distinguishes a request for nine column rows from pending error
9, forces version 3 to upgrade an eight-byte queue with 15 and 16
bytes of space, retains an unknown variant's tag, and compares the
reserved topic under ordinary, development and delivery inspection.
A named borrow originally blocked subsequent edits with LSR1003.
Inlining the short loans fixed the test. All 40 changes then failed.
The earlier archive was stopped with status 143 after parity so the
new tests and four additional targeted mutations would be included.

The catalog rejected 38 of 40. The two equality changes both give
u64::MAX whether the result is saturated immediately or summed exactly.
See mutation-survivors.tsv. The stored sample keeps all 640 prior rows
byte for byte under their recorded pins. With the 80 new trials this
gives 714 rejections and six equivalent changes. No timeout counts as
a rejection. For the two new files the input digest hashes the preceding
tab-separated fields of sweep-inputs.tsv without a newline. The provider
digest covers sorted path, tab, SHA-256 and newline for every vendor
file. The probe digest covers the actual native entry source including
test code and vector bytes. The catalog ran before the unused GrTextCursor
declaration was added. Removing that declaration from the current probe
reproduces the original probe byte for byte.

### Final checks and row attribution

The archive of 3569bbc5a9 started with empty Cargo and Laser caches.
The 130 source and fixture files inside the archived replay directory
kept identical SHA-256 hashes. The standalone no-Rust build produced
byte-identical K. All 28 providers matched the checkout. Each target
has 2,019 Lean approvals and 1,264 residual sites. The 1,977 rows in
69 families produced 83 passing native, sanitizer, Pilot and Wasm
tests. Each of the 177 targeted mutations failed its named test.
The release, debug and two-contact totals matched the baseline.

The added stock control ran as a separate final stage from a fresh
archive on the same traces. The only change to check.sh adds this
invocation before the case report. Its 184 library and integration
entries share one unmodified debug suite. Three example entries share
the stock vector executable. Each corresponding Rust test must pass
and the trace must reject its substitution for the observed K entry.
The 16 reviewed source digests guard changes that leave calls visible
but replace the result. These checks complement the 187 runtime
early returns, the four private text bypasses, the discarded search
comparison and five deliberately altered successful answers. The
runtime substitutions do not independently corrupt every successful
answer. A matching source digest requires review of the underlying code.

The new text comparison catches loss of the active tick, the last byte
of a rendered line and the first byte of a scalar field. The stock
comparison and these controls support raising text.rs to rung 3.
The inventory was regenerated against the measured traces after the
promotion. Rung 3 now covers 21 files and 5,912 lines including 14
replayed test files. The eight remaining partial files cover 3,332
lines. Five test files totaling 1,225 lines have at least one missing
case or no independent case. See coverage.csv and the reductions in
repro/. The crate still needs public live-game operations and typed
storage before it can claim full coverage.

## Audit of 31a620780c on compiler 3214567e

The initial unmodified guard reported that vendor/core/events/contacts.lsrk
differed from ../core/events/contacts.lsrk. I copied the provider from
that checkout. The new contact rows replace three operations replay
never called. The four shared base files already matched snapshot 007.
The separate build without either Rust tree variable and without lane
variables verified 28 unchanged providers, native64 and wasm32. Lean
approved 2,212 sites and left 1,294 residual checks on each target.

### Text failures exposed by the reviewer

The reviewer found no wrong result in the original implementation.
The two surviving edits exposed lost information in the differential
tests. Rendering a parsed capsule first normalizes the optional plus on
each hex byte. Looking only at frame acceptance loses the count when a
later event parse fails. The stock harness now replaces the arguments
line before parsing and compares frame counts before decoding events.
It contributes eight argument spellings and eleven separator bodies.
The isolated token batch passed cleanly and failed under each change.

I also rebuilt the generated comparison against the actual M3 library.
Both accepted legacy argument spellings produced E0952 in the mutant.
Running the existing generator against that same library reached the
unhex("+f") comparison and rejected the mutation. This holds both before
and after the part reader change. See [the response](AUDIT-RESPONSE.md).

### Part and header storage

The wire reader used to allocate owned byte vectors for every part
and use an array of optional vectors for header lookup. K now fills a
32-row reusable GrSpan slice and a 14-row GrHeaderSpan slice lent across
pages. Each span addresses the original input. The first malformed part
is the last row of its page. This preserves the parse failure before
any checks on the ordering of tags. The existing gr_part state machine
refuses duplicate headers before any of their spans are consumed.
A two-row K test forces page changes, a truncated field, tags zero and
14, empty fields and retained offsets. Four targeted edits changed
advancement, count, tag range or error handling. All four failed that
batch. The overlay still builds public Rust objects from the borrowed
payloads, so codec.rs remains partial. Only that file changed among
the 16 reviewed sources. Applying adapter edits in memory and writing
each file once produced byte-identical sources to the sequential edits.

### Independent mutations

The first codec sample refused 37 of 40. An unchecked duplicate hash was
observable by calling gr_part twice for the same tick. The other two
changes required direct calls into the native ABI. The application
already rejects a capsule over 16 MiB before gr_next. Its decoder always
supplies nonempty rows. A generated-binding test now checks the limit
and the byte above, an empty row window, a short header loan and both
ends of the starting offset. The second codec sample refused all 40,
including 38 at the fast stage and two at the ABI stage. Text refused
all 40 at the fast stage. Both unchanged copies passed first. No timeouts
were counted. The seed was 1 and the job limit was two.

The duplicate-hash test changed the shared test file after the text
sample. The text probe ran successfully before and after that addition
and the two native entry sources compared byte for byte. Its SHA-256
is d128d67b7516304270f5e82659eefb398b2aa9d46b1cc9fa2f86e7ac168be82b.
The four input rows in oracle/sweep-inputs.tsv retain the calculation
described above. The new manifest checks the current shared join,
provider files, test code, vectors, scripts and result ledgers. The 640
other results retain their original bytes and compiler pins. Six of
those changes have equivalence arguments in mutation-survivors.tsv.
No timing or hash from an earlier compiler is a fresh measurement.

### Digest measurements at 2d95baad7e

The [paired benchmark](oracle/bench-3214567e.csv) used the same joined
K as the archived suite. All eleven pairs agreed on the accumulated
digest. The median for 10,000 calls on 1,891-byte inputs was 4,261,405 ns
in optimized Rust and 4,581,126 ns in K including the checked ABI, about
7.5% longer. The combined process peaked at 3,164, 3,280, 3,084, 3,208 and
3,208 KiB in five additional runs under GNU time. The machine was shared
and the mutation suite was running. These observations cover the digest
only and cannot establish the cost of replaying a game.

### Unedited clean check at 2d95baad7e

An archive of the crate and its provider sources ran ./check.sh with
empty output and cache directories, RUST_TREE set to the disposable
Exact3 checkout and the lane variables unset. The archive retained all
145 crate file hashes. The committed evidence is the exact output. Its
compiler binary, joined K and vector hashes matched independent local
calculations. The standalone build had identical joined K.

All 1,996 stock rows in 69 families matched. Each of 83 batches passed
on optimized native, native with sanitizers, Pilot and Wasm. All 184
targeted mutations failed their named batches. Each audit edit ran all
83 batches on the native and Pilot arms and failed only test_gr_token_0.
The generated comparison accepted 530,710 of a million save inspections,
114,293 of a million binary reads and 35,376 of a million text reads.
Unhex, unname, pending inputs and frames each ran another million cases.
The pending comparison ran both delivery modes. The example exercised
ten cases, legacy content, growth and start limits, and all Unicode scalars.

Release passed 101 replay and 61 scenario tests. Debug passed 147 and 68.
The two-contact configuration passed 99 library tests. The 232 adapter
call sites include the new page reader. The harness rejected 188 early
returns and 188 stock substitutions. In this run the passing debug suite
and example covered all selected substitutions. The original Rust
sources passed 147 debug cases and regenerated the stock example inputs.
The separate controls rejected four bypasses, two changed comparisons
and three changed text answers. The check also caught the literal
discarded comparison. The 16 reviewed sources matched their hashes.

The inventory reproduced 34 distinct rows in 775 ledgers, including
the 14 fully replayed test files. The trace covered 140 of 142 cases.
The remaining two exercise a bare Sim and a private Rust predicate.
The eight partial rows and five untouched rows keep their reductions
in repro/. No status was raised for the new codec storage.

The offline npm wrapper exceeded its time budget twice at 60.07 and
61.72 seconds. Each command passed separately on both runs. With the
new sources tracked, all seven budget categories and 22 caps tests
passed, issue format passed and ref-check reported 2,475 references
in 337 documents across 74,413 files with no errors or unchecked items.
