# Session evidence

The first slice harvests the exact stateful component and the delta
sequence from tests/state.rs. The other input is apps/hello. The oracle
boots the real Rust session on both paths and compares launch errors,
raw clock bits and presence of mounted state. It exercises negative
and nonfinite deltas, the exact clock limit, 50 seeded increments and
parent slot generation reuse. The K owner stores its own clock and
attachment map. Its linear search differs in cost from the Rust map.
The input needs_session remains admission's responsibility. The K
selection bit gates that decision. A full graph mount is outstanding.

The first 183 operations across 19 traces passed the three arms. Nine
initial source mutations were refused. There is no integrated session
claim. The Rust executable and fixture extraction only collect vectors.

## Ordered effects

The second replay compares all 462 operations from 19 traces, including
real Session::open_modal, close_modal, push_log, restore_commands and
drain_command_overloads calls. The input includes a NUL, non-ASCII text
and several rows wider than one return message. Returning the actual row
words makes separate comparisons of length, contents, order and negative
zero possible. The private twentieth test forces partial allocation
failure on insert and drain, checks both preimages and retries. All
20 passed on all arms. Lean approved 127 sites and retained 93 checks.
All 21 manual source changes failed replay.

K prepends a single row by moving the contents after reserving enough
space. A drain holds the previous result alongside the next until it
can replace the result and compact the kept queue. This costs more
temporary memory than transferring a Rust Vec. Rust still owns arbitrary
Value payloads, arbitrary callback predicates, action hooks and turn
publication. Matching by name and arity and byte storage run in K.
The geometry vectors cover the two usage keys without a live hook.

## Sampled clock

A routed session from tests/routes.rs compares accepted, invalid,
backwards, missing and refused timestamps. A failed set_route must leave
the old time visible, including to the next call. The oracle now supplies
484 operations and 20 traces. With the allocation test, 21/21 passed,
24/24 source mutations failed and Lean retained 93 checks after certifying
133. Sampling owns its tentative value across two messages. The adapter
passes the outcome of the unported graph turn back to K.

## Modal benchmark design

Measure 100,000 opens and closes across 53 UTF-8 dialog ids, including
reopens and misses. Compare each arm's close results and final ordered
UTF-8 rows with a rolling checksum. Allocate and initialize both owners
before the timed interval. Include per-operation allocation and the
final readback in the interval. Extract the unchanged Rust modal methods
from the pin into a minimal mounted receiver. The omitted graph and core
are outside this benchmark. K uses the generated native owner through
its message ABI. Compile both at optimization level 3. Drop a warmup
pair, alternate first arm and record nine pairs, median paired ratio
and whole-process peak RSS. This comparison cannot establish parity for
a complete session.

## Root transactions and modal turns

The session owner now stores pending direct values, committed roots,
private candidates and last-write program counters. The numeric action
subset decodes the plan bytes with ce_instruction and CE_WIDTH from the
vendored core-eval wire module. The join selects that routine and its
constants without modifying them. K owns the dispatch loop for the
supported root-number operations. The full evaluator, argument types,
derived graph, hooks, core turn, reservations, account work, route
checks and style installation remain outside this slice.

The first synthetic contract failed compilation with
`analyze-read-after-assign` because it read a after assigning a.
The working contract copies a into b before assigning a. The test
combines it with a pending host value. Direct writes survive a failed
finite check and a refused core turn. The successful retry must fold
the last write for each slot. Crossing from negative zero to positive
zero changes raw bits while leaving the report of changed values empty.
The oracle checks the public last_write_pc values after each invocation.

tests/routes.rs supplies the routed plan for modal tests. A repeated
request can return true twice. The split writer removes unprojected
groups in apply_column_styles, so the previous pair is zero on that
fixture. A private case tests the equal nonzero pair and the actual
packed output. Constraints::from_points initially had no matching K helper in
the vendored core. The four-line cp_session_length conversion was
the local stand-in. It widened f32, added half a grid unit and rejected
nonpositive or overflowing dimensions before narrowing.

[baseline.json](baseline.json) records the nine pairs. Every digest
was 1181512714897096723. The median paired K/Rust ratio was 2.20.
Both peak RSS medians were 3840 KiB. Elapsed time ranged from roughly
24 to 82 ms in Rust and 57 to 118 ms in K on the busy shared host.
The ratio includes message dispatch, UTF-8 validation and repacking.
The process measurements include the input vector and runtime and
cannot resolve differences in queue allocation. Keep shipping Rust.

The 573 operations in 23 traces and three private tests passed on all
three arms (26/26). Lean certified 311 sites with 144 residual checks.
The 61 launch and bounds vectors passed in Node on wasm32 with 355
certified sites and no residual checks. All 40 source mutations were
refused. The first two private cases force
reservation failure, check retry and probe invalid action or bounds
requests. A further protocol test checks failed launch, missing
capacity, empty clock loan, invalid UTF-8 and nested sampling. No
claim for the other graph or renderer cases follows from these tests.

The additional `kmutate` pass sampled four changes in each of eight
files. Run from the crate root with `kmutate session/clock.lsrk --root . --max 4 --run 'cd session && python3 -B oracle/replay.py'`
and repeat for the other files. The empty clock loan and the loop
truncating a partially created root table initially survived. The private
tests now take a zero-length mutable loan and force failure after one
slot in a 48-byte arena, then retry with one slot. All eight mutations
of the two affected files were refused on rerun. The final 32 results
are in oracle/faults.tsv.

## Retained storage and command effects

The third adapted run failed
`the_first_revision_holds_what_its_rows_use` at phases.rs:158. The
one-row cost was 156,072 bytes with a 155,000 limit. A rerun of both
phase binaries with one thread and --show-output measured 149,600
bytes on stock and reproduced 156,072 in the overlay. At 10,000 rows
the figures were 81,677,684 and 81,684,156. Each added row cost 8,153
in both cases. The difference was constant across sizes.

The generated native size function reserved 6,496 bytes for a single
slot with six arenas. The previous five-arena slot reserved 5,424.
Three ordered partitions now occupy one word arena. The separate drain
arena still preserves an earlier result across a partial allocation
failure. The size function now requests 4,368 bytes. The adapter
does not change the Rust counting allocator. It materializes the
borrowed modal slice from complete K rows after each show or close,
including command effects. The data group still filters carried ids.
The host still owns the Rust graph, all nonnumeric payloads and the
unported journal and command installation paths.

The new trace inserts a journal line and edits modal order while commands
are queued. After each drain it compares every journal line and modal
as well as kept and drained commands. Insertion near the beginning of
the arena can move later rows. The modal-only benchmark does not
measure that cost. The updated nine pairs matched checksums, median
K/Rust 2.20 and median peak RSS 3,840 KiB for each. The earlier run is
in baseline.before-compact.json.

The four-arena run compared 724 operations in 23 traces plus three
private tests. All 26 passed on three arms. Verification certified 308
sites with 152 residual checks. The portable projection retained its 61
matching operations in Node with 355 certified sites and no residuals.
All 43 mutations failed replay, including each partition boundary.

After correcting the four-argument install signature, the compact
owner passed the unmodified cost phases test binary, 4 passed and 1
ignored, using --test-threads=1 --show-output. The one-row cost was
154,008 bytes. The 10,000-row cost was 81,682,092 bytes. The slope
remained 8,153 bytes per additional row. This leaves 992 bytes of
headroom on the development build and 4,408 bytes over stock at one
row. The Rust counting allocator only sees Rust allocations, including
the generated owner slot. The figures do not measure every K allocation.

## Numeric action expressions

The one-operand reader could assign a literal or copy one slot. Use
the upstream core-eval frame, instruction lowering, operand stack,
local table, branch and expression operations. The vendor projection
in oracle/source.py selects whole declarations. No arithmetic opcode
is reimplemented in the session. Limit the scratch arrays to 256
instructions. The two 256-word partitions store operand and local
offsets. The evaluator can only jump forward and the numeric subset
adds at most nine bytes to the value heap per instruction.

