# Origin study

## Baseline

The workload is 1,048,576 updates of the dark preference from a deterministic
1,024-bit stream. Compare elapsed ns for the entire loop on one thread,
alternating order with one warmup pair and seven retained pairs. Count actual
transitions. The Rust executable includes the unedited method on an isolated
host field, compiled with rustc -O. The K arm uses release static bindings.
This measures the call boundary as well as a compare and a store. Neither
method allocates. The reported peak RSS belongs to the joint process.

First run of `./check.sh bench` on Linux x86-64 gave 512001 transitions
per arm every time. Combined high water was 11520 KiB. These raw ns are
too noisy for a speed claim. In six pairs the K path took longer.

| Rust | K |
|---:|---:|
|1278609|3272393|
|1267132|2299642|
|2901476|2375056|
|1268584|5272294|
|1229165|2150028|
|1225850|2270398|
|1205279|2211069|

## Clock

The invalid and ended cases differ in whether they append a turn. A cutoff
of zero is legal. The data owner executes a batch, and may give back a halted
result with the same due time. K retains the first refusal and stops a
non-progressing refusal. The public trace measures final time and verdict.
Private replay also supplies stopped batches that the small fixture never
produces. Session advance and the bounded firing implementation belong to
core-plan and data respectively. This group only requests those operations.

## Hooks

Use a request code to consume the write, then the fallback only on a
refusal. Window collection precedes the journal. Window application follows
it. A second delivery of the same ticket must bypass both callback and
delivery. The original cases pass using this bridge. The independent small
trace uses the same three fixture sources and adds a closed write, an
empty fallback and duplicate delivery. It compares outcomes at the method
boundary. Core-plan still performs action evaluation, sealing, caching and
the typed slot transaction. These are external calls, not K implementations
in this group.

## Reload

Core-plan supplies typed TerminalCarry, live tickets, boot initializers and
CarryReport. The transfer never edits the live engine. K selects live
extraction or empty carry, a new sibling, the first URL, a fresh sibling
for a removed route, and the publication point after projection. A separate
loan holds the failed shell across retry. The Rust bridge materializes
these typed loans and error text. Stock Rust on the grid plan carried
one mutated slot. A routed /detail plan reloaded into that grid reset its
URL. The same replacement from a closed engine had no reset. These cases
do not force allocation failure or a refusal by the second shell.
The private K replay supplies those operation errors. The portable text
validator comes unchanged from base snapshot 007.

## Companion

The reader lends a projection for one extraction. K decides bitwise opacity
change, negative tab index, handler and accessibility flags, scroll bottom,
and host-number order. In-place heap sort uses the original item position
as a tie breaker, so the last repeated key wins. The typed Rust boundary
still owns the strings, scene rows and map returned to the caller.
The stock virtualized list contains row-1 and a scrollable node. A grid
change to z-index alone emits nothing. Toggling dim emits a revision
with updated paint opacity. Admission of the constrained absolute child
is tested by core-link directly, without calling this engine.

A seeded jump from empty delta to extraction skipped the freeze operation.
All 11 tests initially passed that change. Checking the intermediate
request fixed this hole and the same mutation now fails. Comparing a
final revision alone did not constrain this side effect. A first compile
also rejected two property loans with E0515. Keeping the carried columns
alive through the lookup removed both errors. No test changed in Rust.

## Inspection and access

Use the engine group's ring and the lead's journal suffix and shell records.
Use plan/types.lsrk and plan/semantics/sources.lsrk unchanged for host source
classification. There is no separate origin copy of session evaluation.
The K geometry pass indexes parent keys and propagates absolute frames and
scroll offsets in reader order. The bridge still reads styles and names,
materializes rows, and returns a typed map. Event filtering and ticket
visit reset operate on borrowed data. Single-field descriptor reads are
interface glue and carry no independent ownership claim.

