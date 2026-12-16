# Apple world experiment

## Event time

The clock oracle extracts event arguments from the pinned tests and adds
powers of two, signed zero, non-finite inputs, both tie parities, the
nanosecond limit and seeded mantissas. A fallback must fall between
monotonic reads. Its exact sample cannot be replayed, so compare the
request bit instead. The optimized event workload in oracle/bench.txt
uses 8 KiB of input on the stack, no heap per call and a checked result
across the generated ABI. The nine pairs include wins and losses. No
integrated timing or performance conclusion follows.

The u64 limb split implements Rust's nanosecond rounding without a
floating multiply. It is local because base has no Duration conversion.
The first laser test failed with `ld64.lld: error: could not load TAPI
file ... libm.tbd: malformed file` for arm64e.x1-macos. The game/hosted
SDK selector supplies the installed Command Line Tools SDK to Laser only.

## Storage

K sequences directory creation, exclusive open, non-blocking lock, read,
aside scan and atomic replacement, including the file and parent sync.
A failed aside latches inhibition. The native driver owns paths, handles,
the atomic bit, native errors and I/O buffers. The K state describes one
transaction, with no unbounded replay log. A failure after rename is
reported without assuming rollback. The short suffix scratch includes
25 bytes for the largest partial name. The percent mask uses unchanged
base 006. Path inputs and file payloads can span many u32 loans.

## Dependency boundary

Vendor contains the implementation snapshots of the seven dependencies.
The fixed modules list and join.py select the needed declarations from
unaltered files. No type file is forked. Game host supplies the UTF-8,
byte copy, origin, view and pressure primitives. The other archived
snapshots do not imply execution. Integration uses real Rust dependencies
at typed call boundaries. The K game core cannot instantiate an arbitrary
Rust Game, WorldSurface or AudioPull implementation. No local replacement
of a guest application was made. README and coverage distinguish
the native state still live in this experiment.

## Frame paths

The wait function returns a timed park, indefinite park, interruption,
deadline, rest or forecast. Each re-entry consumes fresh observations
against the original start. K classifies output and limits refusal FIFO
admission. The native thread performs parks and atomic operations.

The hosted tick planner only needs five classes above zero. Bounding
the product before the multiply preserves the distinction between
exactly four and late, including a u32::MAX clock and u64::MAX debt.
The EXAW decoder checks tag, version, both lengths, exact tail and origin
before issuing any simulation request. The rendered publication record
keeps a pending refusal separate from an empty slot and saturates the
sequence. Both paths share the side queue limits. Native storage holds
the simulation, application strings and GPU resources. No whole-crate
replacement claim follows from a passing adapter case.

A concurrent edit during the first private capture joined an older
implementation with later tests (`unknown K function aw_hid`).
Rejoining a consistent tree fixed it. The first native clock compile
gave Rust E0382 for a consumed Result. Passing the optional Duration
fixed that ownership error. A K test indexing a literal gave
`index a named slice`. Binding the literal first worked.

## Session and scene

The session driver executes K action lists for refusal, reporting, wake,
mount, unmount, join and reaper handoff. The frame host keeps an eight-slot
cursor under the same native lock as the payloads. A full FIFO drops
the incoming queue entry while the independent latest-refusal slot is
updated. The view record retains the last good pixel size and scale.
The record inbox replaces an older entry even if the newer one cannot
fit yet. Its waiting bit distinguishes an empty record from no record.

The hosted scene tracks generation, serial wrap, live texture state,
resize, visibility, interruption and skipped presents. Texture view
retirement precedes texture retirement. A lost generation forgets its
handles. A held contact ends on cancellation, and K chooses which
held key entries survive replacement. The native implementation still
calls the generic game, owns the queue and materializes GPU command
payloads. Unchanged guest implementations are exercised as Rust.
Session and window events cross the existing native synchronization
boundary. Treat this as a mixed integration.

## Reproduction and limitations

The Rust probes are appended to scratch copies of the original modules
to access private code. They do not replace the measured functions.
The record probe uses the test game and reads twice to distinguish
consumption from a repeated refusal. The native generated loop compares
malformed envelopes through the point where the reference reads the
simulation. Its random small payloads are not successful simulation
restores. Valid games and save/relaunch are exercised by the live tests.

