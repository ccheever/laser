# Apple inputs study

## Deadline

The first differential uses the exact Deadline declaration and arm
function extracted into a scratch Rust unit. The harness harvests the
four explicit arm calls in tests.rs and adds suspension readings,
boundary values and a deterministic 32-sample sequence. The linked
comparison separately resolves exact-apple-inputs with Cargo. The K build
uses the unedited engine/api types and no Rust source.

The first seed run reported `4 seeded, 3 refused, 0 timed out, 1 SURVIVED`
for wait >= 0 changed to >. A new input (-0, -1, +0) then gave
`FAIL test_ai_deadline_11: pilot=Ok(0) arm1=...0 0 arm2=...0 0`,
49/50 passed. Rust's leeway was positive zero. The strict comparison
now selects positive zero for either sign of zero. The same edge is
covered for tolerance. Both optimized and debug reference copies agree.
Nonfinite readings exercise the unordered branch. NaN bit conversions
in K canonicalize payloads. The separate generated clock grid also covers NaN due times.

Lean checks the two stores. The caller loans two output words and
unpublished cells stay untouched on absence or short capacity. The
output pair, unlike the optional Rust value, needs a capacity check
at the ABI. There is no heap allocation in either deadline computation.

Nine alternating pairs of 500,000 calls each follow (Rust ns, K ns,
digest after the call count). Rust inlines the extracted function.
K includes the generated FFI boundary. The first benchmark's rotating
XOR cancelled to zero over a repeated cycle. This rerun uses a rolling
multiplicative hash. Neither shared-host scheduling nor a combined RSS
measurement isolates a speed or memory difference.

```
500000 4600333 92683417 17700575094605021184
500000 30949167 28385416 17700575094605021184
500000 4554833 73684459 17700575094605021184
500000 70483750 15795333 17700575094605021184
500000 72361375 60169500 17700575094605021184
500000 74384209 56668792 17700575094605021184
500000 40848291 36557375 17700575094605021184
500000 69051083 86760000 17700575094605021184
500000 71118541 106047791 17700575094605021184
             1949696  maximum resident set size
             1196392  peak memory footprint
```

## Captured operation boundary

The isolated engine supplies the first verdict, returns Idle on the
second run and can advance the recorded index independently. Rust runs
the original run_recorded, run_captured, drain and run_wake bodies.
The trace includes settle counts. Dialog vectors run the original batch
validator with a collecting callback and all pairs of action tags. This
is weaker than the production engine. It cannot prove the loader's clock
behavior or callback lifetime. The archive still owns C objects, error
formatting and macro expansion. Construction and field checks have
limited direct tests. The adapter overlay only replaces named bodies.

The fixed join uses API types and base 007 text validation. The scene
and loader type declarations and worker sources are unchanged dependency
snapshots. The main library includes the order list and the staged state modules.
Apple session has no K sibling. The isolated Probe and SessionLoader
in oracle/edge.rs provide deterministic completions only in the oracle.
The crate still needs a real session, loader and worker for integration.

## Worker state and callbacks

The worker oracle reuses the original KeyCompletion, Recovery, Publisher,
Projection, receive_requests, admit_signal and publish_haptics code with
local typed payloads. It takes the key steps from worker_tests.rs, includes
zero and u64::MAX requests and varies cancellation overlap, retries and
the order of start, drain and cancel. The two queue classes have separate
ownership. A haptic batch is lent as bytes only for the append. A reply is
an opaque Rust value, so K uses a retention mask to publish the ordered source slots
and a separate abort FIFO. The cancellation scan uses quadratic worst-case comparisons
for a burst of overlapping cancellations. There is no performance claim.

The K module projection has explicit capacity failure and ordered
compaction. The exact_mac_modules configuration still needs registration,
pending lease collection, Swift delivery and foreign payload destruction.
It has no default Rust test. The Mac identifier helper compares the
concatenated name bytes and slot boundaries. The Rust scene still owns
the frames. The wider worker retains mailbox and engine objects. Only
named adapter fragments execute in the mixed run.

