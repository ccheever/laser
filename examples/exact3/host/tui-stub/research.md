# TUI lead study

## Generation history

The oracle reuses reload_integration staging IDs and distinguishes duplicate
generations by immutable IBC contents. It also drives capacity 0, 1, 2,
3 and 8, wrapping, eviction and repeated empty pops. K selects the visible,
overwritten and retired slots. The adapter lends the three words and holds
the reference-counted artifacts. Rust still owns the Arc implementation
and allocation of the slot backing store. Neither example tree needed to
be copied. The design follows the reservation and release discipline of
directory and layout_graph with a dense circular array.

Primary baseline before measuring is 200,000 pushes, one current view per
push and one rollback every fourth push at capacity eight. Both versions
clone the same sized Arc payloads and checksum the same results. Compile
the reference package and driver with opt-level 3 and K with --release.
Measure nine triples of warmed wall time, rotating arm order and using
a second stock run as a noise control. Record child peak RSS with wait4,
including startup. Compare medians and the paired range. The cost includes
the native call boundary. Neither memory nor timing isolates the compiler,
and the session workload remains unmeasured.

The initial isolated ring replay passed six tests on the three arms and
Wasm. The 40-condition kmutate sample refused 39. The equivalent clamp
is in mutation-survivors.tsv. The linked oracle remains the gate for
the committed results. All outputs live under the supplied target and
cache directories. The Rust checkout lacks git metadata, so Exact3
identity comes from EXACT3_PIN. K_PIN and rustc --version are recorded
at run time.

The linked unmodified package supplied 250 matching operations. The
six tests passed all three arms and Wasm, and both deliberate mutations
failed. Lean approved 10 of 21 production sites. Checks stay live on
the other 11.

The initial ring baseline at b71af7c28 ran on Linux x86-64.
The median K arm took 11.602 ms versus 9.334 ms for stock and 11.055 ms
for the second stock arm. The paired K changes ranged from −43.36% to
+139.39%. All child high water marks were 12 MiB, which can include
the launching process. These measurements are too noisy to establish
parity or isolate the cost of the ring. Keep shipping Rust.

## Wake pipe

The private module is compiled verbatim against a scripted rustix boundary.
Real owned descriptors exercise Rust drop. The trace observes both flag
reads and writes, including preserved bits, nonblocking setup failures,
a signal byte of one, capacity 256, short and full reads, EOF, interruption,
would-block and broken pipe. The trace checks the externally issued
operations. The private K checks and replay also require reverse release
after failed setup and field order on normal drop. The closure order itself
is a K expectation until observed independently. No pending cursor or flag
is shared between threads. The operation and previous result are sufficient
to resume. The OS owns file descriptors. The adapter only invokes the
requested calls and retains opaque descriptors and the first OS error.

The mixed archive passed the stock default suite and the identical tests
with both generation and wake adapters. The wake probe added 26 traces.
A first 40-fault wake run refused 39. Deleting the op 9 check returned
the same final error through the default branch. The redundant check
was removed. Mixed tests cannot establish the absent dependent gate.

## Reload text

K parses phases, trims and validates overlay modes, formats Rust Debug
errors and one-line diagnostics, and chooses the compiled-in profile.
The default profile is linked against Rust. The net and SQLite combinations
are K branch checks. Text uses base snapshot 006, grants helpers and
plan/kernel-helpers debug and type sources unchanged. The grants SHA
file provides the hex alphabet. The debug oracle regenerates the escape
boundaries with the pinned compiler. These private dependencies require
a scratch join. No temporary provider was needed.

One million seeded inputs per parser included 365,089 malformed UTF-8
inputs rejected at the byte boundary. Rust takes str, so the comparator
there is from_utf8. There were 604,948 exact overlay refusal strings among
the valid inputs. All 36 tests passed each arm and Wasm, and 11 explicit
mutations failed. Both default integration runs passed 15 cases. The
revised wake controller refused 40 of 40 kmutate seeds. The label adapter
preserves the static return lifetime by interning immutable K output once
per code and checking every subsequent result at runtime.

## Kernel metrics

K chooses atomic write order, preserves the last sample across VM
activation, preserves generation and latency on a fault and clears both
on AOT activation. The host executes the requested atomic stores, locks
the error field, and lends storage. K finds the ordered key, shifts name
bytes and endpoints and returns the insertion slot. The adapter holds
Arc entries, locks the registry and materializes snapshots. It still
selects relaxed versus release ordering for the sample store. Converting
the two u32 halves separately preserves rounding on u64 to f64.
K matched registry order, duplicate handles by key, and sample bits
including u64::MAX. No concurrent interleaving equivalence claim.
All 40 tests passed each arm and Wasm, with 15 explicit refusals, 375
Lean approvals and 186 residual sites in the combined library. Both
default suites passed 15 cases. Labels refused all 40 kmutate seeds.

## Reload session

The stock VM traces execute 35 steps with hot reload enabled and the
same 35 disabled. They record visible and status generations, accumulated
callback digits, event identity and request IDs. Both invocations of
the linked harvest agree. Repeated disposal, abort, timer cancellation
and a later commit exercise the detached root order. TuiEvent imports
from types.lsrk in a native sibling check. A scratch join combines the
private Plan and grants helpers and emitted archive. No record fork.

K owns the generation projections, callback admission, ticket counter,
state-bag decision, timer disposition and ordering of detached roots.
The VM binding still owns the GC, object construction, native calls,
promise settlement and errors. The host lends the per-class backing
vectors and applies the permutation before calling any callback.
The trace has no allocation failure injection inside the VM.
All 43 tests passed on three arms and Wasm, 20 explicit mutations
failed and both 15-case default integration suites passed.

In the first metrics mutation run the changed loop condition failed to
terminate. Stopping it left no report. A counted search with the natural
32-comparison u32 bound refused 39 of 40. The equality change has no
effect after an equality return. Hot session mutations refused 40 of 40.

## Object fields and call audit

The linked VM enumerated API, status, result, metric and diagnostic
objects. All 16 combinations of missing diagnostic properties agree.
K picks field order, names, VM opcodes and optional fields. Rust still
converts operands, allocates VM objects and handles VM exceptions.
The real pipe probe checks descriptor flags, wake, read and drain in
addition to the scripted rustix traces.