The Rust compiler refused my first fixture with analyze-read-after-assign.
The revised component binds the intended old value before assigning.
It exercises both branches of two ternaries, nesting, division by both
signs of zero, remainder, overflow, nonfinite input and successful retry.
The actual Rust answers distinguish the two phases of rejection.
An invalid parameter retains the previous write sites. A nonfinite
store records every site reached in the failed action while keeping
both committed values. The first implementation stopped at a nonfinite
store. The revised loop defers that rejection until Return.

The stateful replay now has 761 operations in 24 traces plus four
private checks. One private call refuses a short output and retries
with exactly enough room for two ordered writes to the same slot.
The output is a borrowed projection and only valid on success.

The 761-operation build passed 28/28 with 467 certified and 398
residual sites. The 61 portable operations passed with 357 certified
and zero residual. All 51 seeded operations were refused by replay.
In the first attempt the write-site mutant still used the old local
`next` and failed to compile with LSR0102. Replacing the byte position
with the lowered instruction index frame.next made the fault compile
and fail at run time. The native projection forwards the ordered
slot, value and site triples back to the real graph for settlement.

The next trace harvests the original component from
tests/expressions.rs, division_is_ieee_and_a_non_finite_quotient_refuses_the_turn.
It decodes the plan after encoding, submits both actions, then repeats
the refusal and retry. The unmodified session supplies the derive
result or the named failure and both slots after each call. The K
owner runs the action on committed data and the derive on proposed
data. It publishes only after both pass.
The bridge still uses the real Rust graph to schedule derives and propagate text. This trace gives
no credit for the whole Rust test file.

### Adapted action harvest

At the public boundary the Rust projection borrows a dense numeric root
snapshot. If the graph has any local or non-numeric root, a hook, more
than 256 slots or more than 512 parameters and declared writes together,
the original path remains. The projection also returns control to Rust
when K rejects the subset, including unsupported opcodes. No such
fallback earns replacement credit. In the diagnostic run the bridge
reported 17 K evaluations and 30 stores, including refused turns.
All 775 operations matched the unmodified Rust harvest byte for byte.
The SHA-256 was c437e5ff826b7e81758efde615a1fdad2755d1cf3d1a198357e770226fa98b7f.
The additional unmodified expressions integration suite passed 4/4.

The 29/29 three-arm replay covered 25 public traces and four private
checks. Lean certified 474 sites and retained 411. The existing core
loop handles graph dependencies and mounted text in the overlay.

### Checking invalid frames

A four-change sample on each of actions, dispatch and settlement
found two missing checks in replay. Dropping the single-result guard
on a derive and allowing a load of slot roots.len both survived.
The new private trace checks the empty and two-value stacks, wrong
type, invalid operands and illegal operations in a derive. It verifies
that the roots retain their previous contents. The 30 tests passed
on all arms with 492 certified and 413 residual sites. Both new manual
mutations failed the new case, 29/30. All twelve sampled changes
were refused on rerun. The session sample now contains 32 refusals.

## A journal set per commit

Session::write_slots with an empty write batch exercises the original
once function and publication guard. The trace keeps a modal and a
command queued while committing lines. It includes a refused turn,
a retry, empty strings, embedded zeros, UTF-8, repetition within and
across turns, and the same two FNV collisions as the index. The test
compares every retained line and both neighboring queues. The 902
operations in 26 traces and six private cases passed 32/32. Lean
certified 546 of 990 sites and retained 444 checks. The unmodified
turn with zero credit returned ResourceExhausted and added no lines.

K uses open addressing on a temporary index table. It compares
length and bytes on every collision. The chosen row indices are
appended separately, so a nearly full table can slow probing without
changing the output order. At most one u32 bucket and one selected
index per input line are live, before arena capacity rounding. The
owner reserves the entire batch before shifting either neighboring
queue. An undersized arena rejected a two-line batch and then accepted
a duplicate batch whose one distinct line exactly filled the arena.
The projection uses the same selection code. Its adapter copies the
input bytes and indices, moves the selected original strings and
leaves reservation and publication to the existing graph. This adds
temporary allocation at the boundary. The earlier modal timing does
not measure journal work.

Each of eight journal mutations failed at runtime in the three-arm
test. These changed collision equality, source order, per-line UTF-8,
the final byte end, output capacity, credit, the modal boundary and
reservation failure. Four outstanding derive mutants, the single-value
guard and the first out-of-range slot mutant also failed on this build.

## Geometry frames

An action with a string parameter reads frame(id), and a second action
reads measure("box"). Each stores the six record fields in root slots
which the unmodified session then exposes by name. We replace the map
five times, varying the prefix length while a journal line, modal and
command remain queued. The 50 queries include the empty id, a prefix
pair, multibyte and multiword ids, changing coordinates and removals.
The oracle reports 11 hits and 39 unavailable records. The public
trace matched on three arms with 33/33 tests. Two additional private
tests bring this to 35/35 over 991 operations and eight private cases,
with 625 of 1,114 sites certified. The native release owner built.

The private geometry test checks strict ordering, malformed offsets,
UTF-8 cuts, trap priority and capacity refusal. It also checks raw
payloads independently of Rust floating arithmetic. K stores a sorted
offset array and packed keys in the shared word arena. Compared with
the old BTreeMap, this avoids a retained allocation per key. A rebuild
can move unrelated queue words. The adapter still copies the incoming
map once. No timing or memory parity claim for these operations.

The journal sample rejected four changes and the dispatch sample
rejected four. One queue change survived. Forcing the condition
offset < width to true went undetected because the oracle reads only
valid chunks. The new private test reads at the end and beyond it,
requiring an unchanged destination and the original frame width.

Removing UTF-8 validation from frame replacement first passed 35/35.
The pair of invalid spans also sorted in descending byte order, so
the ordering check still refused the input. A lone 0xff byte in a
single-key snapshot isolates the UTF-8 check.

Two of the four sampled frame mutations survived. Calling the gap
helper on equal sizes is equivalent because a zero-width gap succeeds
without reading or changing the arena. The other removed the u32
capacity guard. A private test now exercises its calculation directly
at the maximum and one word beyond it, both with and without a suffix.
This avoids allocating a 32 GiB fixture.

## Caller-supplied command predicates

The callback is an arbitrary FnMut. The oracle compares every name
and arity with the original queue, including two identical overloads
and one UTF-8 id spanning two words. One pass depends on invocation
order. Other passes select none, a single overload, every remaining
row and an empty queue. The original methods supply both sequences
and all payloads after each call. The replay compares an unrelated
journal and modal as well. A private test rejects a missing answer
and a non-boolean answer, exhausts the drain buffer halfway through
a batch, verifies both old lengths and retries successfully.

The 28 public traces contain 1,059 operations. They and nine private
tests passed 37/37 on all arms. Lean certified 668 of 1,173 sites.
The release owner built. The callback projection for mounted commands
uses the same K partition routine as op 29. Rust calls the closure
and moves the opaque payloads according to K's result. The standalone
owner retains rows in K. The callback path uses one position and one
partition index per row plus both drain buffers until publication.
The earlier timing samples do not measure this path.

The first overlay build reported E0425 at state/list/feedback.rs:762.
That caller also deduplicates a journal. The disposable adapter now
forwards its batch before reserving publication space, propagating
the same allocation failure as settlement. Cargo renders the build
diagnostics on stderr alongside the JSON artifact stream.

The additional sampled fault rows preserve two different revisions.
Journal refused 4/4. The first queue run refused 3/4. The offset
test brought that to 4/4 in the following run. State, owner and
dispatch each refused 4/4. The first geometry run refused 2/4.
The capacity test and equivalent zero-width growth are described above.

The corrected mounted adapter replayed 1,059/1,059 operations. Its
trace confirmed 17 numeric actions and 30 stores, six nonempty journal
batches, 50 geometry calls including 39 misses, and nine callback
partitions. The Rust expressions suite passed 4/4. The cost phases
suite passed four active tests and ignored one. One row held 153,984
bytes, 10,000 rows held 81,682,068, and the reported slope was 8,153.

## Sparse host facts

A mounted graph can receive a number, boolean or other Value from
set_slots_direct before its next settlement. The graph still needs
the Value borrow and the input order. The existing root arena now
supports sparse ids and stable opaque loan indices in that mode.
The table is cleared only at publication. In a separate session the
dense numeric root operations still use that arena for candidate
storage. No additional owner arena is needed.