The build joins selected declarations from 300 unchanged K files
across the dependency and base snapshots. Only game/host and base
declarations enter this library. The Rust game, mount, session, hosted
renderer, GPU device and Metal boundaries are still invoked in the
overlay. No hand-rolled substitute for another lane's guest world is
used. Local helpers cover checked addition, elapsed time, binary
Duration conversion, UTF-8 prefix selection, percent encoding policy
and target-specific request tags. The base snapshot provides the
underlying UTF-8 scalar, classification, rounding and percent routines.
The SDK detection was adapted from game/hosted. The per-thread call
audit follows the delivery experiment. Update 4 supports flat public records with floating fields. The frozen
game host still has private records, including nested fields. The fixed
join preserves these declarations without making a public fork.

The first scene overlay also matched a fixture field and Rust refused
it with E0063, missing field visible. Limiting that edit to the hosted
world restored the fixture. The dependent audit first expected aw_open.
Chronobounce builds a RenderedWorld directly. Its test actually calls
aw_rendered, aw_notify and aw_record. The audit now also requires aw_project and aw_viewport. The Rust test bodies, inline test modules and
dependent sources are compared with the pin before execution.

Calls are logged after successful native status return, once per symbol
and thread. The audit attributes only exact thread-name matches. Tracing
is excluded from timing and from the million-case differential. It adds
IO on the first invocation of each symbol in a thread. Two headless wait
tests spawn unnamed workers. The seeded uniform-clear image check, D33
game benchmark and standalone Swift controller check do not cross the
Apple world entry points. No test was added to force a spurious hit.
The complete default test input stream is not a portable vector set.
The native guest, scheduling and GPU portions run live in the overlay.

## Observed failures

The unmodified default Rust suite, a one-thread retry of the failing
target and earlier mixed native runs reached the same assertion in
tests/d33_and_m3_m4.rs at line 259.

```
M4: resumed visible RenderedWorld must resume producing pictures (pics=3, hidden=3, ended=false, refusal=None)
```

The session produced its initial pictures and saved while suspended.
The later count stayed at the hidden count for the full assertion
window. This run does not isolate the cause. The stand-alone Metal
test is still required. A green dependent and other green GPU tests
cannot establish rung 3 here.

The K suite originally missed a malformed object with a valid final
brace, exact forced tick debt at a fractional display deadline, and
the lock-busy diagnostic. Those findings led to new cases. In a
separate early sweep an offset shift mutant never returned. The final
fault runner bounds the CPU of its children. The survivor table lists
equivalent expressions, including equality at a clamp boundary and a
UTF-8 sentinel at the end of a string. A sample of up to 40 mutations per
implementation does not establish equivalence of all paths.

## Integration audit

On an earlier run with controls, the full default overlay passed all 74
Apple cases and seven Chronobounce cases. Direct test-thread calls
were observed on 69 Apple cases. The two-contact build passed the
65 cases in the library, host_safety and world_host targets. Those
totals overlap the default run. In that build the two additional
cases and the conditional controller branch each recorded K calls.
Two full runs through the 300-frame soak check the pinned game hash.
The support file is included by those tests and has no separate target.

The first isolated M4 series ran three times per arm, alternating which
binary started first. Stock passed once. The integrated binary failed
all three. Earlier
full integrated runs were red too. The green default integration
cannot establish repeatable recovery. The host, FFI, session and game
adapters still contain original Rust behavior, so even the green
default run cannot certify a K replacement of the crate.

The original runner asserted equality of failed test sets before
serializing results when the integrated run passed. The assertion
missed the case of a red stock run and a green overlay. The new runner
records each result independently and keeps the overall failure.

## Previous compiler run and scope

The first Update 4 rebuild used compiler 9d7587d8 with the original program. The dependency refresh includes
new game/core, game/mount and gpu/metal modules, all byte checked.
The native archive and Wasm are built from the selected declarations
without generating K from Rust. The runner checks the compiler binary
digest at both ends of the main run. The pinned Rust tree stays intact.

Lean approved 210 of 297 sites, unchanged with Update 4. The 87
residuals include 62 arithmetic overflow checks, 17 bounds checks,
five call preconditions, a divisor check and two slice checks. Of those,
67 are local, 14 belong to base and six to game/host. The build keeps
runtime checks. This verification excludes termination, the compiler
and native effects. It gives no proof of thread safety.