## Fixture decoder and debug JSON

The parser consumes the base 007 pull stream. The source is a Vec of
serde_json Value, so every field, including ignored fields, is parsed,
and the last decoded spelling of a key wins. Prefix, method and body
occupy three spans per row. Only a terminal successful read publishes
them. Faults::new remains a loader operation. The decoder reports
missing field order, invalid input and capacity. It collapses JSON
syntax errors to one category. The private worker ignores failed
parses, so this loses diagnostics at the private function boundary.

An early run failed on `[{}]` with `left: Err(-1), right: Err(-3)`.
A four-byte scratch loan held fewer than six words. The caller now
reserves the input length plus one complete provisional row. The first
million-input run used the pinned serde_json library and unmodified
parser body with local Row and Reply carriers. It accepted 134686 of
1000017 documents, matching all successes, string bytes, row order
and refusal classes. Separate differential checks compared 1000000
field offsets and 1000000 image ranges. An early link of the debug
probe failed with E0277, multiple serde_core versions, when a build
dependency supplied serde_json. Using the matching target library
resolved it. All 24 debug cases matched the Rust JSON expression with
exact-model capability metadata, including u64 limits and escaped text.
The full check uses Cargo's artifacts and the actual loader types.

The initial worker mutation run reported `SURVIVED worker.lsrk:119
kind==2 -> false` for the maximum-content width. The added measure
case covers all three width variants. The JSON build stages sibling
modules under the build root because repository-relative imports fail.

## Apple session and worker integration

The shared branch gained a partial Apple dependency during this trial.
The original oracle has test-only stand-ins for SessionLoader, Engine,
Notice and CapabilityInfo. They control completion traces without
executing user code. The mixed pass uses the real Rust types. The new
dependency supersedes the absence noted above. Its unchanged link
selectors now choose registry opening and list flags. Rust installs the
row matcher. The formatter and header construction come from the K
engine API. Engine worker has its own port. A second pass uses its K
queue and unmodified host driver. The first keeps the Rust dependency
to isolate input changes.

The fixture stage initially failed with
`TypeError: 'NoneType' object is not subscriptable` because I searched
for a closing brace in a K function. Both JSON mutation runs consequently
printed `the command does not pass on the unchanged copy`. The extractor
now stops at the block separator. The update also caused
`AssertionError: vendor/engine/worker/capacity.lsrk` until the new worker
sources were copied unchanged. The first module fault run reported
`SURVIVED worker_modules.lsrk:71 or -> and`. The added short state and
empty stamp checks reject that fault. Separate queue tests cover drains,
live stream stamps, multiple starts and cancellation before delivery.

The Mac projection compares complete identifier sequences in borrowed
buffers. This preserves prefix and Arc reuse decisions but copies even
a fully shared sequence. The module adapter uses triples for live rows
and notices and moves typed capabilities into the order selected by K.
Compaction is linear, including stamp relocation. The original stores
live IDs in a BTreeMap. These choices favor a simple testable ABI and
may regress allocation cost. Time and memory were measured only for
the deadline workload. No measurements cover an interactive window.

## Scheduling, diagnostics and seeded faults

The input worker's run, open and resize operations now drive a K cursor.
It requests a new-input reset where applicable, fixtures, a clock sample,
the engine operation, settlement, forgetting and a final metadata refresh.
A failed open skips settlement. A resize skips forgetting. A reused wake
counter wraps on publication. Close detaches the wake before the optional
join. Tests check the effect order for each configuration including
module and window hooks. These order tests are private K tests. The
Rust tests check externally visible effects of the linked paths.

