# Account door observations

## Round 3 on compiler update 7

The [audit response](AUDIT-RESPONSE.md) distinguishes the review of
`aa4e82d684` from the local changes tested at `56e80d131b`. Earlier
sections below are historical. All thirteen vendored K files and the
origin-start host adapter matched the merged tree. The three base
files match snapshot 007. There is no new dependency substitute.

### Where the result comes from

An early failure only tests that the binding was reached. With the
reviewer's A1 adapter, the ordinary fence test passed and both skipped
calls panicked with `Fail(987654)`. Both changed results were ignored.
The named test then succeeded, causing each control to reject the
mutant. The actual adapter failed the callback-count assertion for
a changed visit and the published-value assertion for a changed finish.
The clean run produced 93 independent early failures and 93 failures
after successful calls. Thirty-four of the latter have named tests.
The other 59 use a divergence or panic in the linked vector program.
This tests one decision per export. It says nothing about unexercised
uses of the same export.

The first attempt to instrument the generated bindings failed at
`assert entries==set(...)`. The skip hook had already rewritten the
function bodies. Inserting the result change next to the successful
status check first fixed the mismatch. The next trial was stopped
at the path check after six unobserved changes, including a poll
with no effect. Two nine-second exploratory probes yielded
`TimeoutExpired`. Those runs supplied no evidence. Direct comparisons
of the private interval, path, retry and atomic helpers now check
their results before the caller can obscure them. The next integration
stopped with `Changed K answers refused 92 of 93` and
`AssertionError: ['ad_advance_refresh']`. The control now targets the
issuance result 2, changing it to 1 in a traced refresh test. The
[run record](evidence.json) names each successful witness.

### Remaining ownership

The largest partial file, door.rs, previously required a packed
u32 table before looking up a source. K now shares the grant cursor,
requests two bounded windows, selects the first exact row and emits
the missing-source text and insertion point. The Rust host lends
the original string, so even a refusal needs no giant ABI buffer.
The call snapshot uses a u64 cursor. The new tests cross 2³² and
check mismatches, short output, continuations and invalid states.
The comparison retains both formats on the same source corpus.
The mutable engine getter still borrows from the stage. The other
outstanding host lifetimes and individual work field limits are in
the [coverage table](coverage.csv). None of the five partial files
was promoted.

### Clean run and sampling

- A clean archive preserved 99 files by content, size and modification
  time. A separate build without Rust source variables reproduced the
  joined root, types, label table and both generated interfaces.
- Lean approved 523 of 696 sites and retained 173 checks, down from
  533 of 710 before replacing the source parser. Appending the old
  `ad_lookup` from the oracle to the current root in scratch gave
  535 of 713. The decoder alone accounts for 12 approved and five
  remaining sites. Its old length-prefix reads and diagnostic writes
  now occur only in comparisons.
- All 326 tests passed separately on optimized native, ASan/UBSan,
  Pilot and wasm32. The 61 fixed faults each failed a named wasm32
  assertion. The full replay and linked program matched 257 Rust rows.
  Door passed 65 cases and apple account origin passed 43 with three
  ignored. Their 60 and 32 named traces reached 90 and 86 exports.
  The linked vectors reached 79. Their union was all 93.
- Thirteen groups of one million inputs matched Rust. The new lookup
  and packet check share inputs and count once. Nine large packet and
  window cases and 36 comparisons in four arithmetic profiles passed.
  The 4 GiB literal and subject matched. Both 2 and 4 GiB expansions
  grew by one byte.
- With seed 1, two jobs and 40 faults per changed file, focused wasm
  replay refused 117 of 120. The full replay accepted three equivalent
  changes, one in account and two in headers. Door refused all 40.
  The seven retained rows cover 277 other refusals and three
  equivalences. Two of these rows, kept and product, use `91ed8193`.
  The others use `3214567e`. See [the six reasons](mutation-survivors.tsv).
  The final ledger check verified the digests without new sampling.

### Label-copy baseline

Each optimized sample alternates which implementation runs first.
Both copied 9,000,000 bytes in one million calls. Raw elapsed times
are in nanoseconds. Combined process peak RSS was 5,963,776 bytes.
This measures one operation including the ABI and gives no separate
memory figure for either implementation.