The combined library passed 45 tests on each of four targets, 611
vector assertions and 22 explicit mutation refusals. Lean approved 445
sites with 200 residual. The default 15 tests and linked probe together
returned from all 18 K exports. Instrumentation is in the scratch copy
of emitted bindings, immediately after successful completion. The
unmodified stock substitution produced no such evidence and failed the
call gate. Removing any one member from the collected set also failed
it. The audit establishes export use. Some Rust bodies remain live.
One of 40 shape mutants read the longest table unconditionally. The
unused read is in bounds and overwritten before publication.

## Delivered status

The session lends a ten-word TuiStatus projection to K. K validates
incoming fields before any write, initializes the default, advances the
visible generation and applies the two runtime settings. The VM's
setAutoReload treats zero and the empty string as enabled. The adapter
passes primitive tags and borrows the error payload separately. It reads
the published settings back for the event. K also distinguishes a
relaxed latency store from the release store during reset. The original
Rust 2024 harvest build printed the following diagnostic.

    error: expected identifier, found reserved keyword `gen`

Renaming the binding generation resolved it.
All 47 tests passed per arm and Wasm, with 625 assertions, 25 explicit
faults refused, 464 Lean approvals and 200 residual sites. Both default
integration runs passed 15 cases.

## Observed cleanup and skipped calls

The private wake probe now also instruments the descriptor boundary.
Wrapping the live descriptor in a recording Drop observes the real
field and local drop order of the unchanged source. Initial compilation
printed `error[E0433]: cannot find ops in std` in the test double.
Importing the trait from core fixed the double. The traces confirmed
write then read on failed setup and read then write on normal drop.

The VM probe reports all eight state-bag decisions and checks exceptions
with a subsequent read. The combined check passed 48 tests per arm and
Wasm with 675 vector assertions, 25 explicit mutations refused and 15
tests per integration run. Each of the 19 generated binding entries was
also bypassed separately in a fresh process with an early Rust return.
Only the runtime call gate distinguished three substitutions, for the
read descriptor, default profile and timer clear. Both mock clear
functions originally had the same effect. A subsequent check needs to
distinguish their effects, in addition to the direct K decision tests.

Each mock clear function now checks that it received its own timer ID.
Bypassing tui_hot_timer changes the callback digits, and the differential
rejects this directly. The default profile and raw descriptor still need
the explicit call gate. Rust and mixed suites agree by test name. Cargo
metadata confirms an empty list of reverse dependencies. Across the first
seven modules kmutate refused 277 of 280 changes. The raw changes and
the arguments for three equivalent programs are in the two mutation TSVs.

## JS admission and handoff

The stock VM supplies rejection messages for missing state initializers,
invalid callback values, overlay string conversion, and disabled apply,
rollback and reset promises. It also supplies both kernel mode names.
Non-callable objects can pass an object-tag check. A later attempted
call can still throw. Rust retains VM calls, coercion, exception objects,
OOM handling, promise mechanics, aggregate construction, locks, memory
allocation, cancellation effects and some dispatch in the scratch adapter.
No stand-in implementation of another Exact3 crate was used.

The combined archive including dependencies has 475 approved and 200
residual Lean sites. All 50 tests passed on native O3, native ASan/UBSan,
Pilot and Wasm. There are 690 generated vector assertions including 26
pipe histories. Both parsers matched one million inputs each. The 28
explicit K changes all failed tests. The eight kmutate jobs refused 317
of 320 changes with no timeouts. The three equivalent comparisons or
reads are documented in mutation-survivors.tsv. The extra three outcomes
are not counted as refusals.

The unmodified default suite passed all 15 named tests in both builds.
The linked harvest reached all 21 TUI entry points and the check detected
each early return. The default profile and raw descriptor require the
call gate because returning the stock value can still give matching
answers. The stock reference has no dependent Cargo package. The mixed
adapter is unsuitable for a claim of full body replacement. The lead
claims differential evidence only for the rows in coverage.csv.

## Joining owners on compiler update 3

The first inventory check printed `AssertionError: surface` between
claiming the group and publishing its directory. Publishing the interface
and coverage fixed it. All 20 frozen declarations passed by value through
two consumers on native O3, native ASan/UBSan, Pilot and Wasm. Each test
initializes and checks every field. The archive now imports the sibling
declarations directly. The root ABI module and vendored private helpers
still need a join. An experiment concatenating a consumer after a helper
printed `K line 230: imports require a native K project or a script entry`.
Place imports before any body. The separate joined library and all
previous replay and integration checks passed with the imported records.

## Integration on compiler update 4

At the first update 4 pass the lead owned reload and surface. Both
groups shared one scratch Rust package. The other five groups had
ready interfaces.
All 20 record imports still pass on all four arms. The two minimal
helper import and ABI binding experiments in BLOCKERS.md were rerun
against this pin. The non-public function remains inaccessible, and
only the entry function appears in the generated Rust binding although
both symbols are present in the archive. No record required a layout
change. The root check verifies every published Rust path and the order
of lead production modules, invokes landed checks and builds one joint
archive including the lead modules.

See [surface/research.md](surface/research.md) for the frame, conversion,
session and property probes. The surface owner added 223 assertions
and five implementation files. K can now own a per-call Plan writer
arena on Wasm as well as native. With these modules Lean approved 922
sites and kept 400 runtime checks. All 76 tests passed on each arm and
Wasm with no Pilot exhaustion. No other group or shared type request
had landed at 3b5476346.

## Renewed ring measurement

The [raw results](bench.csv) from compiler update 4 use the same
200,000-push workload and rotating order. Medians were 5.774 ms for
stock Rust, 5.493 ms for the second Rust arm and 6.632 ms for K.
Paired K changes ranged from −7.15% to +36.37%. Every child reached
14,942,208 bytes of peak RSS. The checksum was 25,001,850,000 for
all 27 samples. Process high water marks include startup and do not
measure the size of the ring. The ring module did not change when the
argument decoder was added. This timing says nothing about VM latency.

## Incoming wire and the two-group check