The 584 committed examples include 195 clock samples. The remaining
389 cover HID, pressure, safe area and view conversion, truncation,
queue admission, submission, tick debt, origin, EXAW bytes, position,
absence, rendered publication, file names and failures. Another million
generated iterations yielded 206,020 envelopes reaching the simulation
parser, 26,456 foreign tags, 639,679 damaged envelopes and 127,845
unsupported versions. Projection used a separate million paired inputs.
The 128 bit patterns for round also ran through all three K builds.
The host round comparison had zero differences and zero maximum ULP.

## Earlier native regression check

On the first Update 4 run stock passed 73/74. The mixed Apple build
passed 72/74. Both failed M4. Stock passed the anchor case. In the
integrated run `anchors_update_with_zero_record_commits_and_hidden_view_rests`
failed in tests/world_host.rs at line 348.

```
assertion failed: session.frame_count() >= 2
```

The test had already observed the updated anchor and no new record.
In both trees HostedWorld publishes side channels during frame
construction. Status accounts for pictures and frames on host output.
Those are distinct observations. The test reads the count immediately
after the anchor. Timing could expose this interval. This is a hypothesis.
It does not rule out an integration defect. The first isolated series
passed 20/20 each for stock, integrated with no trace and integrated
with tracing. The full run stays failed. No synchronization, deadline,
test body or expectation was changed to obtain a passing result.

The full dependent suite passed 7/7 with renderer setup, wake and
record calls on the named Apple test thread. 69/74 Apple cases had
direct named-thread calls, including both failing cases. Calls show
which branches executed even when a later assertion failed.

## Timing and memory after the host changes

The nine [pairs](oracle/bench.txt) checked 1,048,576 finite conversions
per arm. Every checksum was 8956586666667008. Median time was 5.625 ms
in Rust and 4.026 ms in K. The ranges were 3.837–10.249 ms in Rust and
3.292–7.204 ms in K. Order alternated. Both implementations won some
pairs, and other jobs were running. These results cannot establish a
reliable performance difference.

The five pairs of separate child processes reported a median peak of
6,094,848 bytes for each arm. This includes the runtime and loader.
The clock probe excludes the GPU, simulation and guest storage.

## Earlier fault survey

Seed 17 sampled up to 40 mutations from each implementation file.
The shared types file has declarations only. Of 433 seeded changes,
419 were refused and 14 were equivalent on the stated inputs.
The ledger was subsequently refreshed for the new sample. No
group had an unresolved change or a harness timeout. In a separate
control I enumerated the distinct test programs selected by
`oracle/fault.py` for each original declaration and ran them without
a fault. All 47 passed on the three arms. A loop that exceeds the
child CPU limit is a refusal. This sample cannot rule out other faults.

## Earlier repository checks

The repository check passed its size budgets, 22/22 regression cases,
issue format check and reference validation with 271 LLP documents,
1,731 references and no unchecked references. These checks assess the
repository independently of the failing Apple runtime assertions.

## Earlier isolated retries

An earlier M4 rerun passed 0/3 stock and 1/3 integrated. The second
anchor series passed 20/20 in each configuration. The JSON logs in
oracle are replaced on each full run.

## Steer audit

A fresh merge brought the compiler sources and additional game/core
and Metal modules. The joined program passed laser check on 9d7587d8.
There were no undeclared or duplicate names, signed 64-bit slices,
exported arenas, large local frames or f32 literal arithmetic chains.
The decimal formatting buffers are bounded by the digit counts of the input types. The
game/host equality routine checks lengths before using a slice needle.
The dynamic-needle regression changes the middle byte of a local
array after checking a match and a length mismatch. This distinguishes
the pre-Update-2 empty-needle compiler behavior. The EXAW comparison
uses a literal with an explicit short-input guard.

## Save store continuation

The original host read the inhibit flag unconditionally, encoded the
stem before mkdir, used a single u32 comparison loan and allocated a
single diagnostic buffer. The revised transaction requests the atomic
read only for keep. The completion tells the driver when to encode the
name, release the file on error and set the sticky inhibit flag. It
preserves the first error over cleanup. K chooses the byte windows and
compares all chunks of arbitrary-size files. UTF-8 names arrive as Rust
str. The percent encoder acts on individual bytes even across a scalar
split. K specifies every part of the error message. The OS shim holds
the actual lock, path, buffers, atomic and returned Rust allocations.