The fixture mutation changing the event comparison in
`if event==2 and depth==0` survived. Only the root closing bracket has
depth zero at that point. I removed the redundant comparison. Debug
mutations at lines 27 and 45 let malformed packets through. The new
cases check descending and out-of-range offsets, shape and tag failures.
The first try used a reserved binding name and failed with
`[LSR0002] expected binding name; found out`. It now uses packet.
The comparison of the cursor against zero at line 74 also survived.
See mutation-survivors.tsv for the prefix-length argument and the exact
mutation. The check rejects all other survivors and all timeouts.

A compiler update during the port changed the proof counts. The
remaining run-time checks include slice reads through caller-supplied
lengths, JSON offsets and additional imported worker operations. A
site count is not an assertion of semantic equivalence. The command
records use the actual compiler environment and Rust toolchain.

## Earlier compiler workload

The same workload was repeated after the compiler update. Each row
contains calls, Rust ns, K ns and the common hash. The RSS is the
combined process including both arms. The scheduler dominates the spread.

```
500000 55262458 20673292 17700575094605021184
500000 73740667 83381833 17700575094605021184
500000 18118000 35383375 17700575094605021184
500000 15062667 78434833 17700575094605021184
500000 81204709 39504208 17700575094605021184
500000 20109208 4959500 17700575094605021184
500000 192359334 101309833 17700575094605021184
500000 92307417 48969417 17700575094605021184
500000 53582208 47117834 17700575094605021184
             1933312  maximum resident set size
             1180008  peak memory footprint
```

## Earlier results and interpretation

The main native suite passed 325 cases and the joined JSON and dependency
suite passed 45. Each count includes native -O3, forced sanitizer checks
and Pilot agreement. Wasm ran those same 370 exports. The main library
had 176 of 291 sites approved and 115 residual. The second had 677 of
1,274 approved and 597 residual. The 50 linked deadline observations
matched the saved vectors. There are 291 more observations from private
bodies compiled with deterministic completions. The actual loader
comparison reproduced the initial million-case results and 24 debug rows.
Of 44 sampled faults, 43 were refused and one was equivalent.
Sampling leaves boundary mutations outside the selected set unaudited.

The default Cargo baseline and the mixed binaries both passed 34 input
tests and 14 exact-apple-vectors tests. Each suite had two ignored cases.
The second input unit build using K engine/worker also passed 34 with
one ignored. It excludes the separate cost executable. It observed 19
worker operation codes. Forcing a false response in the deadline wrapper
failed the original leeway assertion. The scope is mixed execution only.

The runtime log contains 32 named input test threads plus exact.engine.
Two should-panic names include a suffix in libtest output. Removing
that display suffix fixes an initial count of 30. The other two tests
exercise suspended delivery directly through Loaded without entering
the input library. Nine dependent threads entered the K library.
The worker cases all made calls. For the kept URL case only registration
and construction were observed. No claim is made on URL stripping.
The trace check rejected removal of each of the 41 required function
names in turn. This tests observation completeness and does not prove
semantic dependence on each result.

The scratch adapter initially failed to compile when transport could
not find ../link_table.rs. The ignored cost target also uses
include_str! on engine/cost/fixtures/rows.contract. Both files are
now copied unchanged. A speculative metadata build before Cargo
finished reported `KeyError: 'contract'`. The regular path waits for
Cargo. The first Cargo artifact reader raised
`TypeError: '>=' not supported between instances of 'int' and 'str'`.
It now distinguishes a zero host debug profile from line-tables-only
target dependencies. A superseded comparison waiting on the old
Cargo lock was canceled before its linked run.

The alternate stock archive failed before any test ran, with E0603
(private Source) and E0107 (non-generic Registry) at
suspension_carrier_tests.rs:35. The default suite ignores the legacy
suspended interval and the macOS release instruction-cost measurement.
The dependent ignores two image identity replacement cases. Neither
a dedicated release run nor a native product configuration is covered.

The Node 24 aggregate repository gate reported `Gate exceeded its
60-second budget` and five failures including timeouts. The earlier
Node 22 run reported four failures in 60.70 seconds. The same four
components run separately on Node 24 passed all seven budget categories,
22 cap tests, issue format and the reference scan (299 LLP documents,
1,842 references in 36,174 files, zero errors or unchecked references).