[Surface results](surface/research.md) now include the unchanged Plan
value decoder and 28 incoming argument cases. The root check ran 78
tests per K arm including Wasm, 941 assertions and 55 explicit single
faults. The Pilot reported zero fuel exhaustions. Each parser or
option stream matched one million generated inputs. All 22 vendored
files matched their providers. The joined and runtime archives each
have 1,272 Lean approvals and 504 residual checks. The widened check
for text capacity adds one runtime check compared with the earlier
two-comparison draft. Preserving the exact-fit behavior is covered by
poisoning the output and comparing it after a retry.

Each of the 14 implementation files has 40 mutation samples, with 553
refusals and seven documented equivalents. None timed out in these
runs. Integration reached 29 exports through the original 15 tests.
The adapted probe matched 689 assertions and reached all 32 exports.
The 32 early-return controls produced 19 process failures, 11 changed
answers and two missing K calls. Cargo metadata still shows zero
dependents. These checks support differential evidence only.

## Seven-group integration on compiler update 4

No group directory arrived from another lane. The lead took each of
the remaining five rows in dependency order, preserving the published
paths and frozen declarations. The root check now rejects a missing
coverage table, a duplicate path, incorrect source length or missing
implementation. It compares all 19 source and test paths with the
Rust checkout. The joint library builds without that checkout through
./check.sh k. The crate and five group builds use the same installed
compiler. All reported pins come from evidence.json.

### Observations and limits

* [Serve](serve/research.md) records normalizations, reservations,
  replacements and retries. The live listener and VM remain untested.
* [Kernel](kernel/research.md) covers numeric dispatch, growth and
  slow frames. Matching one dispatch does not verify GC root safety.
* [Build](build/research.md) tests lengths, names and CLI constraints.
  JSON errors, child lifetimes and executable packing remain Rust.
* [Worker](worker/research.md) covers per-source completion and dirty
  state. The map, locks and ticket identity still live in Rust. The
  adapter rebuilds the delivery list from borrowed source names and
  can allocate more Strings than the original. The private oracle
  uses deterministic scheduling.
* [Driver](driver/research.md) covers the priority of staging, commit,
  rollback, success and timer requests. The oracle replaces VM effects
  with effect codes. The executable parser accepts 64-bit dimensions.

Each new library takes scalar or borrowed slice arguments. K changes
only the supplied state columns and output regions. The Rust host
continues to allocate retained buffers, heap handles and transaction
payloads. No unmeasured improvement in time or memory is assumed.
The ring remains the timed baseline. Neither it nor a replay of
private functions measures the new worker, renderer or end-to-end
input latency. Keep the existing runtime pending full replacement
and a matched integrated comparison.

### Reproducing integration failures

Starting a group while the previous check enumerated directories
gave `FileNotFoundError: [Errno 2] No such file or directory:
'oracle/probe.rs'`. An isolated snapshot initially gave the same
error for `../../host/terminal/color.lsrk`. The build and worker
commits were then tested from their own snapshots with the unchanged
providers visible. Both passed 15 original tests twice. The final
root check uses the complete checkout. The driver vector generator
emitted `driver/oracle/vectors.txt:380: new blank line at EOF.`
Removing the surplus separator and rerunning the harvest fixed it.

The five new groups contribute 61 cases per target and 1,697
assertions. Counting each generated comparison by operation yields
eleven million additional comparisons. The private probes check the
K result against the extracted Rust code at run time, with an
individual early return for each export in a separate process. A
linked probe is stronger than replay alone for detecting an unused
binding. It cannot show that the entire original host was replaced.
The suite therefore makes no claim to a fully replayed test file.

### Runtime evidence on update 4

The 15 original default tests passed in both packages. They reached
40 of the 51 exports in the joined library. The remaining calls were
tui_build_embed, tui_build_options, tui_driver_deadline, tui_driver_dims,
tui_driver_inline, tui_kernel_mode, tui_serve_admit, tui_serve_name,
tui_serve_step, tui_surface_mount and tui_wake_fd. These have probe
coverage only. The union of the recorded probe calls equals the joined
export list. All 51 early-return controls were rejected. The metadata
query found zero dependents, so rung 3 remains unclaimed.

## Ownership across groups on compiler update 6

The starting inventory in commit 7ad6953884 had 13 partial sources
with 11,331 lines. Sort the seams by the sum of unique consumer line
counts within each seam. One consumer can use several owners. Summing
across seams would overstate the size. SEAMS.tsv retains the baseline
to keep the priority order reproducible. Coverage records current work.

### First consumer

Shared text was needed by every partial source. TuiText holds a role,
start and length. Publishing a new row appends bytes before the row.
Updating a row appends the replacement before changing the range.
A failed append can consume arena space until the next reset. An older
copied descriptor still reads the same bytes. This makes the failure
and snapshot behavior testable without a native string or pointer.

The policy builder stores host and origin membership in those rows.
Repeated names remain valid and lookup is linear. K publishes an opaque
table with the allow flag. The serve adapter provides argument bytes
and the displayed address. K selects the next operation, interprets
completions, checks typed views and sequences temporary root release.
The retained Ibex heap is the implementation of the requested effects.
The first consumer completes serve_js/helpers.rs, 248 lines. Serving
an actual connection also needs the listener, VM and transport owners.

The native probe keeps both helper modules in the same binary. One
uses the original SecurityPolicy and original helpers. One uses the
joined bindings. The 88 observations agree, including error and
cleanup paths. A million generated policy inputs include Unicode,
varying ports, both IP families and absent fields. Eight entry points
including the receive decoder were individually bypassed and then
allowed to return before replacing their answers. All 16 controls
failed. In the wake probe the FD replacement uses an open blocking
/dev/null on descriptor zero. Both wake answers failed substitution.

### Publishing the other owners

TuiArtifact holds versioned plan and bytecode references. A presence
mask distinguishes an absent part from a zero-length part. On receive,
K constructs the row and hands back the initialized range lengths,
bytes and mask. The Rust decoder still uses serde for WireHeader and
WireDiag. See build/research.md for the two million linked comparisons,
the allocation refusal and the copy cost. This step adopts the payload
interface and leaves ipc.rs partial.

The other 60 modules expose typed rows with a session identifier and
a token. Newest-first lookup and checked edits are defined on one
borrowed arena. Seven callback owners convert a stored tag to a private
sum, select a request by match and use a named predicate for target
admission. These tests cover identity, transfer of row values, refusal
and routing. They supply no evidence that a GC, socket, compiler or
runtime now executes those requests in K. External providers retain
their own layouts. See NEEDS.md for the unresolved calls.