## Rendered world

The surface callback set is open. The operation set is closed. Each
refresh now issues separate requests for hosted cues, surface and
simulation availability, record, anchors, custom cues and a final
wake. A missing surface or simulation still allows the hosted wake.
K compares each anchor field with IEEE equality, including signed
zero and NaN, and decides replacement. The native driver holds the
payloads and typed references. Its direct calls to game-hosted for
shaders, view, state, pressure, replies, frame and save transfer the
existing Rust dependency's arguments and results. There is no local
implementation of the renderer. Chronobounce passed 7/7 with direct
calls to aw_rendered, aw_project, aw_notify, aw_viewport and aw_record.
The four original store tests also passed.

## Frame host continuation

The terminal sink consumes an atomic exchange, a slot read and an
invocation request. An empty sink still consumes the claim. The first
aside wins under the existing lock. The headless device owns its
generation, pending count and ordered reply tags in K. Typed payloads
remain in a host vector transferred on poll. K keeps the pace and
issues the Metal configuration, attachment, snapshot, unbinding and
device-loss requests. A failed attach returns the first driver error.
The native source still defines public constants, converts typed handles,
stores the synchronized payloads and executes Metal and OS operations.
The first build returned Result<Pacing, String> beside Result<(), String>
(E0308). Ignoring the successful pacing token at the driver boundary
fixed the mismatch. All 33 original library cases then passed. The
executor configuration path has a separate test across all four flag pairs.

## FFI loans and release

A valid scalar can straddle the 64 KiB input boundary. The driver lends
one byte of lookahead. K retreats to the leading byte, validates the
complete prefix and reports consumption. For output, K chooses a window
beginning at most three bytes before the cut. Rust retains the unsafe
C pointer borrow and constructs the scoped str only after K accepts.
Registry selection advances one row at a time under K control. Name
comparison can cross many windows. K selects audio retention, snapshot
admission, layer sizing, launch, rollback, detached close and main-queue
release. The native caller still holds the actual foreign references,
typed C callback values and the host-owned audio stream. The unchanged
native library cases passed with the streaming and close paths.

## Session startup and failure

The Kept variant now feeds a tagged save-open and load protocol, with
the original IO refusal returned before launch. K validates surface
names in scalar-aligned windows, selects suspend versus resume and
requests panic downcasts in their original order. Native code holds
the panic payload until the message has been assembled. K supplies
the exact refusal text, post length, thread and reaper names. The Rust
world table still expands arbitrary constructor paths and embedded
expressions into an application-specific static table and exported
symbol. A request can dispatch an existing table entry at runtime.
It cannot create a new symbol or expand an application's Rust macro.

## Hosted fixture and batches

K selects release order for held keys and pointers, computes step counts and
identities, decides whether to publish a new anchor and updates fixture
counters and observations. The driver lends the typed input records and
calls the registered game. The guest and its component registration are
still Rust. The overlay passed all 33 library tests and the joined suite
passed 59 tests on each of three arms.

## Before the independent audit

The native comparison generated one million inputs per entry listed
in evidence.json. It exercised EXAW with 206,020 cases reaching the
simulation decoder, 26,456 wrong tags, 639,679 damaged envelopes and
127,845 unsupported versions. It compared whole and split UTF-8 loans,
origins, percent encoding, names, keys, fixture topics and event times.
Object and trim checks included controls, nested structures, trailing
text and lengths 65,534 through 65,537. The object contract only checks
the outer braces and size. It does not parse JSON. Whitespace was also
checked on all 1,112,064 Unicode scalars against the pinned Rust runtime.

Cargo identified the locked libm artifact in machine-readable output.
One million position and extent comparisons passed. NaNs compare by
class, other rounded values by bits. The platform-to-libm difference
count and maximum ULP distance were both zero. The 128-case rounding
test passed separately on all three K builds.