| Pair | Rust ns | K ns |
|---:|---:|---:|
| 0 | 2276791 | 1463875 |
| 1 | 2483583 | 1373500 |
| 2 | 2285334 | 1248833 |
| 3 | 2198625 | 1213167 |
| 4 | 2197917 | 1213541 |
| 5 | 2196708 | 1239250 |
| 6 | 2196625 | 1214417 |
| 7 | 2276542 | 1248000 |
| 8 | 2277958 | 1258000 |

## Update 7 implementation before round 3

The earlier sections below describe successive versions of this port.
The [coverage table](coverage.csv) and [interface](README.md) describe
the current boundaries. The latest integrated dependency snapshot is
`e8e8008207`. All thirteen vendored K files match that checkout,
including the three files from base 007. The origin-start path and
refusal modules changed since the earlier snapshot. I copied both and
the matching upstream Unix adapter unchanged, stopped the first
archive run during fixed fault 29 and started again.

### Ownership changes

| Rust module | Now in K | Host boundary |
|---|---|---|
| door | One typed record holds login, verified and opened revisions and contention. K computes stable moves over borrowed rows for calls and work. | The engine getter returns a mutable reference into the stage. Rust retains the stage and moves opaque payloads. Source-name packets are still narrow. |
| refresh | A flight produces a detached ticket with the door ID, attempt, revision and turn. The receiving operation verifies both tickets. | Dropping the last worker without replying is observable through a weak reference. Rust retains that lifetime, parked values and clocks. |
| sign_in | The active attempt emits a typed ticket. K compares the door ID, generation and attempt on receipt. | A Rust controller can retain the mailbox after the call. Rust supplies the shared owner, typed response, URL and transport. |
| shared | A typed reservation replaces the word array. Pending rotation accepts wide counts. Growth checks the individual element limit before requesting more cells. | The mutex spans calls by separate owners. Rust supplies the backend, lock and storage for non-copyable completions. |
| fence | The stamp stores the original generation, revision and handle epoch. A fresh callback state records consumption and whether to publish. A second eligible visit clears a prior result. An ineligible visit leaves it alone. | Caller-owned atomic loads and the Committed, engine, directory, writer and store operations. The callback runs inside the actual lease. No extra state machine runs in the adapter. |
| work | Grant selection requests a row and bounded windows, then the OAuth name. K owns both cursors and the choice of reader. Header and drain counts are wide. | Borrowed outgoing payloads, Debug, readers and the leased carrier remain Rust. Classification still takes one slice per header field and handle. |
| lib | No logic to translate. | The crate reexports upstream identities. Redeclaring Rust traits in K would change that interface. |

The signed-in and signed-out labels must outlive all calls. The ABI
build stores the four constant spellings from K in immutable slots by
length. The build checks that lengths are unique. There is no Rust tag
table or cache. Every call uses the count returned by K to borrow
storage and checks its entire contents against K’s emitted bytes.

### Verification changes and limits

The before-edit check on compiler `3214567e` reproduced 312 tests per
target, 52 failing fixed faults, 257 linked rows, 10 million seeded
comparisons and all 90 early-return failures. It reused the reviewed
sample at `91ed8193` after comparing source digests and counts.
Before and after the compiler change the old source had 558 approved
sites and 169 residual checks.

The first native build for typed tickets reported `error[E0308]`,
`expected &AdRefresh, found AdRefresh` and `expected &AdSignIn, found
AdSignIn`. Generated Rust takes borrowed input records. Passing
references fixed both calls. The same tests passed without changes.

The first full run after the origin-start sync passed all 13 million
generated comparisons. Integration then failed with `error[E0425]:
cannot find function ad_reader in this scope`. Cargo rebuilt the
temporary comparison example against the production bindings. Only
the comparison library exposes that legacy packet symbol. The driver
now removes its temporary example from the disposable tree after the
last assertion. All stock examples, tests, packet comparisons and
production skip controls remain unchanged.

The per-module samples use seed 1 and two workers. Of 240 new faults
239 failed. At the only survivor, a limit of four and a valid full
allocation imply fewer than four used cells. Both paths compute four
minus used. The 160 retained faults include five equivalent changes.
The [ledger](mutation-results.tsv) hashes implementations, imported
records and each module’s replay inputs. The runner checks the v2
entry status, every test name, counts, fuel and arms for the baseline
and every fixed fault. For the old packet fixtures only, the generated
comparison build appends [the original decoder](oracle/packed.lsrk).
The linked tests use the production archive without that decoder.

