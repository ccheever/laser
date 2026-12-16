# Vulkan lead findings

## Texture usage baseline

The unmodified crate on macOS ran 59 tests, including the in-memory
presentation driver, but zero tests from the library target. The extra
Cargo test target extends that driver in scratch with path imports of the
unmodified private modules. The reference stays unedited. Replaying all
16 formats, 3 sample counts, 64 texture usage masks and both presentation
modes covers the device frame inputs as a superset. Each of 96 K tests
checks 64 answers. Removing the copy-source flag from presentation was
detected twice. There were no arithmetic or bounds sites in this first
production function.

[Raw samples](oracle/texture-baseline.csv) are from check.sh bench on
Darwin arm64. Seven pairs followed one warmup pair. Both paths read the
same texture descriptors with an opaque input and included a non-inlined
call. Each process returned 323158016 across 6,291,456 calls. Median elapsed
time was 10.28 ms in Rust and 14.37 ms through K. Peak RSS ranged from
2,277,376 to 2,293,760 bytes in Rust and was 2,277,376 in K. Both paths
allocate the input vector once. Neither conversion allocates. Process RSS
includes the executable and harness. The K call includes conversion to wire
tags and the generated ABI status check. This shared-host microbenchmark
cannot measure frame time, allocation per frame or production parity.

## Boundary and dependencies

The pinned compiler can import the integer exchange rows. The SDK 27 linker
failure and SDK 26.5 workaround are recorded in the lane blocker report.
No local Exact3 replacement was needed. The two vendored K snapshots are
unchanged. The oracle calls ash for the Rust representation of Vulkan
constants. K uses fixed-width wire values and selects the masks itself.

## Conversions

A second replay adds 90 declared enum inputs and 128 buffer masks. The
generated Rust enum representation for sample counts has ordinals 0, 1, 2
but the wire tags are 1, 2, 4. The harness sends those tags explicitly.
K rejects extra discriminants with UINT32_MAX. Texture and buffer usage
always include transfer destination except for transient attachments.
A damaged format table and an incorrect indirect flag both failed.

## Per-chain receipts

K owns the fixed ten-entry queue in a 32-word loan, with an eleven-word reply.
It inserts, evicts and compacts entries without allocation. Tag exhaustion
and short loans return distinct misuse and capacity statuses. The native
adapter converts a refused tag back to the original panic. A separate
test-only vector supports the original direct append that deliberately
violates the bound. No successful path appends there.

The oracle runs the two fixture sequences, deadline and saturation edges,
and a fixed-seed stream. Each of 228 operations is replayed from its prefix
in Rust. Draining that copy observes every remaining submission in order.
The comparison covers replies, earliest deadline and counts, including
successfully draining zero entries. A checker draft counted time records
without emitting their tests. The corrected run includes all four streams
and the private state check, 120 tests total with conversion. Lost eviction,
zero-time misclassification and late expiry were detected. The first
mutation campaign found an unused boolean from removal. Returning the
removed submission instead made the value live. Fresh runs refused 40/40
changes each to timing and conversion.

All 59 available original crate tests pass in a scratch overlay using the K
timing library, including the four timing tests under presentation. Only
that driver calls the replacement on Darwin. The adapter does not establish
equivalence under panicking Rust callbacks or physical presentation.

## Pass bindings

K directly indexes eight common slots and keeps a sorted sparse suffix in
one arena. Growth reserves the entire gap before moving rows, with rollback
on refusal. All four concrete Rust payload shapes fit four u64s. The same
K code serves an owner session through generated scalar bindings. The Rust
adapter projects values and drops the generated session. It has no slot map.

The replay includes 218 operations and a private 80-byte refusal case.
The upper half of the key space and keys 7, 8 and UINT32_MAX matter here.
An initial fault removing a push from the loop condition made the two
native mutant binaries spin. I stopped those binaries, bounded reservation
by the computed gap, and consolidated two allocation checks. Another
fault treating every key as dense timed out on the full-range fixture.
Bounding the replay arena to 4 KiB allows that fault to fail with ordinary
allocation refusal. The production owner still grows on demand. A surviving
equivalent shortcut is explained in mutation-survivors.tsv. The two K
examples informed reservation order and arena ownership. No code was
copied from either.