The root check imports all the owners into the seven-group test graph
and independently rebuilds each sibling contract. Each publication
ran ./check.sh seam, retaining results only on exact input and pin
matches. The complete package run followed the series. ./check.sh
prefixes replays each successive set of sibling imports. These repeated
cases are excluded from the distinct suite counts.

### Misses and tooling

The initial combined text project had three files named text.lsrk.
The compiler emitted `[LSR0102] unknown K function base_compare` and
`[LSR0102] duplicate constant gr_NONE`. Distinct scratch filenames
preserve both providers. A separate input array resolved
`[LSR1003] aliasing conflict on ends`. The first standalone helper
link reported `rust-lld: error: undefined symbol: laser_tui_policy_has`.
Explicitly linking the joined archive made the private example
independent of an unused Rust library reference.

The first text sample gave `34 refused, 0 timed out, 6 SURVIVED`.
The original additional length guard duplicated the arena's checked
push, with no executable near-4-GiB test. The owner now handles each
failed push and checks refusal during a real bounded edit. The repeat
refused 40 of 40. The first policy sample gave
`35 refused, 0 timed out, 5 SURVIVED`. Bounded name buffers, full rows
and an empty authority test resolved four. The extra loop iteration
at end of input returns the same false result before reading. That
equivalence remains in shared/mutation-survivors.tsv.

The valid-input tests alone missed 59 weakened edit preconditions.
The extra probe compares the original contract refusal with the bounds
failure from the changed code. It requires the named diagnostic and
both native codes. The original kmutate verdicts remain in the sample
files. In all, 1,692 of 1,752 changes in new files were refused on the
first pass of the final samples and another 59 on the boundary probe.
Only the policy equivalent remains. No timeout counted as a refusal.
The 760 earlier samples remain on their original pin.

A publication attempt failed with `Unable to create .../.git/index.lock:
File exists`. Retrying after the other Git command released its lock
resumed at the first unpublished commit. The tree retained the emitted
rows. The publication did not modify a frozen record or vendor source.

### Integrated result

The remaining 12 partial sources total 11,083 lines. The 15 default
tests passed against the original and the adapted implementation.
They reached 41 of the 57 exports. The union of the seven groups'
linked probes and the additional helper calls covers all 57. See
evidence.json for the successful entries and the negative controls.
The full graph has 78 new tests on each of the three native and
interpreter arms and on Wasm. All 20 original descriptor imports
still round-trip.

The update 6 ring rerun kept the existing workload of 200,000 pushes
per trial. Across nine triples the medians were 5.127 ms Rust,
5.378 ms repeated Rust and 7.090 ms K. The peak reported by wait4
was 16,515,072 bytes in all trials. K was slower by 23.06% to
53.87% in the paired trials. The payload-only experiment in
build/research.md showed a larger copy cost. Neither measurement
covers an integrated terminal session. No shipping runtime changed.

### Cumulative publication checks

The 62 successive import graphs in shared/prefixes.json passed 2,300
case executions per arm counting repetitions. The final set has 70
cases. Recomputing each graph from the typed siblings, type file and
combined tests matched every digest and count. The first auxiliary
audit resolved an old scratch inventory generator as the seams module
and raised `KeyError: 'helpers'`. Repeating it with Python's safe path
option and only the repository oracle directory on PYTHONPATH loaded
the intended checker. The committed check invokes that file directly.

## Compiler update 7 and the crate facade

The lead kept reload. All six remaining groups are ready and open.
The 63 published interfaces already cover their required shared types.
Base snapshot 007 supplies table.lsrk. The refreshed image and surface
providers share TermKey. Join the defining file once, eliding only its
imports in scratch. The update 7 test reader requires every expected
entry to complete and verifies the counts against individual test
statuses. Negative tests must also complete and report a failing test.

The original lib.rs is declarative. K now produces a visibility and
path manifest for a Unix, dev and builder feature vector. The scratch
binding only renders declarations and cfg syntax. It gets no names or
gate decisions from Rust. In the separate oracle, rustc evaluates the
original gates with a synthetic Unix switch to reach both platforms.
The eight projections agree, including private wake and public
reexports. The standalone K replay and Wasm runner passed eight
tests. Both skipping the K call and replacing its returned size
produced empty manifests that failed comparison. All 20 available
mutations were refused. There is no runtime cost in application code.
Native K consumers still import from the defining module.

### Release and cancellation

The command frame in retire.lsrk directs root release, listener
deletion, callback invocation and error continuation, timer cancellation
and Promise settlement. The host borrows objects only for an action.
A detached root stays live until an explicit unpin command. The first
adapter compile reported Rust E0308, expected bool, found (). Unpin
returns a flag. The command discards it after performing the effect.

Five new native, Pilot and Wasm trace cases cover unknown and stale
requests, absent roots, allocation failures and exception continuation.
All 40 sampled changes failed. The private live comparison ran the
original and adapted reload modules against Ibex and matched the full
harvest. It also checked a removed listener, two replays of the same
generation, a repeated settlement and thrown callbacks in each role.
The visible effect sequence was 1234 and all three errors were logged.

### Setup

boot.lsrk selects the hot module, roots, field construction, optional
attachment to an existing global TUI object and the session publication
point. Timer installations use the shared timer hook tags. A separate
command updates the staging flag even if no hot context exists. The
visible-only path never touches that flag. Four additional tests and
40 mutations passed on the same live differential baseline. The first
test expression mixed a shift and inequality. LSR0010 required explicit
parentheses around the shift.

### Native callbacks

Six new cases cover the continuation protocol for all fourteen native
methods, including a disabled session, missing timer targets and invalid
listener indices. The adapted VM matched the stock byte trace including
native_errors and the retirement probes. The mutation sweep rejected 39
of 40 edits. Changing the partition at action 10 sends that value to the
other function. Both return zero there for all arguments. The ledger
records that equivalence and the check rejects any additional survivor.

### Diagnostic loans, snapshot reads and failure paths