The new Rust trace writes a negative zero and a boolean before
replacing two numbers, including a duplicate in the second call.
It reads after every batch, exhausts the outcome budget, reads
again and finally overwrites all three during successful settlement.
A private case fills a one-element arena, replaces at full capacity,
rejects an oversized slot and protects the dense table against a clear.
At compiler 2f0700f0 the 29 traces and ten private tests passed 39/39
on all arms. There were 1,081 operations and 704/1,216 certified sites.
The sparse trace used the existing pinned Rust artifacts. A fresh
Cargo harvest and a mounted adapter replay remain separate checks.

## Root name inspection

The reference decodes the plan from the division fixture and calls
slot_by_name and derive_by_name. The harness resolves each returned
borrow to a declaration id by pointer identity. It exercises both
hits and misses, including case, prefix, non-ASCII, empty and embedded
zero queries. The private test checks a shadowing component name, two
identical root names, invalid UTF-8 before and after the match, bad
flags, decreasing or incomplete ends and an unmounted lookup.

K compares the borrowed byte spans and returns the first matching
root declaration. The adapter still owns the graph borrow and builds
a temporary table per lookup. A future stable plan loan could remove
those copies. The 30 traces and 11 private tests passed 41/41 on the
three arms, with 1,098 operations and 734/1,252 certified sites.
The release session owner built. The new name path still needs its
mounted overlay comparison.

## Timer inspection

The session standalone build selects the clock group's initial slot,
gate and interval declarations from its manifest source. The full
graph already supplies those functions. The lead owns the projection
of armed finite timers in declaration order. The clock group owns
timer scheduling. The Rust adapter still lowers code and retains the
published timer slots and keys.

A six-timer mount exercises an interval, one-shot, gated, slower,
frame and repeated interval at 1,024.5 ms. The two plans vary the
initial boolean gate. The original armed_timers result supplies exact
indices and deadline bits. Each snapshot is read from the beginning,
the second page, the end and beyond the end. Private snapshots cover
both infinities, NaN, negative zero, a disabled timer with a finite
deadline, bad tags, odd input length, a missing session and a full
seven-row output loan. The adapter can project the full snapshot in
one pass. Op 34 only previews unkeyed initial rows with gate answers.
It does not publish to the graph.

The stock Cargo harvest produced 1,108 operations. The 32 traces
and 12 private tests passed 44/44 on all arms. The first fixed-page
version certified 804/1,341 sites. Adding the full output loan and
private test raised this to 812/1,352. The release owner built.
Mounted replay of this slice remains separate.

## Inherited change time

The mounted two-plan probe matched all 1,108 Rust operations, including
316 name lookups, five active timers on the first plan and six on the
second. The next stock trace opens and closes one numeric-keyed timer
six times. A 0 ms change timer uses the inherited arrival time, even
for negative zero, a later time or infinity. The armed view excludes
infinity. Clearing the time reverts to the session clock.

The first verification reported LSR0106 because the op 34 call still
had three arguments after adding the numeric-key flag. The corrected
dispatcher passed 45/45, then 46/46 with a private test of the read
path, malformed flags, key bits, unmounted writes and odd inputs.
Lean certified 843/1,387 sites. The release owner built.

The adapter now routes reads, writes and restores of the inherited
change time through the same mounted handle. It matched 1,127/1,127
stock operations. All fourteen timer snapshots went through K.

## Last action write positions

The Rust oracle decodes the stores in straight-line mixed boolean and
numeric actions with exact_core_eval::instruction. The first action
writes the same slot twice at offsets 9 and 30. The second writes
another slot. An invalid action id leaves the previous sites intact.
The final clear removes them. Dense numeric reads also check op 41.

The 34 traces cover 1,174 calls. The initial result was 47/47. With a
private compaction, maximum-bit and independent-clear test, the result
was 48/48 on all arms and 892/1,448 sites certified. The release
owner built. The sparse row shares the dense candidate field for a
host position. The new presence bit fits beside the two existing
flags without changing the one-row allocation test.

## Committed effects

The first synthetic alertdialog lacked an action. The Contract compiler
rejected it with lower-alertdialog. Adding the command button matched
the web-fixture dialog. The missing target then produced the actual
Core(Refused(Fault(InvalidPlan))) instead of the initially assumed
Core(InvalidPlan(InvalidPlan)). The harness matches the former exactly.

The observer reads each commit while another session defers the first
read over a missing dialog and a later successful replacement. With
the same two-tab plan the initial reset produces visits 2 and 3 from
an old next counter of 2. A rejected action leaves the previous bit
set until the first read. A new accepted action replaces it. The
initial 49 tests passed. Additional malformed inputs, prefix commands
and retained old visit checks passed 50/50 with Lean approving 926 of
1,495 sites. The release owner built.

## Restored and committed commands

The new trace restores two multi-command batches and an empty batch.
An action then appends close(). The seven rows exercise duplicates,
prefixes, an empty key, a multibyte key and caller predicate order.
The oracle matches the original positions by the distinct full rows.
Both retained and drained sequences are compared after each step.

My first negative test used take(1) on an editable slice and got
LSR0105 and LSR1003. A one-word writable array models the actual
short output. The 36 traces and 16 private checks then passed 52/52,
including malformed UTF-8 splits and refused growth before publication.
Lean approved 972/1,557 sites and the release owner built. The first
adapter patch looked for the original showModal condition after the
modal overlay had already replaced it. Matching the install loop
header alone restored the unique marker.

## Committed journal storage and borrowed views

The earlier adapter moved the K-selected lines into a Rust vector.
Now the owner keeps the committed bytes. The preparation step lends
lengths for all surviving lines, reserves the whole batch and drops
the reservation back to the original length. Reads still see the
previous journal. Installation sends the lines in order before touching
the modal and command partitions. An append invalidates the borrowed
view. The next read copies the K projection once and subsequent borrows
reuse it. The caller still owns temporary uncommitted strings.

The output loan for the one-word size call has its own fixed array.
Taking a prefix of a mutable slice returned a shared slice and caused
LSR0105 and LSR1003. See the lead's friction notes. A four-word arena
exercises rollback on a partial reservation and the succeeding retry.
The long, repeated, empty and multibyte log lines also exercise offsets
that cut through a line. All 53 checks passed over 1,421 operations and
17 private tests with 1,002/1,598 Lean approvals.

The mounted replay matched all 1,421 stock calls. The binding
observed 21 journal snapshots at twelve widths from 0 to 38 words.
The unmodified install_after_commit_allocates_nothing passed 1/1,
including its allocation detector control. Twelve targeted journal
mutations were detected. The new reservation restoration seed was
initially given the existing publication rollback seed's name.
The table now lists both independently.

## Seeing an earlier result while a refresh is pending

I used the eight resources from the single-source delivery test and
checked all four name lookups before and after the first response.
The variants deliver seven, deliver zero and fail. A further six traces
take a result through a second request. They exercise retained values,
negative zero, empty and multibyte text with an embedded NUL, a boolean
and a list. A comparison request from K defers borrowing the stand-in
until it matters. Numeric comparisons use IEEE equality. A private case
separates signed zero and NaN from bitwise equality, checks equal-length
unequal text and refuses a malformed split. The Rust adapter supplies
structural equality for the list. The Rust trace now has 1,648 calls
in 43 traces. Including 18 private tests, all 61 passed on all three
arms, with 1,046/1,667 sites certified.

The mounted adapter matched all 1,648 calls, including the 164 name
queries and 56 visibility decisions. The original single-reader
delivery test also passed with the adapter installed.

## Page tail and failure visibility

The oracle extracts FEED from page_tests.rs. The test mounts both
failure-message readers and a mutation declaration. In seven states
it delivers a first page, requests another page, fails that request,
refreshes the head, fails the refresh and initiates a save. Rust's
snapshot, failure list, resource tail and mutation views supply the
answers. The tail failure appears in the list and stays out of the
head snapshot. The private test covers all 32 input combinations,
no mount and invalid bits. The replay matched 1,774 operations in
44 traces plus 19 private cases, with 1,065 of 1,696 sites certified.