## Profile negotiation

The portable oracle asks both modes for their extension lists. It records
each extension lookup in order, including a repeated render-pass query.
K replays the supplied prefix and suspends at the first unanswered lookup.
No profile field is published before the last answer. On refusal the adapter
borrows a static copy of the K message to satisfy the Rust lifetime.
Capability grants use the unchanged device bit predicate and snapshot 006
radix formatter. No additional platform math is needed. Binary32
anisotropy uses the positive finite exponent and significand directly.
The period check handles both signs of zero, infinities and NaNs.

All 493 profiles, including the three inline test scenarios, version
edges, individual features, extension removals and deterministic random
cases, agree on the 25 result words, both lists, support bits, sampler
and every diagnostic byte. The supplement passes 16 tests in each
workspace. The 59 stock and 59 overlay tests have identical names.
The two runs use separate targets. These are overlapping suites.

## Final core evidence on 2f0700f0

The main library and replay import shared.lsrk unchanged. This removes the
schema concatenation for both. The separate GvSlots owner still needs a
standalone module. The joined copy is made in scratch from the same file.
The main build reports 196 of 273 sites approved by Lean. It elides 120
checks and keeps 77 residual runtime checks. The owner command reports
success separately without site counts. No generated bindings are checked
in. The two GPU vendor trees match the available production sources byte
for byte. The device predicate is extracted unchanged to avoid pulling
in the rest of the validation graph. No local stand-in remains.

The delivery and filesystem pilots illustrate the two forms needed here.
Retain an owning continuation for asynchronous work. A short, pure profile
probe can recompute from recorded answers. Each new lookup executes only
once, even when K replays the prefix. No lookup is made on the mandatory
robustness failure. At most 16 words of response storage are lent. The
selection path is quadratic in that small bounded lookup count. It is
off the per-command path. The provider still controls each external
answer. A malformed or untrusted completion history must never be passed
in as internal state.

The expanded supplemental target runs the 12 presentation cases, the
three profile unit tests, four profile selection tests lifted verbatim
from support/profile_tests.rs and the harvester. All 20 pass on both
sides and the latter's byte stream matches all 7,301 reference values.
The four lifted tests are extra checks. Their file belongs to the
adapter group and has no lead coverage row. All 13 instrumented call
sites in the safe bindings completed in this suite. In the default 59
tests, only four named timing tests reached K. The stock and overlay
test result streams are kept separate from their diagnostics. Initial
interleaving of a deliberate generation timeout on stderr split a passing
assertion's test name and result across two lines. The checker now also
requires the parsed list length to equal the libtest summary.

The replay runs 185 tests on optimized native, ASan/UBSan native and
Pilot. The four per-file campaigns each mutate 40 sites using seed 1.
Conversion, timing and profile each refused all 40, slots refused 39.
The sole accepted edit is equivalent at key 8. All 15 targeted changes
compiled and caused failed assertions. A random campaign is a sample
of possible faults. It cannot establish absence of untested behavior.

[Second measurement](oracle/texture-2f0700f0.csv) used the updated pin
and the same seven pairs on the shared Darwin arm64 host. The Rust median
was 19.07 ms, K 34.96 ms. Rust peak RSS was 2,277,376 to 2,293,760
bytes and K 2,277,376 to 2,310,144 bytes. Every 6,291,456-call sample
again produced 323158016. K took longer in both runs. The second sample
had substantial contention and the two runs are insufficient to attribute
a timing change to a compiler revision.

## Cross-target results and gaps

The original Vulkan library has no macOS or wasm32 body. The native tests
that run here use private source imports and an in-memory driver. Rust
still owns the unported queue, native resources and host effects. There
has been no native Vulkan qualification, independent audit, live game
dependent result, cancellation trace for an integrated queue or proof
that a panicking callback would observe the same partial progress.

