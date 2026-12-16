# Data group observations

Measure 100,000 ordered subscription commits across eight resources.
Alternate Rust first and K first over nine pairs, retaining nanoseconds,
checking each result and the final total. Include K reserve checks and both
ABI crossings. The reference links the pinned source with a successful
session double. Compare table bytes separately from process memory.
The Rust inline size excludes tree nodes. No shipping parity inference.

The first slice exercises retry after refusal, interleaved tickets, overflow,
retirement and disabled data. The harness controls the session responses.
The audited dense layout had a memory debt. At resource index
3,000,000 it required 48,000,016 bytes in 6,000,002 words. Rust held
11 map entries. The intermediate sparse scan removed that dependence
on the highest index but made a sequence of first insertions quadratic.

K now looks up a page by group (resource shifted right by five). Each
page stores its group and one child for each possible value of the next
group bit, starting with the low bit. All keys below a child share the
bits followed from the root. A different group must differ in at least
one of 59 positions. This bounds the search by 59 edges, one terminal
call and one commit completion. Page zero is the root. Other pages
always have a nonzero index, so a zero link can denote absence. K
reserves before a new publication and links the spare page only after
the session accepts it. The host can keep unused Vec capacity.

The 11-entry rerun used 1,072 bytes across two initialized pages.
The 308-step run checks the entire map after each proposal, including
usize::MAX and retries after refusals. A million further operations
mix dense and scattered keys. Their verdicts and status changes are
compared at every step and their maps every 4,096 steps and at the end.
The growth test compares the actual adapter with the original Rust
method, counts calls and checks all entries again in reverse order with
refusals and retries. The clock measures first insertions only. The
test asserts the call bound independently of wall time. One power of
two for each group bit followed by zero forces all 59 edges.

The carrier comparison uses the unmodified driver against controlled
DataPath and JS providers. Each trace records fence reads, drained counts,
capability positions, calls, deliveries and returned verdict order.
The 65-batch case stops after 64. Rust forwards open to JS. K keeps
the full batch count and cursor and accesses the unpublished suffix
of the verdict loan. Its offset is checked before narrowing. The
boundary replay supplies a cursor and batch count above 2^32.

## Data decisions

The adapter uses the existing API construction check and the original
session for liveness, landing, codecs, schema and plan lookups. The
lead's CeConditionalMap now owns the count and sorted ticket prefix.
Each active image lends initialized CeConditional rows. K passes the row loan to
the lead's binary search and updates in place. A miss leaves the output
untouched. A full table
still permits replacement. A short insert returns a grant request.
If growth fails the adapter withdraws the unpublished validators.
The row carries a ticket, resource and four little-endian key words.
A lookup or replacement is logarithmic. Insertion and removal
still shift the sorted suffix and can cost linear time.

K owns the message bytes as well as the head and count. The window lends a word
array and a byte array. A CeSurfaceMessage holds the two end offsets.
K copies a committed append, compacts when necessary and returns spans
for the exact prefix the caller requests. The adapter converts these
back to owned strings. A single pop still shifts descriptors.

The local join selects the required declarations from state, including
the existing integral helper and UTF-8 check. Only the haptic vocabulary
is needed from plan/semantics/sources.lsrk. The vendor file is unchanged
and the join exposes just that declaration to avoid duplicate plan
definitions. No K code reads the Rust tree at build time.

## Reply lifetime

The delivery frame holds the ticket, serial, next operation, live or
replayed times and eventual verdict. A mismatched completion cannot
advance it. A committed delivery clears the change key before recording.
In the live path an accepted reply may fire timers after recording. A
replay never reads a new clock, and the unlanded path records separately.
The original test-only failure hooks stay in the scratch adapter.

## Clock visits and remaining ownership

The visit_due_bounded loop now lives in K. The frame carries the cutoff,
raw timestamp, fire count and pending operation. An unsuccessful mutation
can be deferred. K walks four-word rows twice using named predicates,
first restoring the deferred indices, then requesting a completion time
and rescheduling accepted live firings in order. It asks for capacity
before firing and collects routing, reset and the first failure in K.
The 4,096 limit comes from the vendored core-plan clocks module. The
session supplies the due head and applies the requested operations.

A drive starts a CeTurnStore at the absolute index after the retained
prefix. The API still lends the contiguous Turn values. The data driver
uses the state group's ce_record conversion to assemble the fields and
then publishes the new API handle with ce_turn_append. A one-row
suffix per call avoids recopying all earlier records. A K-managed loan
keeps the handle order for the batch. The live completion uses
ce_turn_suffix to look up that handle by absolute index, including a
nonzero forgetting watermark. Forgetting the whole engine log remains
with the state and engine owners.