The isolated focused command confirmed 63/63 cases and all 82
portable vectors. All six failure-selection seeds and the seven
visibility seeds were caught. Both journal rollback edits were
detected separately. The first mounted build reported an unexpected
closing delimiter at generated hooks.rs:906. The script had stopped
inside a match arm that contained the same constructor as the result.
It now matches the complete first line of the returned tuple and
its pending field.

## Rescheduling live completions

The probe extracts the original phase-changing contract from
state/timers.rs. Its first timer fires late at 1,950 ms, increments
phase and rekeys the timer. The deadline must remain 2,950 ms after
completion. The other four contracts use a fixed period, a virtual
frame, a one-shot and an inactive gate. Each trace queries completion
at four sample pairs and tries two nonexistent timer indices and
three other kinds of due work. The original book still schedules polls.
The private test covers poll delegation, absent mounts and rejected
metadata. The clocks source supplies the deadline logic, with
base_floor from the unchanged integral helper in snapshot 005.
The 49 traces contain 1,824 calls. Together with 20 private cases
they passed 69/69 with 1,111 of 1,761 sites approved, plus 87 portable
vectors. Including the base integral helper made the old overload
mutation ambiguous. The seed now identifies the original row arity
branch and was caught again.

## Joint timer and session overlay

Use the clocks group's timer adapter before the original Rust test
module. The temporary source points to the session FFI and the session
change-key store. The clocks slot words are authoritative. Completion
sets word 3 and projects the public timer view from those words.
All 1,824 mounted operations matched, including 45 logged decisions,
18 numeric actions and 31 stores. The three original timer tests passed
unchanged. The full clock source raised the trace count to 1,154
approved and 668 residual sites. All 69 traces and private tests passed,
as did all 87 portable vectors.

## Mounted node selection

The stock display-first fixture publishes a static button, a hidden
text role and one press handler. The each and when fixtures expose
four named compact rows. They have authored node ids and visible text
roles but neither an occurrence nor a static site. Asking for a new
generation of each slot gives five additional misses. The first
harvester attempted to index Rows directly and rustc returned E0608.
The pinned API uses get. All fixtures now use that method.

Three new traces and three private checks cover selection, inherited
live text, repeated events, u32 limits and invalid spans. Replay
matched 1,907 operations in 52 traces plus 23 private cases. Lean
approved 1,210 of 1,897 sites. The native harness compared all 50
site queries, 10 role queries and 20 handler queries in order. All
nine new seeds and eight preceding write-site seeds were detected.
The original regions tests passed 34/34 and events passed 3/3.

## Event payload boundaries

The compiler rejected a bare press binding to an action expecting
arguments (analyze-handler-arity). The fixture now binds every argument
to the existing root and varies the plan handler's argument span from
zero to the full length. The handler table is a Vec, so the first
to_mut attempt gave E0599 and direct indexing works. For each of five
parameter counts and each bound prefix, the real Rust session reports
the accepted count through success or ActionError::Arity. The fixture
checks the final string, changed root count and sampled clock, including
restoration to zero after rejection.

Portable admission correctly refused handlers.event.pointerdown.
Selecting AppKit only in exact-core-plan produced E0599 in turns.rs
because CoreSession::remeasure_text is host-specific. The harness
now builds the workspace with exact_host_appkit for that pass. It
keeps 60 portable and 45 pointer deliveries separate. The 105 launches
and deliveries bring the total to 2,117 operations. The 157 traces
and 24 private tests passed all three arms on 9d7587d8. All eight
targeted payload mutations were caught. No admission rule was changed.

## Canonical slots, modal frames and timers

At 9d7587d8 the replay compared 2,217 operations in 161 traces against
the unmodified session. All 187 tests passed on native and wasm32,
including 26 private cases. The native adapter reproduced the complete
harvest, SHA-256 84a5ae5e7f86ea0b499a19f4d412571096baa8b38c26c5254f6cc7733c0a8c5c.
Its 34 header calls and 26 mounted tail calls agree on byte lengths,
work increments and opaque markers. The eight option combinations
cover an empty application, a mounted root, mixed values and routing.
The two additional timer fixtures include an empty modal name, a long
name with embedded NULs, reordered names and five or six armed timers.
Private cases cover short spans and raw NaN payloads. All 12 header
and eight tail mutations were rejected by three-arm replay.

The adapter converts plan values to loaned bytes, then K emits each
slot in order and omits the router. No fixed output size is required.
The replay deliberately takes 56 bytes per page. The native bridge
grows a caller buffer on demand using the returned total. The test
count for the portable projection comes from launch and bounds
operations in vectors.tsv, now 199. The earlier 87 was stale.

## Router and visit map

The router case adds a second tab, a nested launch with a fragment
and optional raw epochs. The adapter passes the validated router and
its text to K and reconstructs the public map by enumerating the
returned ids. K assigns ranks by first appearance. A private case
forces three visits into the same hash bucket, including a repeated
u64::MAX and a page offset of one. All 12 router mutations failed
three-arm replay. Native and wasm32 passed 189/189. The mounted
adapter matched 2,356 operations including 42 route sections with
SHA-256 5fc0c1e1c2ef30af45623523f464bfbf9503c434431b048e4f4876b76831f470.
The unmodified routes and state test binaries passed 5/5 and 2/2.

## Scene preorder

A dedicated owner arena holds the traversal stack. Each reply selects
the next slot and its generation. On a peek, the cursor and stack stay
put. Otherwise K emits the record, charges the visit and replaces the
top with the children in reverse order. A reserve failure leaves the
stack intact. An empty root list resets the stack. The host provides
the requested reader row and site, a text loan and the stored order.
The Rust output provided all depths, site ids and byte records. Three
traces visit 25 rows across nested columns, repeated rows, a flat plan
and a stale generation between two visits to the same root. The
adapter matched 2,395 operations, SHA-256
a2509788c55cbf4cb82ffbd381f37a49b91790b27b4f171c82975671bb39a98d.
All eleven targeted mutations failed. The complete session replay
passed 193/193 on each target.

## Data graph cells

The adapter lends the existing plan Value encoding for resource
and mutation cells. K reads the Bool and Option tags directly and
charges one unit per declaration. Resource tests vary the cached
flag at launch, after success or failure and through refresh.
The cases include page failures, a pending write and an eight-reader
batch spanning several byte pages. The private checks distinguish
absent and empty books and cover a present failure value.
The reference harness records only the graph prefix of a present
book. It leaves the dependency's own storage and ticket encoding
to exact-core-data. All 10 data mutations failed three-arm replay.
The older raw-epoch seed now selects the router expression explicitly
and was also detected again. The overlay matched 2,748 operations,
SHA-256 f94f8a1fb5dd1bd8cdf0acd903a56d8594eb3a8b81547110116c02a74da4f347.

## Component contexts

The reference harness compiles the original private method from
state/hooks.rs over the pinned plan and core. The first attempt
also copied the overlay body and failed with E0609 for the absent
port field. The adapter now exposes the method in the disposable
tree so the test actually calls the K implementation. Eight addresses
come from display-length-nested.contract. Three more addresses are
read both directly and by failure_read_target after a failed resource
request. The latter calls test the actual private dispatch path.
All 14 adapter queries agreed with Rust. Across all 2,764 calls the
harvest hash is 815c423728b607de28d7c01d39dc7e85206c319a64859b26fd2b930250d29cb7.
The K private test adds nested pops, invalid identities, integer
limits and pagination. All nine targeted seeds failed. The first
build needed parentheses around the shifted tag before comparison.

## Failure observer

The harness takes the four page expressions directly from
a_visible_failure_read_must_match_the_failed_end_of_the_feed.
It adds a mutation pending flag, failed flag and optional failure
message. A failed next page, a failed head refresh and a failed
mutation exercise each expression. Only the matching two expressions
observe each failure. The observer retains an earlier hit across
subsequent reads and compares the entire index, including high bits.
The 21 K events matched in order including inputs and outputs. All
nine targeted faults failed replay. The mounted vector stream matched
2,800 stock operations with SHA-256
d637e9c973d6c6d77cb59efb54f6db743d723c669fce74013d3d942db7fbf40f.
The evaluator still supplies the values and the actual sequence
of calls. K decides whether the sequence observes a given target.