## Steering pass

The initial audit checked both libraries and both generated suites. No
duplicate, unbound call, dynamic comparison, signed word slice or large
stack frame was present. Numeric f32 uses came from dependency types.
Measurement widths travel as bits. The output-mask parameter initially
named when produced LSR0013. A new token lifetime test collided with a
test for deadline identity and the compiler reported LSR0102. The
renamed test remains separate. Both generated programs now check for
collisions and signed slices before compiling. The shared branch changed
the worker mailbox and two adapter files. The byte comparison caught
that change and all three were copied from the new revision.

The session policy and its location storage and URL routine now live in
vendor/apple/session. The build stages them with the same indentation as
the other K inputs and checks the vendored originals byte for byte.
UTF-8 refusal precedes normalization. Empty opens use the root path. The
word loan grows on shortage. The million-case URL generator varies scheme,
slashes, dot segments, escapes, non-ASCII text, malformed UTF-8, query,
fragment and control bytes. It compares against the linked session crate.
The kept-open test now has to call ai_location on its own thread.

The optional command run uses the pin's two private Rust modules unchanged
in the reference executable. A deterministic engine and loaned metadata
supply completions, including both optional platform producers. The other
executable substitutes the same bodies as the mixed suite. The 512 traces
matched. Omitting call, drop, publish_host_commands, publish_haptics,
exact_worker_take_clipboard or exact_worker_take_haptics changed the
answer. The procedure compares callback bytes and order, checks that
callbacks can reacquire the lock and drains twice. All 40 default
kmutate faults on each controller were refused.

Update 5 arrived during this pass. The first verification of the shared
number module rejected eight cutpoints, starting with base_scale10.
At that point the installed checker was byte-identical to update 4's.
After the matching checker arrived, the original shared number module
verified. No gate or runtime check was disabled. The worker font
context release now uses the same K token disposition as a clock arm.
The projection checks cover an empty identifier and both count fields
one row beyond the actual storage.

The explicit ignored legacy wake test failed on the unmodified pin at
suspension_wake_tests.rs:120. It advanced six milliseconds and returned
Accepted on the next run. The assertion expects 17 and Idle. The source
queues an interval during suspension and the later read consumes it.
The separate no-default-features type errors remain. The stock build
with clipboard and haptics enabled passed 34 and ignored two.

The Node 24.18.0 aggregate gate timed out again, with four failures in
61.64 seconds. Its component commands passed separately. The budget
check inspected seven categories, caps passed 22 of 22 and the issue
format check passed. The reference scan checked 310 LLP documents,
2,089 references and 47,011 files with no errors or unchecked references.

## Instrumented worker and revised measurements

The updated worker dependency removed its Rust operation observer. The
first combined run executed the tests but the check rejected an empty
opcode set. A second run that had already imported the old reader was
stopped. Both observer files now come directly from engine/worker.
The mixed check recompiles the emitted fixture C with the worker's
counters at each ew definition. Other generated translation units link
alongside that object. The ordinary mixed build still links the compiler
archive without observation inside the generated C. Each run checks the
same unit names. The independent combined run recorded 23 operation
codes including internal effects and capacity checks.

A fresh deadline run on the update 5 compiler used nine pairs, each
with 500,000 calls. The columns are calls, Rust nanoseconds, K
nanoseconds and digest. Combined peak RSS was 1,949,696 bytes.
Variation on the shared machine prevents a reliable throughput claim.

```
500000 4509333 17805875 17700575094605021184
500000 77424709 110157667 17700575094605021184
500000 4514000 14932084 17700575094605021184
500000 9036458 15080750 17700575094605021184
500000 49694541 45739333 17700575094605021184
500000 17710500 11102125 17700575094605021184
500000 24668958 40709208 17700575094605021184
500000 89923708 5589334 17700575094605021184
500000 3348875 49778542 17700575094605021184
```