The generated fence cases vary generation before each of zero through
three callbacks and exercise success and all three lease errors.
They compare invocation count, result and passage with the original
public Rust method. Compaction compares order with Rust’s stable
retain. The viewport comparison carries width, height and font through
the opener as raw f32 words. Each position sees both zeros, both
infinities, two NaN encodings and signed subnormal values. The Rust
reference here is the field copy in Product, with no arithmetic.
This comparison isolates the copy and does not start a million engines.

### Update 7 clean run

The full check passed from an archive of `b18af17c25`. All generated
outputs went to scratch. The new joined source and updated dependencies
changed the set of sites submitted for proof. The current counts are
for that whole library.

- Lean approved 533 sites and kept 177 runtime checks. A separate
  build with both Rust paths unset matched both K sources, the
  generated Rust and C interfaces and the label storage. All 13
  vendored K files and the upstream adapter matched the integration
  tree, including base 007. The full run preserved the contents,
  sizes and modification times of all 89 archived crate files.
- All 322 tests passed on each of native O3, native ASan/UBSan,
  Pilot and wasm32. The three-arm replay rejected all 59 fixed
  faults. The linked example matched all 257 reference rows.
- Thirteen million generated comparisons, nine packet and window
  cases and 36 counter comparisons passed. The 4 GiB header and
  account subject matched. The 2 GiB and 4 GiB expansions grew by
  one byte each. Viewport checks included signed zero, infinities,
  NaN payloads and subnormals in every position.
- Door passed 65 tests with 60 named K traces and 90 exports.
  Apple account origin passed 43 with 32 named traces and 86 exports.
  The linked example reached 79. Together they covered all 93
  door exports. Each isolated skip failed with `Fail(987654)`.
  The eight test files and both embedded test sections matched Rust
  byte for byte.

### Update 7 timing

The archive benchmark ran in a separate target while the replay
was running on this shared machine. Each row gives the pair index,
Rust and K nanoseconds per million calls, and accumulated bytes.
The first row is warmup. The substantial outliers make these
samples unsuitable for a throughput claim. Maximum RSS is for the
whole process. This workload covers only the label copy and includes
the native boundary.

```
state_name	0	4820042	2708083	9000000
state_name	1	2662792	5211541	9000000
state_name	2	2462833	1412459	9000000
state_name	3	15195584	1412334	9000000
state_name	4	12973459	1613417	9000000
state_name	5	2596083	1611792	9000000
state_name	6	6884875	1346000	9000000
state_name	7	2479291	1346417	9000000
state_name	8	2555875	11933458	9000000
             5931008  maximum resident set size
```

## History through update 5

### State names

The first crossing copies the four public UTF-8 labels into caller storage.
Short storage and invalid tags return zero before publication. Rust returns
a static loan. The paired workload copies both into reused eleven-byte
storage, checks the result length sum and exposes all written bytes to
black_box. Compare elapsed nanoseconds per million invocations in alternating
order. One warmup precedes eight pairs. Process peak RSS includes the driver
and both implementations. This does not measure integrated launch cost.

Raw first run in ns, then the combined process RSS in bytes.

```
state_name	0	2484917	1288292	9000000
state_name	1	2297667	1288209	9000000
state_name	2	2102500	1288333	9000000
state_name	3	2293625	1288250	9000000
state_name	4	2293625	1289625	9000000
state_name	5	2293625	1288208	9000000
state_name	6	2166584	1265083	9000000
state_name	7	2064625	1266208	9000000
state_name	8	2064625	1265250	9000000
             5914624  maximum resident set size
```

## Account records

The production cursor owns the next field, outstanding request and
literal length. K asks for one field, chooses its typed source and
orders the record or diagnostic. The adapter borrows up to ten bytes
from a Rust name. A longer name cannot match any field. K requests the
full original string on the error path. The hidden subject has its own
empty-string request. Visible data moves directly from a typed input
slot to a requested plan constructor. Static labels have four immutable
host loans. The projection tests include repeated and unknown fields,
an empty record, both booleans and every login state.

The portable replay retains a small encoder for the three plan Value
forms. It uses the same K selection function, plus the vendored plan
field lookup and bool constructor. Its u32 wire format is confined to
the test driver. Direct tests also drive the production cursor, including
the field and buffer boundaries and when each error fragment is written.