## Component argument resolution

In the first two test contracts the compiler retained only one
caller, so the two-level assertion failed with 1 instead of 2.
Adding a second Child use to the wrapper retained both frames at
the Frames tier. The two callers pass either a failed resource's
message or a literal. The observer read the failure only for the
first instance. The adapter matched all four argument id and scope
pairs, and all 2,810 operations matched the stock stream with SHA-256
7ca29b35a1c60647fa35ff48539b11ed5b333b5f32a4797cb4547ddab36186fc.
The private cases add overlapping ranges, absent arguments, truncated
rows and the u32 limit. All eight targeted mutations were caught.
Both native and wasm32 passed 201/201. Rust evaluates the selected
argument expression with the active chain shortened to the K result.

## Failure evaluation limits

I extracted the original derive guard prefix and depth charge into
a test receiver with the pinned plan, current depth and steps left.
Four depths, four budgets and a present or missing declaration
give 32 combinations. At depth 64 the call-depth error precedes
the missing-row error. A missing row in turn precedes the iteration
limit. Successful calls consume a step and the caller restores
only the depth. The mounted adapter agreed with the 14 real
entries through the page, mutation and nested component tests.
All 2,857 operations matched SHA-256
989644c6e14cad40bd6cb9b9484da2ee03844c553d79a8de8be58b01dff538fa.
All six targeted mutations changed results. Native and wasm32
each passed 202/202. The reference receiver tests entry alone.
The overlay still uses Rust to lower and evaluate arbitrary code.

## Visible binding and ancestor paths

The adapter lends the current plan row to op 68 and evaluates
only on request. The reference harness records the node's bindings
and ancestor links and stops at the hit reported by the pinned
query. A separate conditional puts the read on a region subject,
so walking only the bindings misses it. Across all four fixtures
the adapter matched 101 cursor steps, including the TestId skips,
parent ascents and caller-context pops. The two sides produced
2,989 identical operations with SHA-256
f5871857d6bf2bed349680c6061293d6d4f0f2144f9a6cfc3852dfd3f3252196.
All 12 targeted mutations failed. Native and wasm32 passed 204/204.

The first verify reported LSR0102 for cp_session_visit, a name
already used by the router. The new helper is cp_session_failure_visit.
The first adapter build refused an ambiguous replacement because
canvas evaluation also used the same occurrence lookup. The edit
now includes the surrounding slot loop and matches exactly once.

## Canvas evaluation and design replacement

The two design contracts and token changes are from
display_length_guard_keeps_its_choice_when_the_design_changes.
The fixture checks the same panel slot, both heights and the
retained label. The canvas fixture selects one drawer and checks
argument values, empty roots, nested views and repeated roots.
The overlay consumed exactly the 32 expected preorder slots and
matched all 3,031 operations with SHA-256
52f18d7a0afdf0ae4303377851c753ed0d4f67c51906eed1346ffd52a2af4f79.
Both targets passed 208/208. All five targeted mutations failed.

The mounted suites passed routes 5/5, state 2/2 and regions 34/34.
The original page failure and display design tests passed one each.
The cost phases passed four and ignored one, holding 154,936 bytes
for one row and 81,683,020 bytes for 10,000 rows.

## Sharing traversal storage

The original 154,936 byte result left 64 bytes under the one-row
limit. I replaced the dedicated attachment arena with an even prefix
of the walk arena. Insertion reserves both words before moving a
suspended stack. Removal fills from the last pair and then slides the
stack down. A targeted test edits two generations of one slot in
the middle of a walk and tries to pop again at the boundary.

The first test used stale site bits and passed 208/209. Clearing
the site fixed the original check. One of twelve mutations still
survived because the prior scene output left a nonzero peek word.
Resetting that word before the final scene request caught the
remaining mutation at 208/209. The original source passed 209/209
before that last test correction. The mounted adapter reproduced
all 3,031 operations and passed routes 5/5, state 2/2, regions
34/34, the page test and the design test. Four cost phases passed
and one was ignored. At one row the reading fell to 153,318 bytes
and at 10,000 rows to 81,681,964 bytes.

## Action parameter validation

The provider's value checker uses expression tags and the Rust
boundary uses plan value tags. The first implementation translates
Unit, None, List and Record inside a value loan. It keeps payload
bytes intact, including NaNs and embedded NUL. The checker sees
all children before it returns a nonfinite error. The type error
takes precedence for a wrong child later in a record or list.

The first harness failed E0277 on the missing Debug implementation
for ValueError. The first K replay failed LSR0105 when take returned
a read-only view. The diagnostic now displays the actual ActionError
and the replay lends a writable prefix with take_mut.

The fixture asks Rust for 42 answers, including the same 21 values
with and without capture rules. For the 21 direct calls it checks
the public error variants and names. The mounted adapter checked
221 arguments and matched 3,074 operations with SHA-256
bc5d982f3b513eec9eb26c067b552ff34a5cd316c67a372f88c6a3fca2b9c444.
The eight targeted mutations were caught. The mounted routes, state,
regions, original page and design cases passed 5, 2, 34, 1 and 1.
Four cost phases passed, one ignored, with 153,880 bytes at one
row and 81,681,964 at 10,000 rows.

The seeded comparison ran one million typed loans through the
native ABI. Both sides accepted 607,544, returned the type error
for 364,351 and reported nonfinite numbers for 28,105. All 62,500
corruptions were refused. These include empty and truncated loans,
a trailing byte cycling through all 256 values and malformed UTF-8.
The comparison covers 2^26 minus one, exactly 2^26 and 2^26 plus
one bytes of text and the last case again as a compiler capture.
The 176 traces and 36 private tests passed on native and wasm32.

## Surface arguments

The pinned Boolean literal requires the evaluator. Disabling the
stateful selection on that contract returned evaluator.unlinked.
The number and string version booted without state. It exposed no
sites or declarations on any of its three slots, so the first
assertion expecting two surfaces got zero. The test now compares
all three missing sites and the empty answer. A second contract
uses all three literal types with state enabled. It compares two
surfaces, their argument names and values, and exercises the
stateless literal reader directly on the same bytes. This does
not establish a mounted stateless argument evaluation.

One million native drawer comparisons selected 129,391 surfaces.
The original Rust Scan::literal and the bytecode group agreed on
750,167 literals and 249,833 expressions. The seven targeted
mutations all changed replay outcomes. Both targets passed 215/215
on 3,116 operations. The initial Rust overlay failed E0599 when
asking MountedState for is_some. Borrow its option through as_ref.

## Changes to window pages and terminal sources

The mounted run matched 60 page requests and 24 source decisions
in 3,206 operations with SHA-256
01dcf940a367286ceab593e5b365125b090bb519b73586813bcd1a5de1bd8eda.
It also confirmed 38 preorder steps, 26 surface requests and 194
site reads after the canvas adapter correction. No static surface
literal ran in that overlay. The original cases passed routes 5/5,
state 2/2, regions 34/34, page 1/1 and design 1/1. The cost phases
passed four and ignored one, with 153,318 bytes at one row and
81,681,964 at 10,000 rows.

Of one million generated changes to page bits, 316,832 required a
refresh. Of one million generated terminal filters, 265,002 selected
the resource. Rust and K agreed throughout. All six window and four
terminal mutations changed replay outcomes. The first page in the
private continuation test omits an unrelated source, fills all eight
output positions and leaves one matching source to fetch on resume.
Both targets passed 223/223 and the scalar subset passed 221 cases.

## Candidate writes, derives and replies

Native and wasm32 passed 225/225, with 3,270 operations, trace SHA-256
719fed633ff42d2b7abb4eaa43dab627aa51672906449bd504bc1f6b336434a7.
For each of one million generated values, the harness compared all
three K decisions with Rust. It compared 329,883 row visits as well.
All eight targeted changes to the status or visit logic were detected.

The mounted run recorded 458 write checks with nine errors, 12 derive
checks with two errors and 22 reply checks with four errors. Four
refusals on the same live ticket left it usable for the valid reply.
An earlier write to another slot stayed invisible on all four
refusals. The unchanged capability misuse, nonfinite division and
10,000-row list matching tests each passed. The mounted adapter
retains Rust storage for the actual values and the capability book.