The Android checks use generated Rust metadata, no native macOS object
code. In the first dependent trial, rustc reported E0463 for
exact_gpu_vulkan. Cargo could locate the direct bridge but its metadata
was missing from the transitive search path. Adding that path and staging
the sibling game workspace fixed this adapter issue. Both stock and
overlay check the production features, exact-game-android library and
exact-game-android-surface-ffi test target. The physical Android runtime
was not exercised. The next two diagnostics are present in stock and
overlay on this target. They remain failures. They are recorded by the
check separately from the portable tests.

    error[E0599]: no variant, associated function, or constant named `Window` found for enum `present::Attachment` in the current scope
       --> vulkan/src/../tests/support/host_window.rs:59:25
    error[E0433]: cannot find module or crate `exact_game_render_core` in this scope
       --> android/tests/mobile_audio.rs:64:19
       --> android/tests/support/mobile_soak.rs:83:19

The library's surface-tests feature uses the absent Window variant. The
game test manifest gives the renderer dev dependency to Linux and macOS.
The Linux check path pairs exact-gpu-census tests with the disposable GPU
overlay and requires a successful K selection call. That path needs a
Linux host, Vulkan support and the validator. It remains unverified here.

## Integration of the second allocation

The coordinator's split is fixed. The lead reserved workers before editing
its files. No other group directory or schema request was present at the
aa1a78cb3 merge. Each landed ledger now contributes to combined-evidence.json.
The check verifies the full 120-path assignment independently of whether
a group has landed. An absent group contributes no positive rung.

Two generated consumers imported all 64 records from the unchanged schema.
All 407 fields survived round trips, including negative i32 and wide u64
values, under native optimization, native sanitizers and Pilot. An explicit
native64 build also passed. The schema-sharing restriction is on use.
Passing a mutable record, passing an arena or attaching a function contract
to the record-taking accessor failed at the module boundary. Owner builds
still need a single module. The lane blocker file includes the minimal
sources and exact diagnostics. The ordinary build imports shared.lsrk
once and strips the repeated imports from the joined production units.

The joined archive now runs the thread overlay and compares its observations
with stock. See [worker findings](workers/research.md) for the driver
substitute and the limits of its evidence. For every tested core entry
the runner builds an optional zero-return path ahead of the K call. Seven
such substitutions fail a Rust test and six change the reference vectors.
Each of the worker substitutions must fail the named Rust test. The normal
run has none of those switches set. The real Android interfaces type-check
together in a scratch overlay. Cross compilation leaves the native driver,
real threading deadlines under GPU load and dependent execution unqualified.

## Base 006 refresh

The merge through aa1a78cb3 published snapshot 006. I copied radix.lsrk
unchanged. The additional hex entry is unused here. The formatter's body
is unchanged. The device and manifest sources still match their vendors
byte for byte. The [new seven pairs](oracle/texture-base006.csv) had a
median of 21.01 ms in K and 13.39 ms in Rust for 6,291,456 conversions,
with checksum 323158016 in every run. Peak RSS was 2,277,376 bytes for K
and 2,293,760 for Rust. These results on a shared Darwin arm64 host measure
the conversion loop, with no GPU work and no claim about frame time.

## Typed comparisons after the group reassignment

The additional groups use one shared comparison harness. The pinned
Rust sources are copied to scratch. A group selects original functions
and supplies snapshots or records effects where an actual device is
unavailable. The host compares the entire input loan after the call,
including status and all words retained on failure. A native bypass
switch lives only in a second copy of the generated bindings. The
separate archive test uses untouched generated bindings.

Each native case emits its thread name. This distinguishes the Rust
control tests that Cargo placed in the same executable. All seven direct
presentation tests entered K, including the closed diagnostic child
and the expected panic. Six processor tests used K statistics. The three
others, including the CPU identity parser, do not contribute to coverage.
The numeric processor helper is also used by the reading executable.
Its test-support file is partial. The generated command frames exercise
classification without shader compilation, validation or pixels.

The late presentation control was important. Returning zero originally
passed the sample's extent checks because every size was legal. The new
acceptance result is one for positive dimensions, zero for a rejected
size. A forced early return now fails the original blocking sample.
The classifier fault also exposed a hazard in the harness. Unwinding
while a fence was outstanding caused a second panic. The fault-injection
child now exits at the first observed result mismatch. The parent checks
the exact entry and exit status. A crash alone cannot satisfy that test.