A first combined check stopped at `AssertionError: if prior==3: return 4`.
The engine queue had the same line as the revision selector. Matching the
next transition as well makes the seeded fault unique. The rerun rejected
all 22 explicit substitutions. Each must produce a failing test.

## First pass join, generators and rerun

The first whole graph failed with
`ValueError: PLAN_HAPTIC_KINDS declared in data/support/haptic.lsrk and origin/vendor/plan/sources.lsrk`.
The aggregate now takes just the declarations of the host predicate and
its prerequisites. The standalone compilation still takes the unchanged
vendor file. The before and after production and test inputs to the
standalone compiler are byte identical.

The generated input stream compares URL class and ASCII keyword handling
including malformed bytes. An additional name stream interleaves runner
and account names with arbitrary bytes, declaration presence, module and
fetch status, and equal or unequal action candidates. The control uses
the original plan source predicate from the pinned Rust file. This tests
individual predicates in isolation. It says nothing about the lifetime
of a loaded plan or the contents of a real action result.

The final appearance run on 3214567e49a7 gave 512001 changes for every
pair and peak process RSS 10752 KiB.

| Rust ns | K ns |
|---:|---:|
|3482499|2561687|
|1287473|2497901|
|1222636|8709708|
|3921329|2356478|
|1202596|6041882|
|3458814|2664571|
|1256056|5621161|

After the selection, the lead's combined.assemble over the complete
manifest produced 189 inputs and 34,644 lines. Laser check reported
zero diagnostics. This is a compilation check. The lead has not installed
the group bridge in the aggregate Rust test runner. The standalone
archive built twice, including with RUST_TREE pointing at a missing path.
The archives compared byte for byte.

## First pass faults and boundaries

The three-arm driver rejected 22 specific mutations. Separate kmutate
runs on compiler 3214567e49a7 tried 40 faults per production file. The
five archived tables contain 199 refusals, one equivalent survivor and
no timeouts. In terminal_companion.lsrk line 180 the heap keys on the two
sides of the comparison have different low words until after sorting.
The archived tables include the changed source and elapsed seconds.

The native dialog and typography configuration compiled against the
generated bindings. Rust warned that the revision change flag is only
mutated on non-native builds, and that development's manifest field is
unused. This is a compilation result only. It does not exercise native
observation capture or presentation. The default capture has no live
terminal tickets, no forced heap exhaustion and no real sealed payload
comparison in K. A K test supplies synthetic refusal and retry results.
The original Rust account test also checks the actual session payload.

## First pass integrated results

The adapted development library passed 94 cases with four ignored. All
six cases from the assigned paths passed, including the direct admission
case. The 19 additional engine targets passed 159 with two ignored.
The exact-engine-origin suite passed 177 with two ignored. Running the
contract target separately produced the same E0063 on both sides, as
quoted in REPORT.md. No fixture was patched.

The driver first checked 14 early returns against the captured trace.
I extended this to 30 and ran the complete enlarged negative control on
the same installed sources. Each one either changed a trace or failed
a fixture assertion. The source bytes matched after restoration. The
five-entry text run and native configuration were also checked separately
and their results included in evidence.json. Both the K library source
and the joined test input were compared byte for byte with the original
run. The driver now includes these checks in one invocation.

The 30 controls cover methods observable in the small trace. The other
27 public methods initially lacked a dedicated runtime bypass check. In particular
the host callbacks, native observations and getters returning opaque
references need fuller coverage from the integrated providers. These
counts measure the observed behavior and do not establish complete
replacement of the Rust methods.

## Second pass with updates 6 and 7

Before edits the full check on 3214567e49a7 reproduced the committed
evidence byte for byte, including the E0063 in both copies. The compiler
was already at that revision for the previous evidence. The larger
origin_hooks.rs row came first.

The Rust reader exposes node_at in slot rank order. That lets K use a
binary search on the low word and a generation check on the whole key.
K now builds the traversal stack and visited set in two local arenas.
The selected image and scroll predicates are private named operations.
The public API receives only the completed host-number prefix. A separate
test with unsorted, stale and cyclic edges checks the failure paths
that a valid reader should never expose. The queue scan now borrows
at most QUEUE_BOUND event rows and one target resolution from the engine.