## Headers

The list cursor and the ten-word expansion frame have u64 positions.
K scans until the first delimiter before asking for a draft. At a handle
it checks the seal in pieces, locates the end of the name, asks for the
grant and then the read, and validates every replacement window before
requesting an append. A refusal discards the partial draft and orders
the diagnostic fragments. Rust owns the string allocations, dereferences
the requested ranges and invokes providers. Only whole UTF-8 ranges are
appended. The scanner itself can cross a split scalar because its
delimiters are ASCII.

The private driver retains the original five-word buffer interface
and lends three bytes per window. Its six-to-eight-byte growth test
must consume a read exactly once. The native generator compares one
million two-header lists and one million projections of each record
kind against stock Rust. Header comparisons include callback arguments
and order as well as output and precise error text.

## Product

A two-word K launch frame captures native or supplied directories,
then orders opener construction, transfer and publication. A separate
seven-word frame for each opening saves session, epoch, the three
viewport words and row-pair support before requesting any callbacks.
The viewport travels as raw bits. There is no floating-point arithmetic.
The host lends the app id and selection and invokes the live draw,
platform and engine operations. Two new stock vectors cover acceptance
and refusal through the native directory entry point. Existing fixtures
use supplied directories. Direct tests also change arguments after the
first request and try to reuse a terminal frame.

## Store and fence

The five-word reservation lives under the original mutex. Its reserve,
release and admission body is K. K requests each pending rotation before a fresh one. Rust retains the completion Vec,
backend, lease acquisition and callback lifetimes. The oracle imports
the unchanged private reservation module for its sequence and links the
public Fence. A double callback first failed test_ad_25 on all three arms.
The action runs once but a second invocation under the same generation
clears the result. The corrected three-way K decision preserves this detail.

## Dispatch, sign-in and refresh

Both suites reached the K dispatch, reservation, sign-in ticket, error,
cancel, parking and refresh controls. On the dependent, cancellation and
pending storage recovery were not observed. Rust still stores typed payloads,
time points, callback slots, weak flight references and queue vectors, drives
the endpoint exchange and performs the atomic operations. Its backend
performs the OAuth controller operations. The integrated tree contains separate experimental ports of OAuth
and engine-origin. Their host adapters still own typed controller,
flight and engine lifetimes. This overlay calls the reference dependency
APIs for those objects. No OAuth or Collecting replacement is claimed.
The local tags describe the door's requests and completions.

The direct Rust example also reads private helper bodies from the reference
for spend, header classification, diagnostic text and retry policy. Only
the oracle does this. The standalone library has no Rust source dependency.
The full Rust suites check the surrounding workflows. The smaller private
K tests cover transition edges and do not constitute independent Rust
answers for every private transition.

## Engine and files

The pump is a resumable sequence of follow, snapshot, dequeue, land,
retry, advance, call, writer and refresh requests. A lease conflict after
one reply leaves the unvisited suffix behind that reply. The file machine
requests mkdir, entropy, exclusive creation, write, sync, close, rename,
directory sync and error cleanup. It caps the retry cursor and checks the
512 KiB bound on both read and write. The Unix path uses origin-start's
unchanged ost_path. Rust retains native objects and translates I/O outcomes.
K directs the opener. The host holds typed stage capabilities.
The differential workflow uses the original test World to collect cold,
retry, inside and retired observations and the stale dispatch refusal.
Generation, step and queue counts are checked again in the linked run.
Only the state predicates and generation gate replay in the portable test.

## Tickets, opening and audit boundaries

The K attempt array separates the monotonically issued sequence from the
active ticket. A refused concurrent begin still increments the sequence.
It must leave the earlier nonce usable. The flight array similarly preserves
the sequence across retirement and claims a completion before following
the store, so a duplicate cannot replace an answer delayed by contention.
The original weak worker handle is still necessary to distinguish an
unrun dropped step from an outstanding completion. The opening protocol
requests decode, partition admission, controller construction, entropy
and initial load in order. Only the last failure becomes a snapshot.

The implementation is portable across K targets. The driver selects whole
unchanged declarations and whole modules from thirteen vendored K files. Plain integer imports
cannot replace the join for plan values and slice constants. The snapshots
are base 006 (ascii, radix, text), plan types and values (fields and scalar),
store API (store), engine API (model) and origin-start (path, account,
refused, launch and run). All thirteen matched their upstream copies. No shared type definition was forked.