See the local research files for the zero alignment case, rounding at
timestamp and display boundaries, cache eviction order, heap selection,
presentation fences and retained failures. Typed comparison is weaker
than a complete backend replacement. In particular a matched refusal tag
does not qualify a diagnostic string that is still formatted in Rust.
All new serialized grammars remain outside the claims. The worker cache
is the byte parser with a million generated comparisons.

## Update 6 and native result storage

The integration merge through b6a8643bd provided compiler 335a4d45.
The first adoption stores a nested error and a fault site in an arena
borrowed by a sibling module. Both the arena edit and the returned
nested records work across files and on wasm32. The original shared
records did not need a layout change. Imports must include the nested
types used by the selected functions. An unused function import fails
with LSR0202. The initial joined build also omitted GvSubmitError and
failed with LSR0203. The consumer now imports exactly its dependencies.

The first sweep found untested inactive fields, non-loss errors and
precondition boundaries. The Wasm caller now passes the first disallowed
value to each contract and requires ContractViolation. The surviving
point-bound change fails at the nested lookup with identical status
before the first read or write. The original result oracle compares all
40 fault names, all 512 known flag combinations, mixed unknown bits,
both submission phases, signed fallback, refusal bytes and extent text.
No grammar is parsed on this path.

Unchanged group mutation campaigns retain their original compiler and
commands in oracle/previous-sweeps.json. Source, vector and test hashes
guard reuse. The ordinary run still re-harvests the Rust answers, runs
all three K arms, checks the bypasses and relinks the joined archive.

## Shared module checks on both targets

The 30 modules share a consumer that combines test bodies and imports
the definitions as siblings. One public record per module gives the
caller a stable arena element type. Lookups return the arena length on
a miss. A store replaces an exact key and otherwise asks K to push.
This convention keeps a missing key distinct from item zero. A borrowed
arena is scoped to an invocation. The test does not retain a native
object, submit work to a queue or carry an arena through a Wasm return.

The adapter selection predicate works as a named function parameter.
Saved operations in compile_turn, update_source, provider and saved_cache
use a scalar tag, a local sum and a match. The first draft using `out`
as an identifier produced LSR0002. Changing it to `buffer` worked.
LSR1003 rejected reading `item.run` while lending `edit item` in one
call. Copying the input before lending the row resolves the overlap.
LSR0105 required floating-point literals in the processor sample.

The first cache tests missed equal sort keys and reversed comparisons.
The revised checks distinguish both orders, self-comparison and resource
kind. The initial query pool sweep timed out on `size=size*1`, and moving
the redundant 2,048-pass clamp had no effect. The final function checks
each power-of-two threshold directly. Cases on both sides of each cut,
the initial minimum and the final saturation are in the adjacent test.
All query pool mutations were rejected on that run.

The refreshed manifest now includes a streaming hash continuation.
The build stages the unchanged single-buffer digest from that snapshot.
The continuation depends on private streaming state and has no Vulkan
caller here. The nested vendor trees remain exact copies. Shared and
Wasm builds check different things. The full root run also exports each
original generated test in a scratch module and checks the returned
Wasm status and boolean result, independent of the native arm counts.

## Compiler Update 7 and group handoff

The local integration merge through 03cc742837 supplied 3214567e. The
hourly refresh was up to date at 02:00 UTC. The device and manifest
trees still match the checked-in copies. The active base 006 radix
formatter matches snapshot 007. The stable shared declarations and
module signatures did not change. The lead retained adapter and opened
13 other groups in e22d8b9ea3. All have directories. Running their
checks on disposable copies protects concurrent work. The aggregate
records the current result and digest for each copy. Reports in each
open writer's own directory retain the pin on which that writer ran.

Every Laser test invocation here selects one test file. The Update 7
report check requires the requested entry, a complete status, no entry
error, and the expected individual results on all three arms. A failed
control must fail an actual test. An invalidated test cannot qualify
either side. The worker runner's captured report is checked again by
the lead. No previously skipped second test file was found. The
compiler now accepts local arrays of nested records. The standalone owner
imports the shared GvSlot declaration and joins its executable helpers.