## Historical update 5 results

The full ./check.sh ran on macOS-27.2.1-arm64-arm-64bit with compiler 91ed8193
and rustc 1.100.1 (20ddd0171 2026-11-25). The main and companion suites passed 335 and
48 cases on optimized native, ASan/UBSan and Pilot. Wasm32 ran all
383. Lean approved 177/292 sites in the main library and 921/1597 in the
companion, leaving 115 and 676 runtime checks. The site totals include
shared code and changed with the added URL parser and controllers.

The linked deadline comparison matched 50 vectors. There were
291 other observations from private bodies with deterministic
completions. The linked fixture run matched 1,000,017 documents
(134,686 valid), 1,000,000 URLs, 1,000,000 field offsets, 1,000,000
image ranges and 24 debug encodings. The mutation run rejected
119 of 120 sampled faults. The remaining change at debug.lsrk line
74 is equivalent because a successful cursor already follows a
nonempty prefix. mutation-survivors.tsv records the argument.

Stock and mixed binaries passed 34 input and 14 dependent tests,
with two ignored in each. Of the passing cases, 32 input test threads
and 13 exact-apple-vectors threads entered K. Two input cases call
Loaded directly. The mixed worker run passed 34 unit tests with one
ignored and recorded 23 operation codes. The optional clipboard
and haptics build passed 34 unit tests with one ignored. Its Cargo
baseline includes the ignored cost executable. All 512 original and
mixed callback traces agreed, and every one of the six early returns
changed a trace. The separate forced arm refusal failed the leeway
assertion as required. Both archive configurations also matched all six
independent deadline identity results with a recorded K call.

The first update 5 integration attempt required ai_same_arm on the
concurrent worker thread. A run with a coalesced tap and timer failed
that assertion. In worker_tests.rs the second arm exists only if the
intermediate revision contains the tap without the tick. A separate
Rust executable now compares six arm pairs on each archive against
the stock library, with its own K call log. The first version cleared
the parent log and raised KeyError for INPUTS_CALL_LOG. The corrected
driver restores the previous log after each comparison. Both the
standalone integration run and the full run passed. The extra process
does not contribute to the count of test threads.

## Historical audit from the clean archive at 335a4d45

The full `./check.sh` passed on macOS-27.2.1-arm64-arm-64bit with compiler
`335a4d45` and rustc 1.100.1 (20ddd0171 2026-11-25). The archive came from
`02d440131`. Its 100 crate files kept the same contents and
modification times through the no-Rust build and the full run. The
driver writes only to scratch. The committed evidence was copied
separately after verification. Linux x86-64 execution remains unverified.

Optimized native, ASan/UBSan, Pilot and Wasm each passed 348 main and
54 companion cases. Lean approved 179/294 sites in the main library
and 921/1597 in the companion. The remaining 115 and 676 checks stay
active at runtime. The harness compared 291 isolated private
observations. Linked Rust matched 50 deadline vectors, 1,000,017 JSON documents
(134,686 accepted), one million each of URL, field and image inputs,
and 24 debug encodings. The private fixture parser still groups syntax
errors by class.

Stock and mixed builds both passed 34 input and 14 dependent tests,
with two ignored in each package. Successful K calls were logged on
32 and 13 test threads respectively. The other two input tests use
Loaded directly. The ordinary mixed run and the separate deadline
driver reached 54 local exports. The other 21 have no integration
claim. Two configurations matched the six independent deadline identity
checks. The deliberate arm refusal broke the leeway assertion as expected.

The paired K worker passed 34 unit tests with one ignored and logged
23 operation codes. The clipboard and haptics configuration passed 34
unit tests with one ignored. All 512 callback traces and eight poisoned
lock traces matched. Six of the eight reproduced the Rust panic before
publication. Two empty batches skipped the lock. The six entry bypasses
and the independent lock bypass all changed results.