## Repeated writes and router admission

The mounted comparison matched 3,301 operations, SHA-256
f3e46ee43d155bfb95fa35f24f7f4d2b660c1910ce49613508e124b2747f85e0.
It observed 476 candidate writes and checked all 248 batches,
including 12 with a router write. The original slot reads in six
explicit batches confirmed the winning values, including an empty
batch. A second comparison used BTreeMap with seed da7a55c014f0.
All 1,000,004 orders matched, with 625,410 router hits. The largest
batch contained 10,000 submissions. Both targets passed 227 cases.
All five mutations were detected, including narrowing the accepted
router range by one. Rust still moves the winning Value loans and
stages them through the graph and component contexts.

## Spending tickets and ordering guard writes

All 233 cases passed natively and under wasm32, covering 3,450
operations with SHA-256
240cc04b081907567b1aefc2e7498e5efaa2e5f6744532f1fc58147b22cec3f9.
The harvest copies the pinned settlement branches for disposition
and guards, with a small receiver recording stage order. It covers
12 combinations of ticket and verdict inputs, 72 dependency checks
and 64 guard decisions. A separate mounted fixture exercises a
guard on a derived Boolean and a derive reading the router itself.
The Rust fixture checked active route names across four actions.

## Action callbacks and Boolean slots

The trace takes the callback guards from the pinned Image methods.
The adapter supplies the scope facts and loans the declared slots.
All 256 combinations of callback, flags and declaration and 25
pairs of demand tags matched. With seed da7a55c014f1, one million
callback checks and one million demand batches also matched. These
merged 2,795,084 duplicate requests. Six actions wrote three scalar
values each while leaving a string slot untouched. The oracle checks
both the resulting values and the original instruction positions.
The first fixture read a slot after assigning it, triggering
analyze-read-after-assign. Putting the numeric assignment first made
the original program legal. K rejected the name out with LSR0002.
I renamed that buffer answers. See BLOCKERS.md for the replay loop.

All 238 cases passed on native and wasm32. The mounted adapter
matched 3,738 operations with SHA-256
710357003f8a2089e1dbdcd85a787754ae44121a34f0e1122f970cebb2080c65.
It observed 368 store, two send, 11 command and ten demand checks,
ten demand batches, 20 mixed actions with 36 stores, 258 folds,
13 router positions, 27 ticket results, five dependency checks and
four guard decisions. All 16 new mutations were detected.

## Reading through Image

The stock probe compiles the original slot and derive bodies against
a graph and a data book that record reads. The first test receiver
used an owned set for changes. That failed E0308 and E0599. The
receiver now supplies the original borrowed map shape and verifies
that an owner read bypasses the graph. The 32 source combinations
and 96 derive combinations check source selection, refusal, forward
wait and projection requests. Native and wasm32 passed 240 cases.
The 3,866 mounted operations matched the stock stream with SHA-256
5bbcd8696b9dd6fab26a58c94a7a88836126d513d29f28c73c22b3153b9dadaa.
Those mounted plans exercised 310 graph reads and 42 derives without
wait or projection. The other branches have isolated evidence.
Eleven targeted edits and all eight sampled gate and intent faults
were caught. The first intents sampling run exhausted shared storage
during copy. The recorded samples use the successful fresh run.

## Live time context

For op 85, 240 comparisons against Rust PartialEq include NaN, signed
zero, unequal lengths, Unicode and a slash at the boundary between two
strings. A cache key that concatenates those strings loses information.
A countdown mounted in a real session observed five requests and two
changes, at 1,000 ms and 2,000 ms. The first overlay build failed E0433
because turns.rs needs super::port. With that fix the mounted run
matched all 4,107 operations, SHA-256
3803f9bf9e9ddb7c91855a16310987b53c0818a68f0daf05df546d6fd193ad51.
The 9d7587d8 replay passed 242 cases per target and all eight targeted
faults were refused. The next vendor refresh widened evaluator frame
positions. The adapter now passes a u64 position and the return
instruction retains its original width.

## Root settings

The store fixture keeps every assertion from settings_tests.rs.
The harness reads back the three load requests and one save from
the store and records their slot ids as the oracle. The adapter sent
five declarations, two written ids and an empty batch, selecting
[0, 2, 3] and [0]. The boot value had to reach a dependent initializer
while the wrong type and oversized list fell back to defaults. A
failed write produced no further save. A second fixture covers 514
attached and detached flag combinations, including the largest id.

A local variable in the integration checker overwrote the expected
site list. The checker reported "site lookup calls differ from Rust"
even though both site logs matched. Separating the two lists fixed
the check. The fresh overlay matched 4,623 operations, SHA-256
f9ec47dc9b2ee82bcefc3ad8037226fbf244136bd04a0c32d3c61821ec0258a3,
and passed the original settings unit test. The native and wasm32
suites both passed 246/246. All seven targeted edits were caught.

## Viewport geometry

The harness lifts the sample-building block in mount.rs and the
width expression in boot.rs. The existing core_point_value and
cd_viewport functions are taken from the unchanged providers. An
early build failed LSR0102 because cp_session_width already reads a
queue header. I named the pixel conversion cp_session_split_pixels.
The first scratch overlay looked for the test workspace under the
stock target, failing its directory assertion. The corrected overlay
observed 179 initial viewport calls. The viewport-pointer fixture
sent two point changes and two full samples. In order they returned
0, 1, 1 and 0. The comparison matched 5,103 operations with SHA-256
cb74ac969a9ea347050a973342b9fe6e55402d6ef90caada1b293548a81f9b0d.

The two K targets passed 258/258. The 480 direct comparisons cover
signed extrema, f32 rounding, separate point and environment values,
a fold, the accessibility threshold and NaN. All 1,000,000 seeded
projections and resizes matched including 740,404 changes. The test
checks saved samples on change and untouched storage on equality.

## Graph sizing and initializer order

The harness extracts the two capacity expressions, paginated cell
count, schedule and join selection directly from pinned mount.rs.
The test varies the selection bits independently and includes wide
totals that exceed a u32. It covers 512 graph projections plus 96
initializer combinations. The adapter now uses the same K shape and
finite checks at boot as it uses during candidate settlement.

The 5,711-operation stock and overlay streams matched with SHA-256
2519cd1e3bb8b1cc93f9143a797bec57861cb3714cae01844b0a39a18cd4ed39.
I checked 170 graph projections and 374 initializer choices in the
mounted logs. Both K targets passed 268 cases. The new ownership
branch duplicated the read-source mutation's original line. The
read mutation now anchors on the following refusal as well.

## Boot dependency propagation

The mounted session now obtains a stable partition from gate.lsrk.
The unchanged evaluator decoder stops at the first unreadable
instruction. A derive is deferred on a router or hold read, a read
of a deferred derive or a dependency on an unguarded resource.
The guard set uses binary search. The host still evaluates each
vertex and enforces the guard at the returned boundary.

A separate Rust projection uses the original depends_post_guard.
The 362 cases include opcode 50, truncated bodies and chains of
three derives. Of one million generated programs, 967,339 had work
on both sides and 3,479,678 vertices were deferred. The mounted
fixture ran one derive on each side and matched all 6,073 operations.

## Split dimensions

The shared core provider now includes core_env_units. It accepts a
binary32 word and converts to the unsigned grid. The session still
enforces the positive signed range for both members of the constraint.
I removed cp_session_length. The full graph, the session assembly and
the import probe all take the two definitions from the unchanged
geometry/env.lsrk. The generator compares both acceptance and the
packed value with Constraints::from_points. Its inputs include signed
zeros, adjacent words at the upper boundary, arbitrary float bits
and half-grid cases. All one million pairs matched with 612,035
refusals on seed da7a55c014f4.

## Whole-list allocation regression

On a supplied append and prepend of a million numbers, the original
work bound is 98,304 bytes. Serializing the input parameter and the
candidate write independently added 67,108,848 allocated bytes to
each edit. Both already had the right node, key and entry counts.
The input had been constructed outside the measured turn.