The first traversal check gave LSR0107 on as_mut_slice of Arena[u64].
An intermediate edit also selected the wrong stack push and reported
LSR0102 on visited. Direct pushes and pops removed the word-slice loan.
The new queue test initially used take on a record slice and got LSR0107.
An unmatched target now exercises a full miss. The Rust probe also
checks an empty queue before posting a text event.

The first mounted sweep stalled on a comparison change from `lo<hi`
to `lo<=hi` while searching for a stale edge. I stopped my stalled Node
process and discarded the sweep. The first lookup in the new test now
also checks the position beyond the last key. The same mutation then
reads past the end immediately. Only the independent rerun counts.

## Terminal catalogue

The companion bridge used to assemble a Rust TerminalNodeMeta for every
candidate and retain an Option of each node until sorting. K now receives
typed rows and nine text ranges per input. It sorts by number and input
position, keeps the last row, selects TestId or the role name, removes an
empty href and packs the eight retained fields into the caller's buffer.
It binary searches the prior revision's typed rows by host number. Rust
converts the completed prefix to the API's BTreeMap and String results.
K also emits the literal command names and scheme arguments.

The first catalogue sweep accepted two changes. Ignoring absence on line
43 passed when every absent span happened to be zero. Rejecting an empty
span at the end on line 46 also passed. The added cases use an absent
span with an unusable payload and an empty present span at the exact end.
A Rust compile gave E0599, no method named push found for a tuple. The
style tuple shadowed the text field vector. Giving the tuple a distinct
name resolved that issue.

## Reload transaction

The two candidate slots now follow a single K record. The K transition
selects which slot to fill or open, which URL to use and whether the
winning report needs a route reset. The old engine stays read only.
Successful publication closes the state machine. Rust holds the plan
and session provider returns and drops unpublished candidates. The
public URL and projection errors and the source-refresh prefix are
written in K after a whole-buffer capacity check. The Debug rendering
of ActionFault and exact_location::Refusal remains Rust work.

## Second pass validation

The updated check validates the single named laser test entry, each test
status, the total and the process return code. Its 27 tests include five
generated batches of 65 captured cases. The separate boundary file holds
11 lines from the real engine and is compared byte for byte. The native
observation case exercises both the refusal of text and successful queue
transfer. The positive, uninstrumented engine and the instrumented build
use the same source fixtures. The 57 substitutions in the latter select
one original method body at a time. The probe checks for the missing
successful K return on that thread. It distinguishes the image and scroll
uses of the same preorder function. In this disposable probe call_turns
names its concrete iterator type to allow the stock call_turn_heads to
return it. The additional 30 early returns are checked against the trace
and fixture assertions separately.

The text generator feeds nine entry points on one million iterations.
The original plan predicate supplies source classification. Catalogue
ordering is compared with BTreeMap insertion, including repeated numbers.
Rust string formatting and standard UTF-8 recognition provide text and
error controls. The dedicated numerical stream tests clock and timer
branches, child positions, scroll offsets, dimensions, opacity and
content bottom. These are native binding checks with Rust expressions.
They are separate from the comparison with the unmodified engine. The
generator does not construct a million entire engines.

I also tried checking every NaN bit in the numeric stream. The first
strict mismatch at index 892837 was the child's x coordinate. The only
other mismatch at 928242 was its y coordinate.

| Index | K bits | Rust bits |
|---:|---|---|
| 892837 | 7ffe73c16a7b4003 | fffefa17022abd88 |
| 928242 | fffcb969e72748a5 | 7ff8000000000000 |

Both coordinate additions produced NaNs on both sides. R4 compares
arithmetic NaNs by class because the choice of operand payload is not
portable. No finite result, signed zero or infinity differed. Raw u32
opacity payloads agreed bit for bit. The supplemental strict experiment
is outside the passing R4 comparison.