The initial default sweep rejected 443 of 450 faults. The accepted
changes included a successful AppKit scroll, resetting recovery, geometry
failure and a missing module count. The new cases exercise all four.
The final sweep ran the default sample on each of 13 local implementation
files. It rejected 458 of 461 changes with no timeouts. The three
equivalent changes and their reasoning are in mutation-survivors.tsv.
The digit count and completed header cursor are positive on success.
The JSON reader has validated the string and reserved its maximum
decoded length before the checked decode.

The fresh sweep used the default kmutate limit and seed 1 in the
archive. For each local implementation file F the command was
`kmutate F --root . --run './check.sh mutant F' --seed 1 --out OUTPUT`.
The driver now retains the pin and raw reports in oracle/mutations.json.
It always checks the exact survivor sites and reruns a sweep on changed
inputs. To test reuse, changing the deadline vectors invalidated just
entries. Changing worker_lock invalidated both worker_lock and
worker_haptics. A change to the Wasm runner invalidated all 13 files.

The worker keeps the sorted node prefix across calls. Rust lends the
backing vector and stores opaque payloads. K updates the prefix in
place, including clearing a whole revision and applying removals before
insertions. The generated Rust bindings check slice lengths before
crossing the ABI. The caller now checks counts used to construct
projections, notices, cursors and observations. Boundary tests cover
an overflowing u64 queue sum and the effect of closure before growth.
No local K expression performs arithmetic on an f32 literal.

The latest deadline measurement used the same four columns as above.
The RSS number is the maximum reported by getrusage for children of
the benchmark driver, including build steps. These timings include
shared-host scheduling delays.

```
500000 85808666 4843334 17700575094605021184
500000 62007958 16679250 17700575094605021184
500000 12031916 52556000 17700575094605021184
500000 99017875 4864584 17700575094605021184
500000 23175834 118381958 17700575094605021184
500000 58638084 63835084 17700575094605021184
500000 57821250 151322875 17700575094605021184
500000 75396000 4834833 17700575094605021184
500000 48816416 49514083 17700575094605021184
Child peak RSS bytes 122912768
```

## Worker ownership and clock comparison

A lower-bound search and two shift loops replace BTreeMap in the worker.
The same typed K row carries a generation and sequence for edits, or one
or two f64 values for the scroll maps. The exchange table uses the key
only. K controls replacement, ordered deletion and the slot of the
foreign object. The caller still funds capacity and runs Rust drop glue.
Insertion and deletion can move a linear number of rows. The trace
compares every live edit row, both f64 bit patterns and recovered opaque
payloads against the independent ordered reference over 100,000 rounds.

The first special-value comparison failed at SharedClock::sample with
Rust +0.0 and K -0.0. The previous value could also be NaN in this
isolated comparison. A finite sample must replace it. The corrected
choice retains the negative sign on equal zeros only for two negative
operands. All 2,662 aligned or unaligned clock samples and 1,331 deadline
tuples matched. The axes include both zeros, both infinities, a NaN, a
subnormal and both finite extremes. The oracle compares non-NaNs by
bits and NaNs by class. Map rows also preserve the stored NaN bits.

The stock frame and module drivers use the original projection methods
from the pin. One driver supplies identifier visits and compares returned
names, epochs and Arc sharing. Another generates starts, replies, samples,
cancellations and drains with real CapabilityInfo values. Each runs
100,000 transitions. The carrier driver compares 50,000 batches with the
original receive_requests, including repeated tickets and independent
AppKit and module domains. Only the engine payloads are stand-ins.
The actual Swift provider, fonts and product session remain untested.

The isolated canvas executables exercise interval and seek clocks with
the original entries module and the real event and deadline types. The
driver supplies Session operations and records event bytes, f64 bits,
turns, settlement, callbacks and exact error text. Both clocks matched
4,184 traces. Skipping each available entry changed its trace. The
default Cargo build does not enable either canvas configuration.