The [array experiment](row-evidence.json) stages 31 original files and
generates a separate writer and caller. Each of 94 tests edits one of
two imported rows. Both rows are read back after an out-of-range refusal
and a successful write. All 653 direct fields, including the nested
GvError, gave the expected 658 leaf values per populated row set on
all four arms. Both explicit targets approved 390 of 427 sites. This
tests type interchange and adds no Rust coverage.

The joined native and wasm32 builds including all 30 shared modules
both approved 1,990 of 2,585 sites. There are 595 unapproved sites and
594 emitted checks in the compiler output. The two counters have different meanings. The original
core and worker results remain 197/273 and 622/701. Unchanged mutation
campaigns retain their original pin and hashes. The twelve added campaigns
on 3214567e rejected 475 of 480 changes with five proved equivalent by
inspection. See [the exact edits](adapter/mutation-survivors.tsv).
An extra skipped or replaced request was tested at 82 sites. All 164
damaged executions were detected by the native comparison.

## Host requests and evidence limits

The lead moved provider negotiation, retained-instance recovery, submit
and completion control, and test-device modeling to K. An opaque handle
is an identity. Physical storage, actual lifetime effects, blocking calls,
channel operations and native pointers belong to the host. K determines
what comes next, which failures escape, when to retry, and which owners
must remain alive. A request that returns immediately on an error still
has to preserve the first failure and clean up preceding acquisitions.

The [adapter notes](adapter/research.md) describe the native shell for
each method. The provider and context fixtures substitute native handles
and scripted calls. The submit fixture uses a real thread and channels
with a gate around queue idle. The probe walks the actual ash feature
chain in scope. Initial staging errors included incomplete Rust fragments
and the wrapped maintenance field. The audit fixture borrows a minimal
group with exactly the sampled formats and linear sampler bit used by the
original. Core already converts device formats. The creation fixture
supplies an empty base extension prefix to isolate the suffix already
missing from the core profile replay. These are comparison fixtures.
The production K units do not read the pinned source or these fixtures.

The model keeps a row per calling thread and lends a log across requests.
The six boundary checks report ordered typed events. The renderer consumes
those events and the original inputs, writes length-prefixed text and
releases the previous prefix on drain. Comparing indices and bytes
separately exposed malformed-row checks that a padded test missed.
Mutable readers can borrow the existing slice directly. Calling as_slice
on it initially failed with LSR0107. Tests now use take_mut to expose
the precise end of the record. The final linked replay also checks the
same rows at their real lengths against an uninstrumented native archive
and a separate Wasm build. All 10,471 result and adapter comparisons matched
in both. Reusing a captured event does not increase source coverage.

The instance and physical adapter still require the live loader,
allocator, provider dispatch, registration, profile admission and
queue handoff described in [coverage](adapter/coverage.csv). Neither
the original Linux-only dependent nor an ignored qualification run
was available on Darwin. The missing validator, unimplemented peer
operations, surface-tests enum failure, Android game test failure and
platform-specific suites remain in [the handoff](REPORT.md). The
adapter remains assigned to the lead. No directory-free open group is
available for a further takeover.

## Fresh paired baseline

[Seven alternating pairs](oracle/texture-update7.csv) of 6,291,456
texture usage conversions each returned checksum 323158016. The K median
was 50,001,875 ns and the Rust median was 31,639,000 ns. Peak resident
memory for each was 2,310,144 bytes. The same host was concurrently
compiling multiple lanes. Individual samples vary widely. These figures
describe the CPU conversion loop and include no physical Vulkan work.

## Device imports at cfe368932f

The upstream device writer now supplies typed descriptors, 41 command
constructors and generation-aware handles and shader keys. The unchanged
vendor copy includes the device's own nested snapshot 007. Its active
table and types files did not change. The old partial device view and
bindings were refreshed along with the order file. The [separate consumer](oracle/device_rows.lsrk)
checks a texture's command operands and Vulkan format capabilities,
publishes an object, then cancels its destruction and checks the restored
identity. It also checks a 32-byte shader key through command encoding,
module binding and a device reset. All four builds passed both tests.
The caller must import every record in the sibling function signatures
even when K infers the local variable types. The first attempt omitted
GdHandles and failed with LSR0203. The corrected imports need no join.
The command writer supplies no immutable cursor over a finished frame.
The outstanding reader, reflection and publication work is in [NEEDS.md](NEEDS.md).