### Mutation audit

I regenerated the tables for inspection, mounted, catalog,
terminal_companion and staging. The direct cases and source of access,
origin_hooks and terminal_reload did not change. Their archived runs
also used 3214567e49a7. All 320 recorded source snippets match the
current files. There were 319 refusals, one equivalent survivor and
zero timeouts in the retained runs. On the first completed mounted run
a false-to-true change on a stack push refusal survived. A capacity
guard and an oversized frontier case now exercise refusal directly.
The first staging sweep accepted an unconditional write to target.
The test now checks the candidate index immediately after the first
construction request. The remaining survivor computes URL equality
in extra phases. Only a successful phase 4 ever inspects that result.
The initial 199/200 result above belongs to the preceding implementation.

### Build and measurement

The production source, static archive and Wasm module matched byte for
byte with RUST_TREE pointing at an absent path. A direct diff of the
generated Rust binding differed only in the build command comment with
the absolute scratch path. Both targets have 261 Lean approvals and
146 residual checks. The group assembly at 03cc742837 with the 13
required groups produced 195 inputs and 33,889 lines and passed laser
check with zero diagnostics. The whole manifest stopped at the duplicate
CeProjection recorded in BLOCKERS.md. The combined Rust transforms
were checked for the shell operations on scratch source only.

The new paired appearance run on 3214567e49a7 gave 512001 changes for
each arm of all seven pairs. Peak combined RSS was 10752 KiB for
1048576 updates. The K median was 2507424 ns and Rust took 1280593 ns.
This measures the FFI call on a single preference bit.

| Rust ns | K ns |
|---:|---:|
|1291779|2506082|
|1281034|2515227|
|1279791|2512012|
|1285110|2510399|
|1279731|2502197|
|1280593|2507424|
|1279100|2499071|

## Whole check after the ownership changes

The generated stream included 472736 invalid UTF-8 inputs. The updated
check rejected all 31 targeted changes, 57 Rust substitutions and 30
wrong returns. It matched the stock captures and ran all six cases
from the assigned paths. The library, 19 integration targets and
exact-engine-origin passed 94, 159 and 177 tests respectively, with
eight ignored in total. Both native observation tests passed and the
native configuration compiled. The separate contract target still
failed to compile with the same missing clipboard field in both copies.
The overall result remains false at verified rung 2. See REPORT.md for
the diagnostic and evidence.json for commands and per-stage results.

## Shared interfaces at aa4e82d684

The lead now installs the origin adapter after the engine shell and
resolves the old private CeProjection name collision in the assembler.
For origin_hooks.rs the standalone bridge used to build a descriptor
on each access. It now stores the actual CeEngine initialized by
ce_shell_new. Opening, failed projection, retirement and detachment all
change the same shell. The public accessors read that field.

The retained handle column uses CeTurnStore and the data owner's
constant-time append operation. The API lends the payload at a one-based
position in the retained vector. K chooses the index and checks the
append watermark. On release a K arena holds the live handles for
ce_turn_discard. Only after the release buffer fits does K rebase the
remaining handles and return the exact prefix to drop. The engine's
public suffix and newest-turn borrows use this table. The API object
still contains real Turn values, including arrival and diagnostic data.

An initial concurrent capture changed the first scene generation from
14 to 15 because the extra turn test constructed another engine. Running
the two cases serially kept the unmodified stock trace exact. The new
test appends 512 deliveries with generated forget positions and checks
the actual retained indices at four starts after each round. It runs
on both copies. The first access sweep found duplicate capacity and
overflow guards, an unused identity lookup and an early-exit change.
The new append reports distinct capacity and index exhaustion statuses.
A malformed handle probe checks the integrity of the borrowed suffix.