The adapter now projects at most 256 numeric words to the stack.
The K cursor retains the first refusal and visits through that
element. Capture still permits nonfinite numbers. K checks the type
and maximum against the full length before looking at a page.
Encountering any nonnumber in a list restarts the independent
canonical K check so that a later shape error can outrank an earlier
nonfinite number. Arbitrary nested or mixed values still need the
full byte loan. There is no general memory bound for that path.

The unchanged Rust test passed in a fresh mounted process. Append
used 47,140 bytes with 521 entry visits. Prepend used 67,392 bytes
with 517. The two refused concatenations used 580 bytes each.
A complete million-key replacement used 716,140,419 bytes.
The initial generated check incorrectly expected the canonical
fallback even when a scalar declaration had already rejected the
outer list. It failed at the assertion on number_pages(...).is_none().
The check now verifies the immediate refusal and zero visits for
that declaration. Both list declarations must still restart and
match the canonical refusal, including reply visits.

## Resource stand-ins

The earlier tag 3 host equality result has been retired. Op 92
borrows both Value encodings on demand. The evaluator's ce_equal
takes the two validated buffers after the same tag conversion used
by the parameter checker. It distinguishes incomparable structures
from unequal values. Both cases expose the pending result. The
private tests reject truncated fields, an invalid Boolean and an
incomplete option. All 196 pairs of a fourteen-value table use the
original PartialEq, including nested NaNs and signed zeros.

## Windowed parents

Op 93 uses the product selection before asking for a parent.
The harness reads the original contract from landed_tests.rs,
flips its literal for a negative control and borrows the actual
keys and code. Stock compiles the original private predicates.
The overlay calls the mounted predicate through a test entry.
Each positive binding needs a property key and Boolean literal.
The bytecode group supplies cp_literal and lists supplies
cp_lists_enabled. The K helper uses a fixed local node and binding
table and a slice of original code for each candidate.

All 289 cases passed natively and on wasm32, spanning 6,275 operations
and 52 private tests. Lean certified 2,973 of 4,352 trace sites.
On seeds da7a55c014f5 through da7a55c014f7 each million comparisons
matched. The number lists included 7,753 multi-page inputs and 1,943
mixed lists. There were 512,999 equal pairs and 95,707 selected parents.

## Marked action snapshots

Op 94 walks the sparse pending arena. A write site can precede
the direct write of a different slot. The position in the Rust
loan therefore comes from the pending candidate, independently of
the arena cursor. The private test creates that ordering, checks
the two bounds policies and rejects invalid flags and cursors.

The original ActionHook interface receives all ten slot values.
The fixture stages the roots in reverse order, overwrites slot
nine and rejects the first invocation. The second sees the same
two chunks. After commit the third sees no pending overrides and
reads the committed values. The test checks all three callbacks.
Rust still owns Value cloning, hook invocation and publication.

## Framed component actions

The adapter packs three frame tables once per invocation. K borrows
them using plan_rows_lent and the original typed row readers.
The first lookup checks for a placeholder before asking the host
for a caller. The second selects the next action and identifies the
argument range to prepend. K counts mismatched frames against the
same limit. The enclosing Context, argument evaluation and collection
of values remain in Rust. Repacking tables and allocating a temporary
table directory per lookup are costs of the present projection.

The original core-link card fixture selected beta. A variant binds
a prefix and selected bound:beta. The generator on seed da7a55c014f8
matched 799,319 concrete actions, 17,125 caller requests, 54,091
skipped frames, 24,210 bindings, 31,607 depth failures and 73,648
unknown actions. The private test covers the second property and
truncated table spans. The numeric pack_tail seed now names the
key expression because the plan wire reader has the same shift.

Native and wasm32 passed all 294 tests, 240 traces with 6,319
operations and 54 private tests. Lean certified 3,115 of 4,526 sites.

## Written root projection

The mounted adapter walks the sorted changes from the graph.
K decides the authored cutoff before the adapter fetches the old
value. List lengths can settle the comparison without borrowing
contents. Equal-sized lists lend runs of up to 256 number pairs
on the stack and use the canonical reader for other items.
An inner aggregate can still need a variable-size byte buffer.
The projection uses f64 equality. A change to the sign of zero
propagates through graph readers without a journal entry.

The write_slots probe starts with three authored roots and a
private double. It submits six batches in reverse order and checks
the order returned by the stock session. The first replay failed
with "pinned session vectors changed" because diagnostic boundaries
went to the combined stdout and stderr stream. Only the mounted
trace now prints these boundaries. The original TSV is unchanged.

The native and wasm32 retry passed all 296 cases over 6,338
operations and 55 private tests. Lean certified 3,153 of 4,566 sites.
The generator on seed da7a55c014f9 found 207,508 changed slots,
223,756 equal values and 568,736 private cells. The old-value
closure asserts that the index is authored on every call.

The first mounted assertion expected the private derive to be
immediately after the three authored slots and raised "missing
zero-sign change or private cell". The trace instead identified
slot 5. delivered::mutations adds a landing entry to a dynamic
session, and mount reserves two cells per mutation before adding
the derive source. The check now requires that exact cell on all
four turns that change the bit pattern of count.

## Window commands and redirects

The original validation loop runs before settlement. Dropping
commands early could turn a refusal into a successful commit.
The mounted adapter asks K about each command twice, once for
validation and once after guard evaluation. K calls the upstream
core-route and location code on the same plan projection. The
adapter reads the result and stores a Value in the command list.
The projection and byte arena are still allocated by Rust.

The direct fixtures cover 124 selector observations, 22 URLs and an
action that emits /i/7. Canonicalization uses the actual route plan
including redirects and query types. The larger route image has a
separate test path with explicit lengths. The initial checker counted
only local tests and stopped after a successful 301/301 native run.
It now counts the imported test_loc_policy separately. The retry passed
301/301 native and wasm32. Seed da7a55c014fa produced a million
selectors and a million URLs. Of 375,520 accepted inputs, 178,896
changed spelling, including 122,464 redirects.

## Reply order

The resource and member loops in settlement consume the same
failure list. A live answer comes last within its class. Only
live, non-paginated resources may use the retained list decoder.
K now builds the callback order and uses the upstream plan page
reader. The adapter supplies the selected loan and calls the
existing data, delivery and question callbacks. They still own
the resource payloads and ticket state.

The stock oracle extracts the two target filters and page test
from settlement.rs. It replaces payloads with source positions.
The 1,024 observations cover all four-position permutations with
and without a live tail or pagination. Seed da7a55c014fb compared
a million batches with varying table sizes, strides and empty
inputs. The resulting callbacks included 4,009,160 ordinary
failures, 250,802 live deliveries, 536,558 pages and 1,601,197
members. The mounted check also requires the three live replies
and three pages in the original resource scenarios.

## Preparing effects

The saved pane predicate can inspect every saved style and read
the live layout. A test receiver counts this query separately from
the final decision. In particular a split skips the query and asks
for styles even without a staged router. With no splits, no demands
and no staged router, Rust asks about overwrites even if the saved
maps are empty. K preserves this order.

The 104 exhaustive cases come from the original expressions. The
seed da7a55c014fc generator compares a million combinations for
each predicate, including counts beyond 32 bits. It found 250,558
timer requests, 374,867 book preparations, 125,093 overwrite
queries, 828,164 style requests and 874,337 effect batches. The
mounted check maps each call back to the original truth table.
Rust still prepares the selected payloads and applies the styles.

## Pending bindings

The graph writes wakeups to a BTreeSet supplied by the caller.
The original settlement drains the lowest id and can stage writes
which reinsert it. A deferred id may also appear before the guard
runs again. Two bits per id distinguish the current and deferred
memberships. A single min-heap sorts by pass followed by id. Clearing
the bit on removal permits another wake. Switching passes changes
the active tag without rebuilding the heap. This also coalesces
repeat deferrals as the original set extension does.

The owner borrows the suffix of its walk arena. A one-word header
identifies the domain. The first nonempty batch reserves the bitmap
and all space for that batch before changing any bits. Closing pops
through the header and leaves anchors and any suspended walk in
place. The Rust drop guard also closes the set on early return.
The small fixed-capacity case exercises refusal before a retry.