The shared ce_request_data selects between invocation, a verdict,
absence and an empty collection. Every operation in both DataPath
implementations uses that result. Operations 4 through 7 still work
when DATA is disabled and the plan selects timers or carried time.

The lead's CeFactsUpdate resolves the callback protocol. The request
moves a candidate through one call, optional session settlement and
publication. A failed operation cannot publish a clone. The captured
closure still executes in Rust. On the first bypass run, skipping
ce_data_host_commit produced zero, the ordinal for Accepted. The
session had already changed and the HUD test passed. The adapter now
requires a publication operation before it can return success. A second
test passes a moved string and the bits of negative zero between
callbacks before opening any session.

The core-plan data, delivered and scheduled modules are partial.
Their coverage lists Rust graph writes, values and session payload loans.
They supply no joined K session here. JS execution and
clock reads are external effects. Rust checks the API construction
stamp, applies an open FnOnce to HostFacts and retains typed values.
Rust still performs the transaction in run_due_at and deliver_answer_at,
page demands, decoding, key derivation, image edits, write and refusal
formatting, developer details, routing and API payload projection. See
BLOCKERS.md for the remaining owner and slice limits.
Other limits include OOM, aggregate u32 loans and cross-process
cancellation. No pointer or JS reference is stored in K.

## Differential coverage and limits

The default run uses the pinned Rust compiler and the exact_native,
exact_typography, exact_canvas_images and exact_app_calls selections,
with app-modules and ibex-carrier. Two separate harnesses compile the
unaltered Rust files for 79 sample proposals and 19 carrier traces.
A live engine supplies a further six proposals and 88 exact bit inputs
for time and place. These checks cover arithmetic and decisions at
the component boundary. They cannot establish JS execution or schema
conformance independently.

After the pristine engine run, a separate scratch build instruments
Rust decisions without changing the tests. The 19 test threads produced
261 ordered observations. These comprise 142 work-event selections, 61
admissions, 43 reply branches, five surface decisions, seven batch drains
and three pops. The Rust probe compares the original strings before and
after transfer. The captured replay compares position handles. The separate
byte comparison checks the new message storage. For a surface write
the vector includes the session's read and validation outcomes and the Rust
update selection. The original Rust tests compare the visible values.

The two local-module cases for measurement and mounted events reach only
the work-event branch in this group. That is weak evidence. The page
fixture contains no independent tests. Case order is preserved within a
thread, with no assertion about inter-thread scheduling. The integration
check records the actual successful ABI returns for each test. Replacing
one selected ABI return with a default causes an original test to fail
for each of publication, carrier driving, conditional binding, surface
validation and reply classification. Four more controls skip the clock
step, header fold, message append and drain. The shared interfaces add
controls for dispatch, turn append, conditional removal and all three
phases of the host exchange. A separate generated binding probe reads
the installed symbol list. For each binding it first asserts the
ordinary return and the success trace, then substitutes the expected
answer in Rust and requires the missing witness to identify that entry.
The 73 entries include operations absent from the selected engine
traces. A binding probe alone establishes no end-to-end coverage.

A second native generator starts at 0x65a97f342. One million put and
take operations compare every row, order and returned value with the
Rust BTreeMap used by KeptStore. For 64,000 turn records it compiles
the original next_index and since methods against a controlled handle
column. The 8,192 host updates use the original update_host_facts body
with controlled session results. This checks callback count, candidate
source, changed notification, settlement value and retained sample.
A separate harness uses Page from the pinned plan, the two unmodified
window setters and the adapter. For each of 65,536 bit patterns and
five provider outcomes it sends a page twice and a focus change. The
983,040 comparisons include provider calls, retained fields, verdicts
and change notifications. K determines equality on the four sampled
fields and asks for a transaction or a plan observation when needed.

The deterministic native generator starts at 0x5ca1ab1e. It checks a
million header lists against the original conditional test, forbids_keep
and extract_validators. The million message submissions include 71,424
invalid UTF-8 inputs checked against Rust from_utf8. The original pop
and take methods check the contents of successful transfers. Generated
cases include empty strings, Unicode, validator lengths 511 through 513,
batch crossings and growth after partial drains. A separate stream
seeded at 54321 generates one million haptic byte strings and one
million resource and key comparisons. The reference uses the pinned
plan vocabulary, Rust UTF-8 validation and array equality.