The adapter now starts from a list of ABI declarations. No function from
the original reload.rs is copied. The diagnostic owner creates text spans
in field order, builds a nested TuiReloadDiagnosticRow and only publishes
the descriptor and bytes after every reservation succeeds. tui_pin owns
the keys for later compaction and rejects duplicate promise tickets.
The same K array loop constructs diagnostics and reset slots. A separate
cursor orders metric reads under the registry lock and the VM text
writer handles allocation diagnostics, name suffixes and thrown reports.

The live package matched the original 148,930-byte harvest. Replacing the
default crypto profile with zero originally yielded identical answers.
The control now returns the sqlite tag and observes the difference.
All 28 reload.rs exports rejected both skipping the call and replacing
its returned value. The renderer for lib.rs runs on constant feature
sets. The wake probe uses a private child for descriptor replacement.
The new helpers and probes are excluded from the ownership totals.

The first snapshot sweep accepted a redundant name read on every field.
A new test clears the copied name and requires that later reads leave it
cleared. All 40 snapshot mutations then failed. All 40 VM failure-text
mutations failed. The initial loan sweep missed span allocation failure.
Separating work credit from destination capacity exposed a second gap
when the output length check was removed. The replay now checks each
failure independently, including a zero-length destination.
All 40 sampled diagnostic and root mutations then failed.

### Integrated verification on update 7

The focused controller suite passed 33 tests per K arm. The joined
program passed 111 per arm including Wasm, with identical entry sources
when the Rust tree was unset. All 62 incremental graphs matched their
digests. The 2,300 cumulative cases repeat earlier tests and are excluded
from the reported total. The original stock and adapted default test
lists matched with 15 cases each. They reached 49 of 67 exports. Other
probes cover the balance. All 67 skip controls and 39 substitutions were
detected. The offline metadata query still reports no dependent.

The complete release archive had 1,667 Lean approvals and 661 residual
checks. Of 74 comparable approval counts, seven rose and none fell.
The repository budget and reference scans passed. The six other group
directories already exist with independent checks and coverage rows.
They remain available for staffing in GROUPS.tsv order.

The ring benchmark ran nine optimized triples of 200,000 pushes.
Median wall times were 5.049 ms for Rust, 5.259 ms for repeated Rust
and 8.027 ms for K. All arms reported 16,515,072 bytes peak RSS.
The K median was 59.0% higher than the Rust median. All 27 runs
produced checksum 25001850000. See bench.csv.

## Surface and wire on update 7

The lead took the surface row after the shared inventory was complete.
The worker depends on its terminal and Plan interfaces. Origin had the
lead's earlier partial implementation and no competing changes or
request for a shared declaration. The integration at aa4e82d684 added
NumAction to exact-num. A byte comparison stopped the first run at
`AssertionError: vendor/num/records.lsrk`. The updated file and the
other five number formatting sources are unchanged provider copies.
The combination uses the shortest Debug decimal mode and the existing
Plan string escaping code. No new local codec substitutes for a provider.

The surface installation script now retains only the original imports
and two method constants. Setup, generation and typed frame requests
run through the named controllers in surface/order. A listener retains
a K-produced byte loan, a two-word header and its VM slot. Empty keys
and capability listeners follow different lookup requests. The event
cursor saves the listener count before calling JS. Reentrant additions
wait for a subsequent notification. The private VM tests compare
listener throws, removals, calls during staging and generation cleanup.

The wire traversal uses a six-word continuation in each active call.
The K parent selects the next field, decorates a failure and releases
the saved root. The batch cursor retains earlier successful arguments
until the last conversion or the first failure. The linked example
compares full diagnostic strings and root counts with stock. All 24
surface and wire exports rejected skipping and result substitution.
See surface/research.md for the traces, faults and measurements.

The combined run passed 133 cases per arm, including 22 additional
surface controllers and 33 reload cases. The source of both the joined
library and its test program compared byte for byte with the independent
build that had no Rust tree. The joined archive gained 432 approvals
and 189 residual sites over the earlier update 7 archive. The original
library count held steady. Recomputing all 62 cumulative source digests
matched shared/prefixes.json. The 20 original descriptors still import
unchanged. All 30 provider sources passed the byte check. Ten of the
63 published interfaces have direct consumers in these production paths.

The 15 default Cargo tests exercised 61 of 80 exports after adaptation.
All probes together reached every export. They detected 63 independent
result substitutions. The two TCP tests remain excluded. Offline
metadata still lists no dependent of the package. The other five group
directories retain the provider requirements listed in BLOCKERS.md.

### Verifying a mutation result before reuse

A full run first regenerates stock answers and matches the committed
vectors. For each of 19 K files the check compares the
implementation, joined provider code, tests, edits, scripts, host,
compiler and Rust pins with the previous record. A recorded failure
must have a matching edit and an exit status of one from a completed
K test. An invalidated or rejected entry cannot produce this record.
Each missing record is regenerated by testing only that file's replay.
The controls which actually link the Rust package still run each time.

A second serve run skipped exactly five recorded test failures. The
positive arms, 210 vector assertions and three million generated
comparisons agreed. In a separate scratch probe, changing joined code,
tests, compiler pin, the shared descriptor hash, a trial exit status
or the number of trials forced fresh checks. All 82 explicit faults
matched their recorded inputs on independent verification.

The controller kmutate commands already target one K project and fixed
answers without invoking Cargo. The 15 saved projects matched their
reconstructed source, tests and imports byte for byte. The two
samples.json files bind those inputs, runner and verdicts to update 7.
All 320 surface samples were refused. Reload had 259 refusals and
one equivalent change at the unreachable continuation 10. Historical
samples from earlier compiler versions are reported separately.

### Surface measurements

Surface used nine triples of 20,000 operations. Each child started a
fresh VM. All checksums and retained root counts agreed. Times are
medians in milliseconds. Each range compares paired samples against
the first Rust run. RSS is median peak bytes in the same arm order.

| Workload | Rust | Rust repeat | K | K/Rust medians | K/Rust range | Repeat/Rust range | Peak RSS |
| --- | ---: | ---: | ---: | ---: | --- | --- | --- |
| resize | 26.527 | 29.013 | 46.039 | 1.74 | 0.83 to 5.65 | 0.49 to 2.20 | 22,806,528 / 22,806,528 / 22,806,528 |
| wire | 127.816 | 172.043 | 165.002 | 1.29 | 0.30 to 2.02 | 0.73 to 1.57 | 22,806,528 / 22,806,528 / 22,806,528 |