The companion now receives CeEngine directly. It selects a live reader
and determines which queues may drain before the adapter borrows them.
The window is independent of the open session. The K bit mask for
HOST_COMMANDS follows engine/core-plan/src/links.rs bit 22. Tests cover a
missing window and view, an unopened engine, a live engine and a detached
session. The bridge still converts the selected window and session
payloads. It also still needs the provider's paint and scene rows.

For terminal_reload.rs the only DataPath operation on the open path
is indirect. Recording Cause::Open collects work_events. The K caller
uses the shared CeEngineServices selector at operation 11 to choose
the real callback or an empty work set. Only this call needs the
selection, so the service descriptor borrows the current generation
and shell grants for the duration of the request. The terminal launch
transition itself now updates the shared shell. It publishes only
after projection and initial writes. A separate path exchanges the
pending retirement grant after projection failure. The Rust bridge
retains the actual layout queue and the typed candidate engines.

An additional unmodified Rust fixture instantiates CoreEngine<false>,
checks failed URL admission, opens and reloads a terminal plan and
inspects the empty work sets on both Open turns. Retiring the original
must leave the sibling open. The existing fixtures exercise data-enabled
reload, route fallback and the closed-engine path.

### Shared build and timing

The full 253-input graph at aa4e82d684 now passes laser check with
40,889 lines and zero diagnostics. The engine, state and origin
installers also ran in that order on disposable sources. The resulting
engine has one work selection site and only one installation of the
reload grant path. This was a source integration check. The runtime
results here use the origin installer on the stock engine.

Both standalone release targets now have 299 Lean approvals out of
481 sites. A build with RUST_TREE pointing to an absent path matched
the production K source, static archive and Wasm module byte for byte.
The generated Rust binding differs only in the build command path.
The strict arithmetic probe again found the two NaN payload differences
documented above and no additional differences.

The paired preference benchmark gave 512001 changes on each arm for
1048576 updates with combined peak RSS 10752 KiB. Median times were
1168925 ns in Rust and 5508700 ns with K. The host was loaded
and the benchmark measures a single method.

| Rust ns | K ns |
|---:|---:|
|4081877|2512091|
|4010000|5566837|
|1168925|5502059|
|1010567|5508700|
|937647|5544303|
|1116086|5578234|
|3956419|2321155|

### Mutation results with shared interfaces

The access sweep subsequently accepted a strict-to-inclusive comparison
at the two-turn boundary. The added test starts with two turns close to
u64::MAX and verifies that one turn is dropped and the newest retained.
The final access and terminal_companion sweeps refused all 40 each.
The terminal_reload sweep refused 39. Its survivor changes the same
argument of ce_request_data from true to false. The shared code reads
that argument for operation 2 only. The caller requests operation 11
for every product. The recorded rerun verifies this survivor against
mutation-survivors.tsv. Five unchanged files retain the prior results
on 3214567e49a7. Overall 318 of 320 were refused with no timeout. The
older staging survivor also remains equivalent. All 320 recorded source
lines match the current text. The 38 separately targeted changes each
produced a failing K test.

### Whole check after adoption

The live bridge matched the 65 captured inputs and 11 boundary lines
and passed the new turn and no-data tests. The native observation ran
on both copies. All 57 stock substitutions and 30 wrong returns failed
the controls. Thirteen additional successful binding returns were
required across the fixtures. The 94 library, 159 integration and 177
dependent cases passed with eight ignored overall. The two contract
builds failed with the same E0063 as before. No row gained a rung.

## Audit follow-up on 3214567e49a7

The review exercised stale keys the engine fixtures did not construct.
On the old archive a stale root over empty rows yielded a high-word
capacity refusal. The other new stale and repeated-visit cases failed on
all three K arms. The stack now budgets roots plus edges. Active rows
hold the parent index and one plus the pending stack size on entry.
Dropping below that watermark clears the link before the next sibling.
This permits a second visit while terminating a cycle. The sorted loose
slot search still compares the full generation for a hit. Scratch scales
with mounted rows and the pending frontier. Output growth retries the
walk when a shared subtree emits more results than mounted rows.