Each generated Rust binding was run both normally and with successful
early return before the native call. All 119 controls lost their
required observation. This tests the trace gate. The real integration
checks named calls and executes original assertions. It recorded 69
direct Apple test threads and five required operations in the Apple
case of Chronobounce. It cannot certify unobserved guest operations.
Every stock and integrated test target ran with the same test bodies.
The default builds each passed 73/74 and reported the same M4 failure
at line 259. The earlier anchor failure did not recur in this pair.

A preliminary mutation pass found weak probes at aw_cut with fewer
than three bytes, aw_panic after the last downcast and the unsigned
maximum post length. New boundary vectors rejected those changes.
The 67 distinct focused subsets selected for the unmodified program
also passed all three arms. A refusal due to a bad focused subset
would invalidate that mutation result.

The final mutation sample used the crate itself as the root on all 12
implementation files. Of 473 seeded faults, 459 were rejected and 14
were equivalent. There were no timeouts or unexplained survivors.
The [ledger](mutation-survivors.tsv) gives the reason for each equality.
The sample for the four complete files rejected 36/40 for clocks,
38/40 for host, 40/40 for rendered and 39/40 for store.

The release build retained 89 runtime checks after Lean approved
266 of 355 sites. There were 58 arithmetic checks, 19 bounds checks,
five call requirements, six slice checks and one divisor check.
Of these, 69 are local, 14 are in base and six are in game/host.
The 297 vendored files matched the repository, including base 006.


The conditional build combined exact_game_two_contacts with
exact_world_snapshot. It passed 66/66 with observations on both added
contact tests, the controller branch and the offscreen BGRA8 snapshot
test. The default binaries each passed 0/3 isolated M4 trials. The
anchor repeats passed 20/20 each on stock, integrated and traced
integrated. The repository check passed all budgets, 22 regression
cases, issue validation and 1,840 references across 299 LLPs.

The streaming helpers cover names, C UTF-8 and file comparisons.
At this point the hosted EXAW codec still used single u32 loans for the typed game's
serialized buffers. The generated and live cases exercise small saved
games. They do not establish behavior for a multi-gigabyte combined
simulation and queue. The hosted source row stays partial.

## M4 scheduling trace

The optional [Rust-only probe](oracle/diagnose.json) instrumented a
disposable game/mount copy. It failed the same unchanged M4 assertion.
At the first visible, active request after suspension the ledger had
room, the device was live and no other deadline was pending. The
executor returned Wait::Rest. The mount set Next::Rest and disabled
updates at game/mount/src/lib.rs lines 329–331. It then waited with
no deadline until the assertion had fired. The Apple loop supplies a
250 ms rest bound. This narrows the failure to the wait and subsequent
rest transition. The trace cannot establish the reason for the missing
display update. No GPU or mount policy was changed.

## Changes after the independent review

The integration revision advanced eleven archived K files relative to
the earlier run. Comparing every frozen file to the current sibling
broke the check even though none of the eleven entered the join. The
new inventory contains 300 files. The manifest detects local drift and
the additional latest-base check still detects a stale base snapshot.
I repeated the default command from a sparse clone containing neither
game nor GPU sources under Exact3. The run used the pinned Rust tree,
fresh output directories and Laser cache, and cached Cargo dependencies.
I compared the 195 time vectors and 389 private answers with the tracked
copies. Both were identical. See [the response](AUDIT-RESPONSE.md) for
the negative controls and [the report](REPORT.md) for the live outcomes.

The store bypass in the review made real calls and ignored their results.
The ordinary binding checks detect all 123 early returns but miss that
case. The additional archive deliberately inverts byte equality and
changes six independent answers. The same seven probes must give the
expected results in each build. With the store bypass inserted, only
the store probe failed, even though its trace contained both calls.
The changed archive and added probes are discarded before integration.

I also checked the order of status publication against lib.rs lines
312–314. The driver had read the demand flag before announcing readiness.
A new sequence check failed at test_aw_commands. The corrected protocol
publishes readiness, requests the atomic read, then decides whether to
wake before running. C mount now requests the surface name first and
only reads a present directory after accepting the name. Each refusal
path has its own request result.

The EXAW writer emits 30 bytes of metadata and Rust copies the two
typed payloads between the requested fields. The reader verifies the
header before the host borrows the second length and trailer. A u64
sum must match exactly. The generated comparison now includes both
the complete and split encodings, intact fields and the damaged input
paths. The wide metadata test reaches a total of 8,589,934,620 bytes
without allocating the two payloads. It establishes the checks on the
lengths only. Allocation and decoding of a game this large remain
untested. The host now checks the record size in K before lending
object bytes, so too-large records need no full slice.