The private replay encoder covers three plan Value forms. The local
lease, ticket and completion tags in shared, sign_in, refresh and work
describe the door-facing part of the OAuth interface. They do not implement
OAuth. The startup and pump actions describe the subset of Collecting,
writer and store operations needed here. Rust supplies engine and host
objects. `url::Url` crosses as a host loan. The host executes
getrandom and Unix file requests including exclusive creation using libc
flags. The original non-Unix path builder remains and was not tested here.
There is no local replacement for the full engine or controller.

The strongest differential evidence is for record projection and header
expansion. For those functions the harness compares public return values,
first errors and grant/read order. For other modules it compares selected
private helpers and public traces. The test support runs unmodified in
the linked suites. No independent vector transcript of every asynchronous
event exists. Reaching a K function is evidence of integration for that
function and says nothing about ownership of the Rust payload around it.
The five manifest checks never enter a door. An independent audit on
Linux x86-64 reproduced the earlier run and found the discrepancies
described in the [audit response](AUDIT-RESPONSE.md). The revised
integration has been run locally on macOS arm64.

## Failures and costs

The first Darwin link failed with `ld64.lld: error: could not load TAPI
file` and `error: unknown architecture`. The Darwin driver uses the system
linker for Laser. A writable prefix failed with `[LSR0105] argument
dst of ad_fill: expected MutSlice[u8], found Slice[u8]`. Two explicit
loans made the growth case portable. An early adapter build reported
`error[E0023]: this pattern has 1 field, but the corresponding tuple
variant has 2 fields`. The start deadline now matches both stage fields.
Adding the opening protocol duplicated one fixed mutation's spelling
in two modules and the driver stopped with `AssertionError: if last==5:
return 6`. It now checks uniqueness in the named module and mutates only
that module. The original three-arm double-callback failure is described
above. Negative capability probes and full diagnostics are in the lane
blocker report.

Literal headers reuse the input. Expansion still needs a draft. Native account
projection visits each field once without an intermediate wire packet.
Tracing adds a file write for each test thread's first successful call to
each entry point. The mixed suites are unsuitable for timing. The label
baseline above has a single combined RSS, no independent noise control
and no integrated throughput measurement. It cannot establish parity for
the crate or justify changing shipping Rust.

## Evidence by file

Account, headers and product now have K request protocols for all
their behavior. Six source files retain Rust ownership as detailed in
the table. The tenth, lib.rs, reexports the same API. The five runtime test files and two support files
run unchanged in the linked overlay. Three additional cases live inside
the door module. Only the five Cargo dependency assertions in links.rs
never enter a door. They remain at rung 0. The [coverage table](coverage.csv)
lists the K files and the operations supplied by Rust.

The integration at aa1a78cb3 brought in the origin-start Unix adapter
and five upstream K files. The adapter and the door share a single
generated static archive. The upstream path helper returns status
10 for a relative base and 11 for an invalid key. The door rejects
the reserved range before subtracting the Origin suffix. Both errors
have private tests. The original capture still uses the stock dependency.

## Replay and fault sample

The [check record](evidence.json) includes 257 rows of stock output.
Lean approved 558 of 727 sites and retained 169 runtime checks. The
baseline at `40a851e30` had 531 approved and 168 residual. The revised
suite passed 312 tests on native O3, native ASan/UBSan, Pilot and
wasm32. All 52 fixed faults failed the three-arm runner. A separate build
with empty target and cache directories and both Rust tree variables
unset reproduced the joined source digest. All thirteen vendored
K files matched the integration tree. The base comparison accepted
ASCII and text from snapshots 005 and 006 and radix from 006. Prior
negative checks refused individual edits to all three copies and a
substitution of radix 005.

The complete check ran from a fresh Git archive of `98ddf7a0f` with
the pinned Rust root supplied separately. Results and per-test traces
were written outside that archive. All 49,068 regular files preserved
their paths, contents, sizes and modification times. The local host uses update 5
(`91ed8193`) and Rust 1.100.1 on macOS arm64. The Linux review used
update 3. The macOS review used update 4.