I compared the release ABI with a literal Rust stack walk on 20,000
generated acyclic graphs with stale generations and repeated edges.
Both scroll and image orders matched, including 16,731 outputs larger
than the mounted row count. The largest had 1,300 entries. This is a
supplemental algorithm comparison. After the ordinary check run it
from the origin directory.

```sh
export TMPDIR="$CARGO_TARGET_DIR/ce-origin"
rustc --edition=2021 -O repro/traversal.rs -L "$TMPDIR/abi" -lstatic=origin -o "$TMPDIR/traversal"
"$TMPDIR/traversal"
```

The geometry index now needs two u32 fields in each borrowed row.
Inserting at the bucket head after writing the row preserves last-write
precedence even if the row is its own bucket. A child computes its
parent's scroll adjustment on read. This removes two growable arenas
and may repeat a subtraction for siblings. The observed one-million
case comparison checks frame arithmetic with NaNs by class, and all
other values by bits. The extra fixture presses a button whose handler
measures a published view and enqueues setScheme. It reaches both
previously unobserved Rust-to-K calls.

K still decides label selection on every UTF-8 window. The host retains
the input strings until the final window and joins the returned pieces
into the API map. Forced small loans exercise exact boundaries, a scalar
straddling a window, the role-name fallback and an empty href. Repeating
the catalogue pass sorts the same rows again for extremely large inputs.
This is a remaining cost. The first test of a zero-length fixed row array
and the indexed field update are recorded in BLOCKERS.md.

The production graph assembled 253 inputs and 40,895 lines and passed
laser check with zero diagnostics. The standalone release builds have
306 approvals and 187 residual checks on each target. In a separate
local clone with RUST_TREE pointing to an absent directory, the joined
source, native archive and Wasm module were byte-identical to the
ordinary build. The clone used copies because the scratch device does
not support hard links from the checkout.

### Appearance benchmark

Each paired sample used 1,048,576 updates and observed 512,001 changes.
Peak combined RSS was 9,984 KiB. Median times were 1,419,391 ns in Rust
and 2,784,260 ns through the K ABI. This single-method measurement
does not establish parity for the integrated engine.

| Rust ns | K ns |
|---:|---:|
|1419391|2580874|
|1324007|2979463|
|1330127|2584961|
|1487693|2535937|
|1310427|2870950|
|1475845|2784260|
|4113916|2995577|

### Audit rerun results

The final run matched 66 capture rows and 11 boundary lines. Each of
34 K tests passed on native, sanitized native, Pilot and Wasm. Of a
million generated inputs per text entry, 472,736 had invalid UTF-8.
The numerical comparison ran one million cases. A separate optimized
Rust probe of the four signed-zero input pairs to ce_origin_advance
also agreed on this x86-64 host.

All 40 targeted changes failed a named focused test, including M10
in test_ce_origin_replay_0 and M08 in test_ce_origin_keys. The four
new per-file sweeps refused 158 of 160 changes with no timeouts. The
first mounted run flagged the equal-slot comparison. Both sides miss
because the slot is unique and the generation already differed.
The other equivalent change toggled the argument ignored by work_events.
The four historical sweeps remain labeled separately. See the input
manifests and AUDIT-RESPONSE.md.

In the regular and native test builds the 57 stock substitutions failed
on their missing hits and 30 wrong returns failed independently. The
proof checks 23 secondary calls and the 13 shared calls. The three
additional substitutions described in the review all failed.

The development library passed 94 cases, other engine tests passed 159
and exact-engine-origin passed 177. Eight were ignored in total. The
native development build passed. Both contract targets failed with the
original E0063. With the repository-generated external fixture, both
passed the same 78 cases with matching fixture and roster hashes. The
original fixture was restored and compared byte for byte. The result
remains rung 2. The three minimal provider examples reproduced their
diagnostics on the current compiler.