## Update 7 replay

The previous compiler rejected a writable loan from a local record array.
Compiler 3214567e accepts the same probe. The stamp test now passes an
EaCapabilityInfo array directly to the actual admission and reply
functions. It checks exact capacity, a rejected third start, removal,
the surviving row and a non-consuming sample. The original Projection
methods also supply the four committed module vectors. These comparisons
and the typed native driver support rung 2 for this subset. No Swift
provider or live mailbox is exercised by that driver.

The first stamp sweep left four survivors. I added an exact three-word
live loan and a byte comparison of the entire stamp buffer on refusal.
The repeat caught the stronger bound and the missing early return. The
two remaining mutations relax a redundant precondition or repeat an
identity copy. In the map search a pivot one third of the way into the
remaining interval yields the same lower bound. All six equivalences,
including the three earlier parser and decimal cases, are recorded in
mutation-survivors.tsv. The combined 19 reports cover 689 sites, of
which 683 were refused. The 18 earlier reports retain their 335a4d45
pin. The edited stamp replay ran on 3214567e.

Both K libraries build without RUST_TREE. The main graph gained eight
Lean approvals, from 276/446 to 284/446. Its root accounts for 269/422.
The companion gained one in the shared text module, from 921/1597 to
922/1597. Runtime checks remain at 162 and 675 sites. The test driver
now requires version 2 JSON, successful exit, the exact entry path, a
complete entry and all expected test results. It gives each native test
executable one hour on the shared build host.

The final stock and mixed runs on 3214567e matched 34 active inputs
tests and 14 active dependent tests. Each package ignored two cases.
The ordinary log plus the separate identity driver observed 59 local
public functions. Thirty other public functions have no direct entry
trace in those runs. Calls inside K and isolated canvas evidence are
counted separately. The combined worker logged 23 operations. Both
that run and the optional clipboard and haptics run passed 34 and
ignored one. The generated documents, location, field, image, debug,
identity, producer and poison counts matched the earlier audit.

## Independent review and reader projection

The reviewer observed a target-dependent zero tie in the partial
worker clock. The first isolated reproduction returned positive zero
for raw +0 and last -0 under the x86-64 rule. After adding an architecture
argument, the K branch returns the last operand on x86-64 and intersects
the sign bits on AArch64. The Rust adapter passes only its compile target.
The optimized Rust probe and SharedClock comparisons run locally on
arm64. The other rule has explicit portable K cases and is also exercised
on the zero ties in the generated sample grid.

At aa4e82d684 the arrival and API types files had changed. Arrival
also required the clock validator. Scene types had the same Git object
as the vendored copy. The later integration at 9103dc16d5 added
apple_revision_loan. The newer vendor file is included in sweep hashes
even though this crate does not call it.

For worker_mac.rs the original Readers methods and the mixed version
now run against the pinned native scene types. The default scene build
omits WebViewSource, so the isolated driver builds exact-scene with
exact_native. Only webview_grant is scripted. Over 100,000 updates
the driver compares every requested node, every surviving document,
the start revision, source and generation, and the optional lookup.
It also checks the K index used for list placements with repeated keys.
The generic host payload array holds values in K-selected row order.
Native AppKit rendering and real engine grants still need an archive.

The latest check includes 353 main and 56 companion cases per target.
The main graph has 286 approvals among 448 sites including 271/424 at
the root. The companion graph has 922/1,597. The remaining checks stay
in the executable. The new module adds four public K functions covered
in isolation. There are 59 directly observed functions in the ordinary
integration and identity runs and 34 outside them.

The hash now covers the compiler and all vendor sources. Eight reports
measured before the Apple revision update were invalidated and measured
again. The final inventory has 20 reports on 3214567e, 716 faults and
710 refusals with six equivalent survivors. These measurements supersede
the older mixed-pin figures above. The substitution controls made 23
separate builds in addition to the bypass checks. All were detected.