The measurements include VM work and API crossings. Shared-host
scheduling produced wide ranges even between Rust runs. Treat the
higher K medians as observations on this host. Process RSS includes
initialization and cannot isolate per-call allocation. Raw samples are
in surface/bench.csv.

## Serving without a listener on update 7

The lead claimed serve in a separate commit after the shared publication
and an origin check. See serve/research.md for the queue trace, the
default VM calls and the net profile channel comparison. The joined
archive imports five more of the existing sibling declarations without
editing the frozen file. A shared table still needs a host handle for
each actual VM root, sender, queued buffer or atomic.

### Focused mutation commands

All kmutate entry points now use oracle/sweep.py. The fast command
builds the file's own fixed K test project. The run command uses that
same replay and the Wasm comparison. Both stages short-circuit. Each
pass caps the sample at 40 and the jobs at two. No Rust build, generated
stream or other group's test is part of these commands. The controller
receipts retain the exact joined bytes and runner command. The new
receipts include the staged launcher and Node runner hashes too.
Calling the three controller launchers on current inputs only verifies
their saved receipts. Earlier samples retain their actual command.

The positive combined run at a08e0fc12f verified all 82 prior explicit
refusals. For that replay the unchanged executable paths exclude
oracle/owner.py's optional mutate function and oracle/groups.py's
combined build function joined. The separate row check excludes
shared/oracle/rows.py's optional renew function. The three files
changed only inside those functions. To avoid repeating unchanged
faults I compared the old and new files byte for byte with precisely
that top-level function removed (Python AST lineno through end_lineno,
including its own last line). Their SHA-256 digests after exclusion
were identical on both sides.

| Script | Excluded function | SHA-256 of all remaining bytes |
| --- | --- | --- |
| oracle/owner.py | mutate | b99840616c591d1ce3eddc2d9579275a4fb0936a22b4cba6b02b59f37ad607cd |
| oracle/groups.py | joined | 86d32fa6b48c2d519a3dd8f7c997c0971d21c95f5142619c3aee56750d10a0ba |
| shared/oracle/rows.py | renew | afdf2f796e3544535bea0553703f1e06dd1315f5fd396fa0aed3596e0b91ada8 |

I verified the prior full digests against that commit before updating
the two script references in the five group receipts and recomputing
the 61 contract input digests. Source, tests, K dependencies, sample
tables, recorded edits, commands and verdicts are unchanged. The updated
receipts again passed the existing whole-file verifier. The original
receipts remain in a08e0fc12f. These are reused results. The only fresh
samples for this change are credit, inert and lifecycle.

### Combined result after serve

The 03:58 UTC integration tip matched aa4e82d684. All seven group
checks, shared contracts and the joined comparison passed. The joined
archive gained 81 approvals and 13 residual sites over the surface
archive. The two K-only release builds matched the combined build
without needing Rust sources. The final archive has 84 exports. The
15 unmodified default tests exercised 63 of them through K and the
probes covered the rest. The first independent set count failed at
`len(set(...)) == 68`. Both helper and VM harvest probes substitute
tui_surface_mount. The 68 substitution trials therefore cover 67
different functions. The prior 63 trials covered 62 distinct functions.

The combined count is 280 tests per arm including 141 joined cases.
The independent tally matched 2,646 vector assertions, 22 million
generated comparisons, all 82 cached explicit refusals, 61 sibling
contract digests, 62 cumulative graphs and 18 controller samples.
The three added serve implementations refused 120 of 120 fast-stage
faults. The queue timing in serve/bench.csv includes host overhead.
See REPORT.md for coverage and the operations that still block rung 3.

## Fleet build on update 7

The original `./check.sh build` on aa4e82d684f printed the usage
line. The existing k path builds a Unicode reference with rustc and
runs the shared record and combined tests. The new build command
stages production K using the same dependency lists, group inventory,
order reader and import merger. An order file can describe just the
group's private probe, so all additional production controllers at
the group root are included once. The shared catalog also covers
modules with no consumer. The two compiler limits and the scratch
visibility change are documented under Friction in BLOCKERS.md.

I made a local clone of port/exact3 at aa4e82d684f and copied in
only check.sh and oracle/build.py. A second clone was fast-forwarded
locally to c82460b8af. Both sparse checkouts contained only this crate.
For each I used a fresh compiler cache and output directory, removed
the Rust and lane paths from the build environment and put recording
wrappers on PATH. The wrappers refused Rust, Cargo, Node, kmutate and
any Laser operation except a release build with Lean. Each log contained
exactly two builds of the same joined.lsrk. The second checkout was
clean before and after the command.

| Input | Seconds | K files | Functions | Records | Lean approved per target | Residual per target | Native archive bytes | Wasm bytes |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| aa4e82d684f with the two build files | 9.526 | 116 | 569 | 219 | 1,864 | 707 | 304,264 | 257,876 |
| c82460b8af | 13.026 | 133 | 642 | 228 | 2,348 | 899 | 389,418 | 300,796 |

After the build I compared function and record name counts with all
production sources, including vendored K, and checked that no test
function was present. A separate inspection using nm and WebAssembly.Module.exports
found every declared ABI export in both artifacts. The earlier graph
had 122 such exports including 57 TUI bindings. The lane graph has 149
including 84 TUI bindings. Forcing exit 69 on native64 stopped after
one invocation. Forcing it on wasm32 stopped after two. The root
returned 69 both times. These checks are external to build mode.

The full combined run passed all seven groups on the same pin and
left the evidence unchanged. No K implementation or vector changed,
so no mutation sweep ran.

### Reproducing the fleet result at aa4e82d684f

The 04:32 UTC fetch on December 16 returned the same revision. I ran
its unchanged checkout and reproduced exit 2 with

```
usage: ./check.sh [check|k|replay|record|mutate|bench|seam|prefixes|payload-bench|units]
```

I isolated the build dispatch, usage entry and oracle/build.py in a
two-file patch against that revision. This excludes the later surface
and credit benchmark commands. Applying the patch to an independent
checkout reproduced the same Git tree as the isolated build commit.
Reversing it restored the original tree. The full lane fast-forwarded
that base in scratch. Both clean builds used fresh caches with the
same command restrictions as the first run.