Each of ten generated comparisons runs a million times from a fixed seed.
The header and projection runs compare public Rust calls including the
order of grant and read effects. The path run uses the original directory
constructor and includes invalid Unix bytes, repeated separators and
invalid keys. Classification includes the stock private credential
predicate. The remaining comparisons use Rust expressions for the
corresponding containment, selection, source, movement and retry rules.
Those isolated comparisons cannot establish asynchronous ordering.
Transport is a host operation. No generated case contacts a remote service.

The [per-file sample](mutation-results.tsv) used kmutate seed 1 with
40 faults per module. Each worker joined its own copy and ran the
committed vector replay on wasm32. Of 400 mutations, 394 were refused
and none timed out. The six [equivalences](mutation-survivors.tsv) concern an
overlong field name, two header equality guards, two decimal formatting
flags and an empty grant suffix. The default check compares the exact
sample with the committed source hashes and outcomes.

During development, two header mutants repeated a request indefinitely.
One always selected the initial phase. The other kept requesting a
window at end of input. The original worker runs were stopped. Between
callbacks, a valid window consumes at least one byte except for a
bounded number of setup and publication steps. The private driver now
limits that segment to the value and answer lengths plus 16 steps.
Both mutations are in the fixed suite. The account sample also exposed
a premature suffix write. The test now checks the buffer before and
after the name loan.

I also tried six changes individually in scratch copies with
`python3 -B oracle/mutate.py`. All compiled and failed a wasm32 test.
These are spot checks outside the reported sample.

| Change | First failing test |
|---|---|
| Reject nine-byte names | test_ad_project_refusal |
| Expose the subject for state 2 instead of state 1 | test_ad_project_order |
| Request the header in place of the name in a refusal | test_ad_108 |
| Reject the last exact-size seal window | test_ad_resume_after_growth |
| Copy height into the font word | test_ad_open_slot |
| Invert the launch result | test_ad_launch_routes |

Earlier samples found missing checks for invalid continuations,
a second flight, short arrays and an unknown failure tag. A new header
sample let two more faults through. Replacing the first UTF-8 guard's
`or` with `and` let malformed bytes through, and removing `reply!=1`
accepted an illegal grant response. Separate private tests now vary
each borrowed string and send an unexpected completion. I reran the
affected module after adding those tests. Results describe a sample of possible
faults. The three-build mutations are a separate fixed set.

A second run of the same label benchmark after linking the upstream
startup code produced the following samples. Columns are workload,
pair index, Rust ns, K ns and bytes observed. Pair 0 is warmup.

```
state_name	0	2297542	1161208	9000000
state_name	1	2484958	1293250	9000000
state_name	2	2293667	1161958	9000000
state_name	3	2293542	1161750	9000000
state_name	4	2295500	1162083	9000000
state_name	5	2293708	1161000	9000000
state_name	6	2293666	1161125	9000000
state_name	7	2294709	1163459	9000000
state_name	8	2293625	1161083	9000000
             5931008  maximum resident set size
```

## Update 3 follow-up

The joined source passed the compiler name check with no duplicates.
At update 3 the nonliteral eq_at sites compared the seal, a grant name
and a declared source name. The wide seal now uses base_compare.
The pinned compiler handles nonliteral needles. The growth and refusal
tests now also cover unequal bytes and a short remaining prefix. Fixed locals in the replay stay within 512 elements. There are no
production floating-point computations, stored arenas or signed i64 slices.
The first negative-control run exercised 67 early returns. Each failed a
previously successful Rust example or test with the injected error.

The update 3 product invocation used a three-word frame. The new frame
also preserves all three viewport words and row-pair support. A counted platform
factory observes two real launches, one per epoch, using the original plan.

## Shared store

The hold driver now requests a waiting or nonblocking lease and asks K for
the next operation before reading a revision. Six stock lease observations
cover both modes, busy, failure and revision mismatch. A three-word K job
takes a private snapshot of pending answers, drains by index and chooses
whether to exchange. Requeued answers stay in the next snapshot. K selects
which errors retain the completion. A shared allocation request now sizes
the pending, step, call, work, reply and parked queues. Rust supplies typed
slots, mutex guards and atomic operations. The queue loan uses u32 indexes.

## Fence