## Mutation cost and provenance

The original 21 campaigns used isolated K plus a generated per-file
vector loan. The subsequent 42 already hashed staged files. Before
changing the runner I verified all 63 hashes, their original reports,
and the successful refusals for 15 core and 39 group faults against the
preceding build. The [historical index](oracle/sweep-history.json)
binds each result to its producing compiler and the exact K, prefix,
test and script bytes used by the command. The original generated
tests are the packed fixed vectors. Changes to other units' generated
tests cannot invalidate that loan. Counts from older compilers remain
archived for the freeze. They do not count as current-pin runs.

The [new runner](oracle/fault_run.py) stages a single source and its
dependencies. It builds a development Wasm executable and checks the
recorded expected values directly. Only survivors need the full test
arms, or the release byte comparison for the result renderer. The two
limits are 40 changes and two jobs. The runner rejects timeouts and
requires a reason for every survivor. Both commands must accept the
unchanged copy. Separate clean checks passed on 15 representative
inputs covering core, workers, device imports, shared records and
adapter. The [dispatch comparison](adapter/research.md#instance-creation-and-release)
exercised both paths on a real boundary omission. The original combined
run stopped in oracle/group.py because an early import parsed the
targeted runner's --staged flag. Only standalone generation needs that
import. The corrected path uses the existing group output and verifies
all 39 entries without rerunning their mutations.

## Production build without test inputs

At aa4e82d684 the command `./check.sh build` fell through to the core
runner. Commit 1e484cc2b2 gives it the same production builder used by
the full check. It bypasses inventory against the Rust checkout, schema
test generation, group checks, mutations, Rust bridges and Node replays.

The earlier graph reached only four of the 30 published modules. Adding
every public name to its imports failed the unused-import check. Joining
the unused modules directly into the root made their arena parameters
part of the Wasm export surface. The working graph combines the 30
bodies in a single sibling and imports only the names used in production.
It retains the original record definitions and the root ABI. This adds
92 Lean sites and 62 approvals to the earlier 1,928 of 2,493 on both
targets. A build alone earns no additional Rust coverage.

A local clone of the integration branch advanced from aa4e82d684 to
1e484cc2b2 by fast-forward. With empty output and cache directories the
build took 5.08 seconds on Darwin arm64. The original aa4e82d684 K and
manifests with just the three updated scripts took 3.76 seconds and
approved 1,527 of 1,869 sites on each target. In both runs the lane and
Rust tree variables were unset. A command recorder accepted only two
Laser release builds with Lean. It would refuse Cargo, rustc, Node and
Laser tests. No tracked output changed.

Separate negative checks forced a compiler failure on each target,
suppressed each output in turn with stale files present, and suppressed
the Wasm Lean report. All five failed as required. Four further checks
removed a manifest entry, broke a shared module listing and introduced
syntax errors into the unused objects module and the readings group
separately. All four failed before reporting success.

### Checking the fleet command in the full run

The full check used to call the Python builder directly. A missing shell
mode could pass that path. The full check now calls `./check.sh build`
without `RUST_TREE`, `EXACT3_BASE` or `LANE_ROOT`. It removes the old
scratch report before invoking the command, checks the group order and
both compiler commands, and replays the outputs of that invocation.

Six negative controls ran in a disposable checkout. Substituting the
integration branch's old check.sh reproduced its mode error. Replacing
the command with a successful no-op failed even with an earlier report
on disk. Four altered reports skipped a group, added a command, omitted
`--lean` or selected the wrong native target. Each stopped before replay.
These controls exercise the build harness and add no K coverage.

## Expanded production graph at 31a620780c

The first clean build of the incoming graph stopped at the four private
workers files. Admission adds a second production manifest and access
adds a nested one. The former fixed import list could not express their
owners. Collect imports while reading the units and emit each module
once, sorting the union of its required symbols. Keep the shared hazard
table separate from the access kernel with the same filename. A sibling
import is necessary for public Arena operations. Exposing them directly
at a Wasm root is invalid. The remaining shared helpers compile with
the staged native_result module.

The six portable worker units export calls. The four private units
declare the persistent compiler session. Include their bodies in both
target graphs. The separate native session command invokes rustc for
generated binding metadata even though it is a Laser build. A cold
check with a guard on rustc caught this. Only the integration run needs
that ABI and links it beside the joined archive. Neither target build
invokes the session command. A queued ticket, provisional products and
the completion log stay in the native session.

The two extra modules keep earlier layouts intact. Validation uses
registry generation and absolute row positions across chunks. Keep
the first error and leave the cursor at its exact row. A readback
slot is relative to a flight's range. It never stores a truncated ID.
The tests cover stale serials, stale generations, nonzero span starts,
end overflow, duplicate completion and unaccepted loss. See
[the lifetime rules](EXPORTS.md#validation_view).

The original worker checker looked up six new sweeps in a private cache.
At 8b1d68e0fc the disposable copy used a lead adapter that asked
the writer's own key function to hash the current staged inputs and
compared that key, compiler, successful command and refusal counts with
its committed evidence. The four historical cases retain the original
lookup and provider checks. No raw fault log is reconstructed. A changed
key requires the writer to supply a new campaign. The lead ran only
the two new shared files with the fast Wasm stage and native fallback.

### Native viewport mismatch

Reproduced in the admission archive and in the uninstrumented combined
archive. The first 3,900 generated viewports match. The next has a
signaling NaN x and a negative y, with zero lower bound. Rust refuses
the viewport. The native K code accepts it. A six-scalar export with
the final negated disjunction returns true on Darwin arm64 and false
in Wasm. Four ordered early returns in a scratch build preserved the
other comparisons and passed all 1,000,000 viewports. The reduced
source is in the lane's BLOCKERS.md. The group owns the permanent
change and its new vectors. No altered source entered the joined build.

## Production sources after the 2eb275736a merge

The original worker fix reached integration in c18c32e65d. The merged
workers moved the session into owner/, access moved six production
paths into join.txt and Windows imported surface_entry.lsrk. A clean
clone rejected the four moved worker files. Updating just their paths
left a missing access/owner/order.txt and an unknown Windows import.
Read the twelve access entries directly, add admission/owner.txt and
append the four private worker sources in the session's own order.
Windows calls the shared surface provider through a local alias so its
own surface.lsrk can contribute root code. The combined reader resolves
this alias only for Windows. Every other unknown import still fails.

The first guarded check at e6167f85d5 took 12.77 seconds. At 65e029c743
a new checkout with empty caches took 14.49 seconds. Both ran only two
release builds with Lean. A test guard on the compiler and guards on
Rust and Node would have refused any other command. The second run
matched the full check's staged root, native archive, Wasm image and
build report byte for byte. For each of the 104 inputs a scratch trial
removed, duplicated or truncated its body, removed its reported name or
listed it twice. All 520 variants and a stale root digest were rejected.
These are source inventory checks. No K mutation campaign ran for them.

### What the larger check measures

The updated worker checker verifies its own sweep keys. Access moves
the test fixture dependency in its scratch workspace. Admission now
adds the manifest dependency in its fixture. The lead no longer rewrites
a checker or a Cargo manifest. Two checkers preserve the committed
evidence on other hosts. Read walk's target evidence.json and admission's
observed.json, after deleting old outputs, only on a successful exit.

The first full run took 518.75 seconds. It preserved three failures but
stopped before the archive checks because it had no record of the
object or command replays that completed before the failures. Check
fresh native test logs and their corresponding K bodies for each
additional unit. A late failure can then coexist with trustworthy fixed
results. Walk's first replay repeats present. Its second replay covers
437 rows and 44 new model tests. The latter enters the aggregate once.

The uninstrumented bindings accepted another 646 command, 1,621 window
and 478 object comparisons on both targets. These 2,745 rows call 49
exports. Six object harnesses instead expose test-only trace functions.
Their 288 rows stay in the individual test builds. The commands reader's
own manifest failure is still a failing check. The lead's additional
driver uses the whole archive and never removes an undeclared source.