The isolated build took 18.167 seconds and the full lane took 19.390
seconds. The generated source, native archive and Wasm module in each
case matched the corresponding earlier outputs byte for byte. The
isolated patch also propagated a forced exit 69 on either build, with
no second invocation after a native failure. The patch is available
in the lane root as `host-tui-stub-build-aa4e82d684f.patch` for that snapshot.
Its SHA-256 is `70b2e0c8a99de91f413df4c51953d1ebc123df9df7e3855d28c31b95122882dd`.

## Integrating the surface lane at 9103dc16d5

The merge found twelve conflicts in surface/. That directory is the
integration tree byte for byte, including its raw evidence and notes.
The independent lead implementation moved to controllers/. Its live
test and wire diagnostic assertions now run on both adapters against
the same Rust fixtures. In scratch the generated transport and registry
sessions share the joined scalar ABI and message formatter. The
group's native session builds retain their original private symbol
visibility. Both checks use the same frozen types.

An initial build failed with LSR0102, duplicate function tui_wire_kind.
The group's private walk, debug and kind helpers now have distinct
names only in the generated combined source. The four identical
numeric bodies are included once. The older numeric records module
matches a prefix of the current provider, which also defines NumAction.
Inspection matched all 138 distinct sources and both sets of exports.
The independent surface K run checked 26 providers and passed all 45
tests on native O3, sanitizers, Pilot and wasm32.

The first root run was interrupted before completion. A full rerun
in scratch passed. It challenged the 19 explicit faults in the four
changed scalar implementations and reused the unchanged refusals.
For the five other group probes the Python harness imports inventory
and members. I compared oracle/groups.py with 6f86a4f461, excluding
only the coverage and joined function spans. All remaining bytes
matched with SHA-256 d679ebce20ca8817e1714c7d3b361446879b96b82bc8a715b855a7745cbfad7f.
Only the groups.py input digest for those 27 unchanged fault records
was refreshed in scratch. The original reports stay with their owners.
The root and controller evidence was regenerated by the checks.


## Isolated build at 9103dc16d5 and 31a620780c

The two integration revisions have identical host/tui-stub trees.
The original invocation on 9103dc16d5 printed usage and exited 2.
In a clean clone with only the new build dispatch and oracle/build.py,
both targets compiled with Lean in 13.894 seconds. A separate scratch
experiment then removed surface/storage/ from the lead tree. The old
directory check silently skipped both owners. Both builds returned 0
with 2,414 approvals out of 3,356 sites. The complete graph had 2,616
of 3,636 approved. The driver now reads the three required storage
sources, the runtime helpers and all declared controller inputs
regardless of which source directories are present.

I tested five individual controllers or helpers, the registry, the Plan
formatter and three complete directories missing one at a time. Each
case failed before invoking Laser. A stub compiler separately returned
a nonzero status, false ok, disabled Lean, an empty file and a missing
file on each target. All ten calls failed. A native failure prevented
the Wasm invocation.

With that correction the two-file change on 9103dc16d5 passed in
23.966 seconds from a fresh clone with an empty cache. Both targets
approved 2,365 of 3,345 sites. The 126 production files supplied
643 top-level functions, 229 records, 11 sums and two owners. The
archive and Wasm module each exported all 130 declared operations
including 72 TUI bindings. Their bytes matched the complete run before
the correction. The command log contained exactly two release builds
using the same source and Lean. The check invoked no test or Rust tool.

The earlier isolated patch also applied to 31a620780c.
Its SHA-256 was `d537e040e5e1deca51b072a5e0ca771e582322cc00bd4580aac982e19602b7c9`.
The full lead merge adds the controllers and their providers, bringing
the total to 138 distinct sources and 89 TUI bindings.

## Build coverage when manifests lose an entry

At 07:25 UTC on December 16 the integration branch still pointed to
31a620780c. A clean checkout printed `usage: ./check.sh
[check|k|replay|record|mutate|bench|seam|prefixes|payload-bench|units]`
and exited 2. A local hard-link clone initially failed with
`Invalid cross-device link`. A shared local clone with its own
checkout in scratch worked.

In a copy of 31d0d64fc1 I removed driver from GROUPS.tsv and
DevReloadOpts from shared/catalog.tsv, leaving all K files in place.
Both compilers returned 0 and approved 2,593 of 3,604 sites. The entry
contained neither tui_driver_profile nor TuiDevReloadOptsRow. The
staging pass now compares resolved inputs with the K files at the
crate root, under vendor/ and under each checked group and shared
directory. It excludes the test, oracle and repro trees and the
existing shared/text_test.lsrk. Repeating the case stopped before
the first compiler call with this diagnostic.

    ValueError: unjoined production sources: driver/driver.lsrk, shared/dev_reload_opts.lsrk

I removed one production source at a time in disposable copies.
All 126 removals in the integration snapshot and all 143 in the full
lane failed staging. The five overlapping numeric files are checked
against their provider, leaving 138 distinct sources in the full lane.
Each graph separately rejected a missing driver row, each of 61
missing catalog entries and extra unlisted files in production
directories. All 21 complete staged K files matched the preceding
full revision byte for byte. No K, vectors or tests changed.

I simulated six compiler results on each target of each graph.
The command propagated exit 23 and rejected a false ok flag, malformed
JSON, disabled Lean, an empty file and a missing output. A native
failure always stopped the command before the Wasm build.

Commit c566ee6d12 is a direct child of 31a620780c. The bundle contains
only this build commit. Its patch has SHA-256
`a0e263291338a5cce9d876d8c63a9c97d0b13757e753007760ee7c0637f35d35`.
The scratch merge initially reported conflicts in check.sh and
oracle/build.py. The lead retained its two additional benchmark
modes and took the complete isolated build driver. A receiver on
31a620780c then fast-forwarded to c566ee6d12 and to 94dde041bd.

With Rust and Cargo variables unset, an empty cache and a guard
against cargo, rustc, node or a Laser test, each invocation logged
only the native64 and wasm32 release builds of the same source with
Lean. The reported snapshot with the patch took 22.470 seconds.
The single commit on 31a620780c took 23.745 seconds and produced
identical bytes for each output. The full lane took 22.658 seconds.
All checkouts remained clean. See REPORT.md for the Lean counts.