The captured pair is initialized as a single K operation. Post checks the
live generation without blocking. The directory and commit paths differ
in whether a lease ends before the requested operation or spans it. The
guard publishes the exact requested and recorded epochs on refusal.
Three stock directory opens against a retired generation returned matching
Superseded fields at zero, one and u64::MAX and created no files.

## Work, refresh and sign-in

The scan owns a header index and two independent flags. A cookie can
occur before a later header containing a resend handle. The reader
checks the entire grant name and chooses between the controller and
backend. The original Rust provider slots remain borrowed for dispatch.
The carrier receives a loan scoped to a successful lease.

The parking observation queues one bearer request, checks one refresh
step and refuses a duplicate and a post-cancellation answer. The new
worker mask retains live flights and releases all five payload classes
on retirement. Every drain takes a private snapshot. K compares turn
and generation before a sort and controls each visit. Weak reference
counts, clock values and pointer equality are host completions. The
landing machine follows the store again before using a delayed answer.

An authorization denial closes the open attempt. The second callback
for that ticket is stale and no new step appears. The deferred transport
records a request or takes a token response once. Only a successful
response left unread can be preserved. The host performs URL and
transport operations and supplies the reception timestamp.

## Lifecycle and audit

The K stamp holds login, verified revision and opened revision. A failed
read leaves revisions alone. The snapshot cursor stops answering a batch
when the generation changes. Transition effects order retirement before
answering the old engine and release after answering it. K now searches
the declared source names, selects outside collection refusals, drives
partition admission, and orders opening and posting kept state.

An initial overlay stopped at `AssertionError: if self.contended {`
because the patch expected a queue substitution that ran later. It now
matches the original push and leaves substitution to the final installer.
The stock and linked tests use the same test files. The driver compares
all files under tests before and after installation. Generated bindings
are confined to the build output. Early-return controls operate only in
the test overlay. They target the main or named test thread when possible
and require the injected failure marker. A successful call trace alone
does not establish that the caller used every returned field.

## Limits and error order

The stock examples include fourteen competing header failures. Each
result includes the error text and the order of provider calls. Wide
queue and header capacity arguments exercise the u32 limit. The audit
then found a 4 GiB literal that Rust could fill. A new vector reproduced
the erroneous refusal before the fix. The implementation now checks
literal windows in K and reuses the original allocation. The native
comparison checks every returned byte and that no provider ran. Three
more cases move the delimiter across a 1 MiB window boundary.

Real handle-bearing values of 2 and 4 GiB each grow by one byte.
The check compares every byte, the header name and exactly one grant
and read. The 4 GiB literal also serves as a signed-in and signed-out
subject. The wide list and answer tests initialize cursors
near 2^32 and exercise the remaining steps on short windows. They do
not allocate four billion headers. Full names of 16 MiB minus one
and exactly 16 MiB exercise source and grant lookup and the account
error. The private packed replay separately isolates the fourth byte.

Three counter comparisons run at each of three initial values in four
build configurations. K reports exhaustion before mutation. Native Rust
addition either panics or permits K to resume at zero. Release builds
without debug assertions do not count visits. The profile probe uses
the exact installed helpers and tests the counter operations in isolation.
It does not drive an entire door for 2^64 attempts.

## Update 5 integration and timing

The linked build matched all 257 rows from the unmodified Rust capture.
The door passed 65 cases. All 60 runtime cases had at least one completed
K call on their named thread. The suite covered 87 door exports including
worker calls. The Apple account origin dependent passed 43 cases, with 32
named traces and 83 exports. Three upstream Swift checks were ignored.
The linked example covered 76 exports. The union reached all 90 door
entries and each of 90 early returns failed its selected control.
The tables record one completion per entry per thread. They provide no
frequency counts or attribution of a background worker to one test.

The final build repeated the state_name baseline. The first pair warms
the process. Columns give sample number, Rust ns, K ns and accumulated
bytes from one million calls on each side. A paired sample includes the
FFI boundary on the K side. The peak RSS covers both sides together.

```
state_name	0	2462916	1345958	9000000
state_name	1	5052500	1213083	9000000
state_name	2	4940875	2600958	9000000
state_name	3	4843167	2977417	9000000
state_name	4	2725208	1213834	9000000
state_name	5	2396208	1345875	9000000
state_name	6	2396292	1268833	9000000
state_name	7	2396208	1213375	9000000
state_name	8	2196542	1213167	9000000
             5914624  maximum resident set size
```