With seed da7a55c014fd the 8,192 generated turns sampled domains
of 1 to 1,024 bindings and variable loans up to 12 indices. Alternate
turns closed while work could still be pending. All 3,179,046 calls
matched, including 215,079 deferrals and 552,358 duplicate offers.

## Region change selection

Candidate keys arrive in ascending order. K merges the clock source
once and returns the valid prefix. The rows and window APIs still
require an ordered Rust set. Without retained rows, the adapter uses
a bounded range loan for the plain reader intersection. Every
unsuccessful nonempty page advances past at least the starting key.
Window preparation can consume all local writes. The second probe
therefore uses the resulting outer state.

Seed da7a55c014fe matched a million Rust set and scheduling trials.
There were 117,898 intersections on 1,731,507 pages and 3,787 ticks
already in the candidate. The outer decision skipped 441,230,
tried retained rows 139,400 times and chose a whole render 419,370
times. The generator tests page widths from one to 32. The 422
fixed cases include maximum keys and all 256 combinations of
selection, data, reads, writes, windows, pages and questions.

## Value actions

A scalar projection cannot distinguish two strings or select a
record field. The second projection asks for operands in execution
order. It can therefore skip unreachable reads, including large
lists in unused branches. Requests carry both the source and PC.
The K side reruns the prefix on each reply. This can take quadratic
work in the number of reads. The adapter bounds the count and
keeps one immutable input snapshot across retries. The evaluator's
heap holds 2,310 bytes including its initial six. K converts tags
in and out of the vendored evaluator representation and reuses
its lowering, comparisons, branch handling and construction logic.

The stock property publication fixture supplies the original 8 and
64 row source variants. The harness also exercises literal, argument
and root reads, multiple stores, embedded zero bytes and Unicode.
The separate seed da7a55c014ff comparison invokes exact_core_eval::run
for one million bodies across eight shapes. It checked all store
destinations, PCs and 10,374,421 canonical output bytes. Half a
million cases used a parameter and a committed root together.

## Active action

The previous native adapter stored the current action in a Rust
Cell and passed it back with every store. The session owner now
holds the id plus one in a u64. This leaves zero available for
inactive scope without sacrificing the largest action id. Both
successful and failed evaluation paths close before returning.
A store outside the action does not change retained positions.
The private test covers the all-ones site and checks its presence
bit independently of the payload.

Seed da7a55c01500 compared one million calls with a current id
and a reverse scan over the Rust write vector. There were 83,474
begins, 83,474 ends, 333,435 lookups, 207,910 attributed writes
and 208,320 ignored writes. The other operations clear sites.

## Pending writes in submission order

The sparse table stores both source positions and pending writes.
A store site can exist before a host write to the same slot. A
linear sweep in table order could change the first validation
error. Op 117 instead scatters rows into their stable loan positions.
A first pass checks capacity. The native public view still holds
a Value per pending slot for borrowed reads. It stores no slot ids.
K returns primitive values for settlement. The adapter supplies the
remaining shared values by index and appends the action writes.

The private case puts a site before the first direct submission
and exercises a NaN payload, a short loan and invalid kinds. The
new stock turn checks signed zero, a string, bool, unit and none,
publication refusal and replacement. The 1,000,000 call comparison
with seed da7a55c01501 included 41,793 clears, 98,827 replacements,
317,819 new submissions and 291,406 reads with 2,217,522 values.

## Constructing records

The record opcode carries a plan type id. The evaluator provider's
collection routine takes a field count. Op 112 now requests that
count on the executed path and checks the corresponding key before
consuming it. The reply consumes no bytes from the value stream.
The action can build a record, read another value and then build
a parent. A mismatched key or width above u32 fails as malformed.
Insufficient stack depth leaves the adapter on the generic path.

The projected Rust case copies a field from the committed model
and then builds a new nested model. Five inputs include empty,
embedded zero and multibyte text. Seed da7a55c01502 compared
1,000,000 bodies with exact_core_eval::run, 1,500,000 constructors
and 20,383,789 canonical bytes. The earlier eight-shape sample
still emitted 10,374,421 bytes across a million bodies.

## Owned values

The PlanValue reader, writer and release path come from the plan
provider. The first projection cut two functions at internal blank
lines, causing LSR0105. The selector now preserves interior blanks.
PlanBytes and PlanRange already enter the join through frame readers.
Two more session arenas store the reference counts and value cells.
Sparse roots retain the plan words. A new root is decoded privately.
If the root table refuses it, the temporary handle is released. On
replacement the old handle is released after the new root is live.
A repeated 15-byte string exercises both generation and slot reuse.

Seed da7a55c01503 checked one million changes and the corresponding
reads, with 41,786 clears, 51,663 refused imports, 520,080 overwrites,
386,471 insertions, 48,604 reads needing more than nine data words
and 23,949,600 canonical bytes. The view still carries exceptional
loans and supplies borrowed references to the public reader.

## Identity of action results

The direct parameter assignment in the original 100-row replacement
case fits the canonical heap. Decoding the bytes again creates
different records even when their contents match. The mounted list
then considers too many keys. Each input now has an offset in the
evaluator heap. Report its request number when an unchanged input
is stored. Two distinct parameters with identical list bytes are
stored in reverse order in the private test. The million-case value
and record comparisons also check the source position.

## Command storage and execution

A token per command left the host queue responsible for every
payload. The same plan pool that holds pending writes can now keep
each finite, bounded argument list alive. The queue retains its own
references even if a pending write to the same slot is replaced.
A failed enqueue releases its private batch. A drain moves the
selected references to a second queue, whose contents stay live
until the host confirms delivery. The host can read just names and
arities for a predicate. Its borrowed view expires on the next edit.

Seed da7a55c01504 compared one million steps with a Rust vector.
It prepended 636,278 commands and appended 638,316. Full, named
and predicate drains selected 735,071, 170,283 and 369,239 commands.
The reference read the complete queue after each step and checked
107,035 exceptional loan numbers. Malformed batches, an exhausted
arena, truncated headers and a saturated loan counter are separate
private cases.

The action interpreter uses the same lowerer as the evaluator.
On a command it checks the string id, collects the specified suffix
of the value stack and emits the ordered arguments as a list. A
store and a command may occur in either order. The adapter waits
for the whole batch to decode before publishing either kind of
effect. The settlement code can still refuse a dialog or a URL.
Seed da7a55c01505 ran one million bodies through Exact3 and K.
Both issued two million commands with two million arguments and
26,465,565 bytes. Five mounted fixtures exercise empty arguments,
a write followed by a command, and two commands in succession.

## Publishing dialog commands

Op 120 now applies modal changes in the same commit that appends the
command list. The Rust adapter no longer dispatches on the two names.
It creates a borrowed modal view on demand, including for reload.
This preserves empty, embedded-zero and multibyte ids. The host gives
the first argument separately only when an exceptional loan omits
the list and its first argument is text.

The updated da7a55c01504 sequence compares one million operations
including the modal count and a random position after each operation.
It prepended 632,557 commands and appended 631,320. The three drain
modes selected 785,803, 83,837 and 394,223 rows. The comparison also
checked 86,926 exceptional loans. The mounted trace exercises show,
close, duplicate show, restoration without re-execution and batches
with multiple commands.

## Sharing the delivery buffer

Each native arena reserves 1,024 inline bytes plus its descriptor.
Six arenas exceeded the one-row cost limit. The current owner has
five. Delivery borrows the front of the traversal arena. A drain
appends new words beyond the suspended work, so refusal can erase
just those words. Three reversals move the accepted delivery to
the front without another allocation. The old delivery can then be
discarded. A private test interleaves a drain and its acknowledgment
with a parent attachment, a suspended preorder and a pending agenda.
The command and modal caches use boxed slices only when borrowed.

## Pending value references

A first borrow asks op 31 for the active kind, bits and position.
A pooled result uses op 119 for its bytes. The view is invalidated
at that position on overwrite. The mounted check compared all nine
pooled first borrows separately from the three reads for publication.
The two million-step pending comparisons also check the kind and
hidden pool handle on every hit. No pool index escapes in the reply.