An initial scratch export audit counted only functions marked pub and
failed its total count assertion. Three numeric functions in the
integration graph and ten in the full graph have @export_abi without
pub. Reading both forms and checking each declared name with nm and
WebAssembly.Module.exports found all 130 and 154 exports respectively.
Both graphs included TuiRegistry and TuiWire.

## Production build in the combined check

At e8911e2d90 the default check compiled the archive for the adapter
and a Wasm program with tests. The command log contained no build of
joined.wasm. In a disposable copy I added surface/storage/unlisted.lsrk.
The interface check passed all 63 entries. The production command
reported `ValueError: unjoined production sources: surface/storage/unlisted.lsrk`.
The adapter and test program have their own source lists.

The root check now invokes `./check.sh build` after validating the
interfaces and before calling the Rust oracle. The default command,
explicit check, record and build all reported the unlisted file before
compilation. Each entry point also refused six simulated failures per
target. The 48 trials covered a nonzero exit, false success flag,
malformed JSON, disabled Lean, an empty output and a missing output.
Exit 23 propagated unchanged. Every native failure prevented the
Wasm call. None of the 48 trials started Rust or changed the vector
or evidence files. Both release builds in the combined run approved
2,616 of 3,636 sites. The standalone command still runs only those
two builds. The K sources, tests and vectors did not change.

## WebSocket output and the December 16 surface merge

Before implementing outbound.lsrk I ran the real send and close
handlers against in-memory queues. See serve/research.md for the
observations, the four initial mutation survivors and the timing
protocol. The pre-merge combined run finished in 5 minutes 10 seconds.
The stock and adapted probes matched on all 30 cases. The controls
exited 101 both when K was skipped and when its result was discarded.
The live release archive used for the benchmark has no instrumentation.

The first clean-clone fast-forward stopped with
`fatal: Not possible to fast-forward, aborting.` The coordinator
had advanced the branch from 31a620780c to 2eb275736a, merging the
fleet fix and a newer surface group. I merged it as 3a6068baf9.
The coordinator's unmodified checkout built both release targets
in 14.565 seconds. After incorporating the new producer and the group
changes, the lane bundle fast-forwarded from that integration tip.
Its clean checkout took 17.309 seconds. Both runs started without
a cache or Rust tree variables. The command log permits only Laser
builds. Both artifacts exposed every declared name. The integration
tip had 157 exports and the merged lane had 158. The full lane's
22 staged sources matched the combined run byte for byte.
Each checkout rejected 143 missing files, 62 missing manifest rows
and seven additional unlisted files in disposable copies.

The num provider's text.lsrk extended the num_debug signature.
The two TUI adapters use the Plan formatter. Its num_text.lsrk still
matches the earlier text.lsrk byte for byte. I removed the duplicate
and now reference Plan's version directly. The describe test input
and its mutation digest stayed identical. The independent surface
K check matched all 26 provider sources and passed 35 scalar and 14
storage tests on all four arms.

The new surface group adds support for arguments spanning several
pages, streaming diagnostics and listener unsubscribe. I left the
entire surface/ tree at 2eb275736a. The lead supplies an additional
Ibex trace in controllers/oracle/wire_live.rs. A 65,535-byte ASCII
prefix, a three-byte character and a NUL round-trip through both
adapters. The first combined run after the merge ended with
`AssertionError: ('TUI_SUBSTITUTE', 'tui_args_piece')`.
A single string returns zero even without substitution. A second
case puts the long string before a number in a list. K has to ask
for another piece and the caller has to decode the number correctly.
A focused replay rejected all six bypass and substitution controls
for the three new operations. The two-field trace also checks the
returned string and that the VM root count is unchanged.

### Mutation records across the merge

The surface verifier reports `AssertionError: ('stale sweep inputs', ...)`
for signature, session, conversion and properties. Their input hashes
still match, as do the other five records. The four historical runner
digests match the function text in 594a51c4b7. Its replacement in the
parent uses the fast stage and two jobs. The old command must stay
historical. LEAD-NOTES.md records both hashes and the correction
requested from the surface group. The root check runs the surface
replay and its own control tests. It does not certify the group's
independent mutation records.

The five scalar group probes read inventory and members from
oracle/groups.py. From c58d6941c6 to this merge, the file changed
only inside coverage and joined. Removing just those two definitions
by AST line ranges gives SHA-256
`d679ebce20ca8817e1714c7d3b361446879b96b82bc8a715b855a7745cbfad7f`
on both sides. I checked the scratch receipts against all five saved
versions. Apart from the whole-file hash of groups.py, all 27 trials
and all of their inputs matched. I reused those results in scratch
and retained the current serve receipt. The other four groups own
their receipts. A clean run with their previous whole-file hashes
will rerun those explicit checks. This merge's changed frames and args
inputs also caused the lead check to replay nine explicit faults.
Only the new outbound module received a new kmutate sweep from the lead.

At 08:53 UTC the integration tip was still 2eb275736a. I confirmed
that the independent `./surface/check.sh` exits 1 in the clean
checkout at the historical digest check. In a separate scratch
directory I supplied that launcher's exact text as data. The
verifier accepted all nine records and rejected an extra newline
in each of the fixture, signature implementation and frame replay
individually. I retained the proposed patch in the lane root for
the surface group. I did not apply it to the tracked tree. These
tests exercise the verifier only.

A scratch control command initially stopped with
`syntax error: unexpected end of file` before running the probe.
Moving the inline Python into a separate file fixed the shell
delimiter. The six cases then failed as expected. Each of the two
latest production builds also rejected nonzero exit, false success,
malformed JSON, disabled Lean, an empty output and a missing output
on each target. All native failures stopped the Wasm invocation.

The final joint run took 8 minutes 23 seconds. It reported 157
joined tests per arm and 303 across the distinct suites. An
independent count matched 2,675 fixed assertions, 23 million generated
comparisons, 82 explicit refusals and all 93 TUI exports. The default
tests reached 63. Both controls exited 101 for each of the three new
surface bindings and the new outbound binding. The combined check
wrote evidence.json after passing the final Rust comparison.