For 812 clock batches the reference runs the pinned visit_due_bounded
with controlled due heads and effects. The test checks completion, operation
order, exact time bits, deferrals and live rescheduling. The 4,095 to
4,097 boundaries include a final change from +0 to -0. A separate
5,832-triple comparison uses 18 values including both zeros,
infinities, signed NaNs, subnormals and negative synthetic times.
The four due variants, seek, live and armed checks cover 40,824 inputs.
A presence bit travels separately from the end value. It uses the original deadline block
and scalar Rust expressions for the smaller operations. The audit found
different results on the two targets for signed-zero ties.
The host supplies separate max and min policies measured with fixed
zero operands. On ordered ties K uses the intersection of equal
operands' sign bits for max and their union for min. All other
non-NaN values are compared bit for bit. NaNs are compared by class.
The live replay preflight consumes endpoint bits and the full u64
sample count. It rejects a truncated live recording before touching
the session. K sees the unfiltered due head and the recorded deadline.

A maximum visit count originally produced a K arithmetic trap. The
new call metric operation computes two wrapped values and flags each
overflow before publication. Rust triggers its compilation policy for
each flagged store in order. With overflow checks enabled and debug
assertions disabled the 72-input comparison caught 32 panics. Reversing
both settings produced no panics. Both resulting cells matched Rust in
every case, including a committed first store and failed second store.

## Dependency selection and friction

The core-data kept source and base 007 text table are unchanged vendor
copies. The build compares the selected helpers in support/headers.lsrk
with their source. It qualifies private names used by the shared image
reader, uses the state UTF-8 predicate and includes the same whitespace
table as the lead. K now tests kept declarations, trims validators,
selects the first valid ETag and Last-Modified and rejects forbidden
storage. The adapter flattens the strings into bytes and ends.
K builds 16 CeSpan rows at a time and folds complete pairs. The
three-module check uses the lead's types unchanged and lends a row slice
to the same consumer from a separate client. The session still supplies
the plan and the image. Existing K plan codecs do not expose a live
core-plan session to this group.

The subscription table replaces the Rust ordered map locally. The
conditional table, FIFO transfer and checked scalar clock operations are
also local. Published slots reuse the existing page. The sorted row shift
scales with active requests and popping a single message shifts the queue. The microbenchmark does not measure
those costs. Mutable zero-length tests needed take_mut instead of take,
and an attempted variable named out collided with a keyword. See
BLOCKERS.md for the examples.

## Results

The run on compiler 3214567e passes 94 tests on optimized native,
ASan/UBSan, Pilot and Wasm32. Both main Lean builds report 315 approved
and 224 residual sites. The previous run had 300 approved and 198
residual on a smaller graph. The three shared consumers pass eight
tests. The header batch passes three sibling tests. The native client
has 36 approved and 30 residual sites. The production header module
has 44 approved and 31 residual on each target.

All 15 directed mutations failed their tests. Of 550 sampled edits,
545 were refused. mutation-survivors.tsv explains the five equivalents.
See AUDIT-RESPONSE.md for the retained ledgers and pin checks.

Across nine paired 100,000-commit samples, median elapsed time was
1,349,706 ns in Rust and 2,778,660 ns in K. See oracle/baseline.txt.
The benchmark preallocates one 536-byte page for the eight resources
and uses a separate 536-byte scratch page and 16-byte cursor. There
were no Rust allocator requests in the K loop. The Rust tree held
24 bytes inline and requested 280 bytes of heap storage. This measures
requested bytes in the small loop. It excludes adapter page growth.

The native worker thread exact.engine reached 34 distinct K functions
including admission, delivery, dispatch, turn append, lookup and
conditional removal. A thread can serve several cases.
There is no one-to-one claim between those calls and the 41 worker
tests. The native development comparison produced two construction
failures before command draining, with identical messages on both sides.
See BLOCKERS.md for all stock failures. No no_std result is claimed.

## Joining the group

The lead assembly for data and state includes each shared provider
once. It checked with zero diagnostics and eliminated 1,119 of 2,277
checks. The entire lead manifest now assembles unchanged with the
CeSnapshotMount owner. The evidence records both source hashes.

Both clipboard tests passed without exact_native on stock and K. The
witness records confirm that both called ce_take_clipboard_writes.
This supplemental comparison covers command order, independent of the
native configuration's app construction failure. It does not replace
the native test configuration used for the app-module cases.