The 61 tests passed on all three arms and Wasm, including a separate
run with both Rust tree variables unset. Lean approved 273 of 362
sites. The 89 residuals comprise 56 arithmetic, 18 bounds, nine slice,
five call precondition and one divisor check. Of these, 69 are local,
14 belong to base and six to game/host. The Wasm module was 100,296
bytes on this host with default stack settings.

For the new baseline I ran the same optimized event_time comparison
while other mutation jobs were active. Over nine pairs of 1,048,576
conversions the median elapsed times were 5,053,709 ns for Rust and
6,422,292 ns for K. The median process peaks over five pairs were
6,144,000 B for Rust and 6,111,232 B for K. The checksum was
8,956,586,666,667,008 throughout. The ordering of the medians reversed
from the earlier timing series on the same shared host. These samples
cannot establish a stable speed or memory advantage. See
[the latest samples](oracle/bench.txt).

## Update 7 baseline before changes

The merge to 03cc742837 left the crate unchanged. I ran the full
check in a scratch export of this tree, substituting only the recorded
mutation results at their original 9d7587d8 pin as directed. The six
vendored base files also match snapshot 007. At 3214567e the 584
answers matched, 61 tests passed on the three arms and Wasm (100,212
bytes), and Lean approved 274/362 sites, up one with 88 residual.
The generated and rounding comparisons passed. Stock passed 74/74.
Integrated Apple passed 73/74, failing M4 at line 259 with pics=3 and
hidden=3. The isolated M4 counts were 2/3 stock and 1/3 integrated.
Chronobounce passed 7/7, the conditional build passed 66/66 and all
60 anchor trials passed. The combined command exited 1.

Each retained mutation group now carries its own compiler pin and
SHA-256 over the file, the transitively selected replay, the raw
answers, the fault runner and that file's equivalence explanations.
Any changed group is sampled again.

## Update 7 implementation and controls

The new K modules import public records from types.lsrk. The four
test entries import those modules directly. Their six tests also run
in the aggregate suite, so their counts overlap. The aggregate still
selects private dependency declarations from the immutable snapshots.

* **ffi.rs** now passes callback presence, the exact context and the
  closing flag to aw_wake. Its reference calls the original fire and
  Drop, recording the callback and context independently. The resize
  state machine checks dimensions, layer presence, thread and completion
  before forwarding. K named operations work for a closed choice.
  The caller's C targets and cross-thread lifetime are still external.
* **hosted.rs** now stores the previous anchors in nested numeric rows.
  K compares and replaces the list and controls position retention,
  focus and cancellation. A second pass removed the native held-key
  list. A key cursor selects two-row windows and moves later entries
  into the gap after a removal. Repeated presses move to the end.
  The host lends byte buffers and passes the requested input to Sim.
  A zero-length name occupies a real row. The test compares each state
  against the original apply_batch and held list, then checks the full
  cancellation sequence. Names include a NUL and a 65,538-byte value.
* **lib.rs** no longer stores a retry Option<String>. The mutex protects
  the K inbox and the backing bytes. The window operation works on u64
  lengths. A short bounded take may be followed by an unbounded take.
  Copying a rejected record costs an extra allocation or resize compared
  with moving the original String. A changed-answer probe deliberately
  splits a multibyte character across 16 MiB windows.

The generated float inputs include both zero signs, infinities, NaN,
signed subnormals and random bits. The checks compare NaNs by class and
other results by bits. The tests also check original Rust equality for
anchor decisions, which treats signed zeroes as equal and NaNs as
unequal. A single generated case can exercise many inputs. Generated
byte-copy comparisons use the original source bytes as their oracle.

The generated binding control now varies a scalar of each result after
a native return. It tests detection of a stale answer at the binding
boundary. It cannot prove that arbitrary handwritten caller code uses
every result. Eleven separate probes drive the actual adapters with
ordinary and altered K archives. The four new paths check signal
context, retained pointer Y, pressed key bytes and retry payload bytes.
The strict combined gate and a separate named failure-set comparison
preserve failures even when matching stock.

The [before](oracle/bench-before.txt) and [after](oracle/bench.txt)
event conversion pairs have the same checksum. The before medians
were 13,090,250 ns Rust and 21,572,917 ns K. The after medians were
4,282,209 ns and 3,810,000 ns. Median process peaks were 6,111,232
and 6,094,848 bytes before and 6,111,232 bytes for each arm after.
The clock algorithm did not change. The host was shared and the
ordering reversed, so these timings do not establish a speedup or
measure the cost of holding records or keys.

On the final Update 7 code Lean approved 285 of 380 sites. The 95
runtime checks comprise 61 arithmetic, 18 bounds, six call requirements,
nine slice operations and one divisor. Of those, 75 are local, 14
belong to base and six to game/host. The seven additional residuals
since the unchanged baseline are six counter operations in aw_keys and
the call from aw_stash to the capacity-checked copy. The total number
of approvals rose by eleven. The linked suite also passed independently
with both Rust tree variables unset. Wasm used 105,712 bytes with the
default stack.

The initial integrated attempt stopped before the suites when the
negative-control generator passed integer zeros to a typed row slice.
The follow-up with the key table caught a test helper compiled without
its test-only import. Both builds stopped with a nonzero status. The
corrected full run passed all 11 adapter probes in both builds. On the
named Apple test threads, 17 cases used aw_history, 11 used aw_keys,
seven used aw_touch, six used aw_wake, four used aw_stash and two used
aw_resize_request. Those are overlapping observations. Stock and
integrated each passed 73/74 in the default run, with the same M4
failure. See REPORT.md and oracle/resume.json for the isolated results.

## Second independent audit

The reviewer found no divergent K answer. See AUDIT-RESPONSE.md for
the runner failures and their regression tests. I reproduced the exact
aw_cues bypass. In the optimized overlay the live change disappeared
from rendered_aw_cues_1. The ordinary runtime probe still passed, but
the changed archive delivered 32 instead of the expected single cue.
This is why observing only a successful return cannot establish use.

On the audit repair commit the clean macOS clone kept its working tree
clean with a symlink to the external build directory. The full command
passed parity and recorded strict_pass false. Both default Apple runs
failed M4 with three pictures and no refusal. Both Chronobounce runs
passed 7/7. The anchor repeats passed 20 each in stock, integrated and
traced builds. These isolated copies additionally wait for Picture.
The default suites retain the original assertions and timing.

## Save and message assembly after the second review

The EXAW writer must preserve Rust's length casts and still append
every payload byte. Passing the whole save through one ABI slice
would narrow the combined length. The previous driver placed the
three metadata windows itself. The current K operation aw_piece
selects the input, offset and byte count for each transfer. The same
operation orders prefix, detail and suffix for dynamic diagnostics.
aw_loan and aw_stash write the selected range in windows up to 16 MiB.
A zero-length payload is distinct from the terminal slot. Rust still
allocates the Vec, lends ranges and converts the finished UTF-8.
Opaque Fragment and platform error formatting still require Rust.

The fixed tests include a logical 4,294,967,297-byte section, both
adjacent invalid metadata lengths, empty sections and termination.
The million-case Rust comparison exercises the actual split writer and
message assembly. The assembly sweep refused 40/40 with the focused
command. All other groups retained the same focused tests and stamps.

The separate large-buffer probe compared 12 combinations of empty,
short and multi-window sections against the single-call K writer. It
also checked a retry and a message containing a UTF-8 character split
at the loan boundary. All passed. This is additional consistency
evidence, separate from the Rust differential. Run after ./check.sh k.

```sh
q="$CARGO_TARGET_DIR/aw"
mkdir -p "$q/large"
cp oracle/large.rs oracle/adapter/assembly.inc "$q/large/"
cp "$q/abi/world.rs" "$q/large/k.rs"
rustc --edition=2021 -O "$q/large/large.rs" -L "$q" -l static=world -o "$q/large/check"
"$q/large/check"
```

The nine event-time pairs had medians of 4,290,417 ns for Rust and
4,172,292 ns for K. The five peak-RSS pairs had medians of 6,111,232
bytes for both. Every arm produced checksum 8956586666667008.
These are event-time baselines only. They do not measure save throughput.
