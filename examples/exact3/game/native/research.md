# Native host experiments

## Held metrics

The oracle runs the fixture from held.rs with a recording call at the
three original sites. Additional images exercise both sides of each
clipping predicate, odd widths, exact percentile thresholds, a trailing
byte and a saturated dimension product. A malformed input returns a
status to the adapter before publication. Rust panics at its public
boundary. K uses the input ABI's u32 length, so images spanning more
than 4 GiB need a segmented interface. The nonnegative integral
histogram sum can be compared with the unrounded quantile threshold.
The bin round uses the fractional remainder to avoid double rounding.

The first comparison is isolated. The Rust harness compiles the exact
function and record extracted from the pin. This avoids charging a GPU
build to the arithmetic workload but misses crate integration. The
histogram occupies 1,024 bytes of automatic storage in K and 2,048 in
Rust. Each ABI call returns eight words in caller storage. Neither
algorithm uses heap allocation. The benchmark alternates order with a
second Rust measurement per pair, retaining warmup and noise. It cannot
establish parity on a shared machine.

## Host ownership

The source adapters must keep graphics objects, OS handles, platform
callbacks and Rust trait objects on the threads required by their APIs.
See coverage.csv for behavior that has yet to move. No dependency
stand-ins in the metric implementation.

The [initial samples](oracle/bench_initial.csv) gave median 67.8 ms
Rust and 492.1 ms K per 100 images. The [update 4 samples](oracle/bench.csv)
gave 156.6 ms Rust and 1,176.0 ms K. The second Rust measurement in
the latter run ranged from 44.7 to 281.9 ms. Each run had 11 matching
output pairs. The K implementation is substantially slower here.
Different shared load prevents attributing the increase between runs
to either compiler.

## Save and picture bytes

K checks the save signature and both little-endian lengths before
publishing three offsets. It accepts a suffix, matching the source.
PNG output streams filtered scanlines directly into stored blocks,
uses Adler-32 over the filtered bytes and base 005 checksum.lsrk for
IEEE CRC-32. The size query precedes allocation in the Rust carrier.
The first replay passed 93 tests across the three engines including
short buffers. Large block transitions require a separate native test.

## Deadlines and write recovery

The duration pair avoids u128 conversion. The late path subtracts powers
of two of the period and skips all expired slots. Rust's periodic clock
uses a minimum step of one nanosecond only when a deadline already exists.
The 62 tests include the overdue case, a period of zero, saturation, clock
conversion and Metal restart timing. One kmutate change to the zero-period
guard timed out. Frame metrics initially missed the exact half-bin at
RGB (0,41,44). The oracle now includes it.

The directory writer requests each callback, temporary creation, write,
file barrier, rename, parent barrier, step record and cleanup separately.
The oracle executes the original Writer on disk with crash points and
quota injection. It compares step order, publication, temporary residue
and refusal. An early harness run named the working directory after the
executable, which made create_dir fail. Separate names fixed it.
The callback, handles, step log and parent path are still Rust carriers.
The opening sequence and other store operations are separate responsibilities.

## Command parser

K consumes typed argument tokens, retains a pending option even for a
value beginning with dashes, requests path handles by one-based index,
decodes sizes and numbers with vendored base 005 and publishes only after
checking grouped inspection constraints and clock modes. A positive double
may narrow to zero or infinity. Presence flags are separate from payloads.
The first 86 comparisons use Command::parse and the grouped target cases
in tests/hostless.rs. Rust still owns the argument iterator, PathBuf
carriers and message formatting. Only the native overlay runs the games.

## Pointer, displays and world

The pointer oracle exercises the Cursor and Side interface without an
actual window. It includes the four-event word test with 4,096 sequences.
K requests locking, confinement and visibility, decides who receives
motion, and preserves the wheel scale until the application consumes it.
The Rust carrier holds the grab, releases it in Drop and runs winit.

The world oracle compiles turn and observe over a scripted display
and session. This permits combinations of loss, readiness, acquisition,
debt, rest, clock and coverage independently. It cannot prove the
lifetimes, wakeups or command fences in a live session. K now requests
follow, readiness, simulation, service, upload, draw and rest. The
carrier translates time and retains the Turn. Recovery returns 4 both
on a terminal refusal and when a mutant increments 3. That boundary
change was equivalent. An earlier stop after two retries is observable.
The display oracle includes separate actual functions for texture
matching, admission fallback, display need and Vulkan renewal time.

## Names, assets and scripts

Vendored game/durable/name.lsrk validates filenames before the base 005
hex codec. The reload decoder allows mixed case. The directory decoder
rejects aliases. The shelf tests use the original debug path lookup and
pixel transform and the data writer for the argument envelope. The
sequence tests use injected responses. A Game's typed args, the session
and the origin callback remain Rust. Host I/O returns complete buffers.

The game/input control vocabulary is copied unchanged. The parser uses
base 005 text, fields, number and codec, retaining the previous tick
until an entire line passes. It preserves an arbitrary key's spelling by
span, rounds positive sizes by extracting the binary significand and
accepts a plus before a single hex digit as from_str_radix does. Four
script literals come from tests/hostless.rs. The recording isolates the
original enum parser and repeats against the linked crate. The driver
performs str::lines, reconstructs public events and formats failures.
The first Rust isolation scaffold missed Copy on Phase (E0508). Matching
the source derive fixed it. In an early link probe, indexing libraries by
name dropped distinct versions of objc2 and rustc reported E0463. Passing
all Cargo artifact directories fixed the probe.

## Store, restore and examples

Open walks missing ancestors, requests each creation in reverse, and
requests the parent barriers before cleanup under lock. The directory
trace uses a normalized count after Rust checks one barrier per parent.
The blob oracle includes missing files, malformed names, the skipped
flush fault and failed directory opens. K keeps the first error across
unlock. An unsuccessful unlock after put never undoes a published blob.
The filenames are lent as fixed 65-byte slots. K orders the index array
by binary insertion. This costs quadratic moves on large directories.
The actual test tree and original Rust library run in separate roots.

The example fixtures supply Drift's seed and Wharf's dimensions. K
owns initial options, the Wharf binding table, the bundle result and
pin comparison using gpu/manifest bytes and hash, and editor image and
resize decisions. The platform gates in three wrappers have weak
evidence. Rust cfg still determines what a binary can link. No Linux
Vulkan device or interactive editor has been exercised. The macOS
admission and prepare oracle uses the original functions and a scripted
device. The conditional executor types in screens.rs are platform
surface. Image equality does not prove the application presentation path.

The restore harness runs the actual restore body with fault-injecting
session, settings and store operations. Its trace checks when malformed
content gets deleted and when the session is remade. No generated game
registration code is considered ported.

## Event dispatch and reload

The event oracle injects the original World::apply into a host with
recording display and input operations. The state mask distinguishes
coverage, minimization, suspension and close. Output flags request
effects after the new state has been stored. The test checks ordering
only through recorded effects and final flags. Side effects in a failed
callback still need the complete session. K chooses the wait class and
whether to acquire again after input has invalidated a held texture.

The reload field readers are deliberately narrower than a JSON decoder.
The pin uses the first matching quoted key, prefix booleans, a restricted
decimal grammar and backslash fallback. For example, an exponent after a
float does not belong to the parsed prefix. Both JSON writers use six
bytes for escaped backspace and form feed. A standard JSON codec would
change these answers. K validates the extracted string and charges the
exact escaped output length. Input lines and game actions remain Rust
strings. The typed session operations, transactional adopt and automatic
flush still execute in Rust. The mask tests do not establish wire
compatibility for a complete reload session.

## Build observations

All joins follow modules and oracle/replay.py. Vendored base/fields and
the duration record have one declaration each. Cross-file record imports
help share declarations but cannot provide a callable object or the
generic game operations. One joined translation unit supplies the
private helpers and a single generated Rust ABI. The crate needs no
Rust source for its K build. A build of the wasm32 library proves code
generation only. No wasm host implements the executor callbacks.

## Shared updates and mutation findings

The initial trials used base 005. The current code vendors fields,
number, text, codec and checksum unchanged from 006. It also carries
game/durable/name, game/input/control and gpu/manifest bytes and hash
from the integrated branch at f871cbfb9. The new base_unhex accepts a
leading plus on a two-byte pair. This matches script arguments. Reload
still checks each nibble first, and a durable name decoded with such a
plus necessarily contains a control byte. The source grammar rejects
that name. No forked shared types are used.

The initial sampled faults missed RebuildSkipped in command parsing,
a final stored PNG block of exactly 65,535 bytes, the metric half-bin,
and a false literal at the end of a reload field. The test now records
all debug seed names, exercises the final block helper, adds an exact
rounding case, and supplies unclosed object prefixes that end at the
last field byte. The pacing timeout motivated a bounded deadline loop. Replaying the
guard with step.seconds!=0 instead of step.seconds==0 on update 4
failed test_gn_pacing_24 in all three arms (61/62 passed).
The mutation reports keep the original misses. The default check also
plants the corresponding faults. These are sampled faults. This is
not an exhaustive mutation audit.

The host frame inspector accumulates direct counts with two u64 limbs.
It excludes indirect spans and counts an inverted span as empty. The
fixture and the two altered draws in held.rs contribute records. The
capture state machine decides whether to run another script line, serve,
advance, wait, reacquire after loss, report, return a picture or refuse.
A consumer forces a single tick. The driver keeps Frame and Drawn values.

## Report fields and publication

The publication module takes the encoded frame bytes. The length
word preceding the bytes matters. Calling game/data's raw gd_digest
would hash a different stream. The unit vendors the original game/data
types, digest and text modules at 2cd2451f3. K selects the held output
sequence and propagates the first failure. It also spells the owner
keys, checks the visible rectangle, bounds the seen list and writes
finite values with base_display using Rust Display rounding. The
fallback for a nonfinite field is the literal 0.0. Instance key strings
must have an exact little-endian length and valid UTF-8. The hex
fallback includes every byte. A short output retains its original bytes.

The 331 cases include 35 hashes, 12 numeric spellings, 16 owners,
5 capacities, 48 rectangles and 215 publication traces. The storage
oracle executes the original write_capture and write_with functions
with faultable callbacks. The capture bytes are markers for operations.
This comparison checks publication order and termination. PNG and
envelope bytes have their own tests in the main unit. The first
trial used a separate library and 315 cases. Testing rectangles with a
negative origin added 16. The update 4 build joins the output module
with the rest and installs it in the held.rs adapter. This also reuses
one base number implementation. The outer JSON assembly and its maps
are still Rust. The boundary pairs u32 input lengths with a u64 byte
count so even an oversized hex key has an unambiguous size query.

## What still depends on Rust

The port has no local replacement for a missing upstream shared type.
Only the helpers called by the portable implementation are copied.
All remaining game, GPU and window APIs in the adapter are Rust
dependencies. The private display, clock, session, renderer, writer and
fixture models under oracle are test doubles and never ship as K.
The production missing interfaces are typed game construction, access
to view and renderer state, callbacks with captured values, lifetime
and destruction of weak senders, platform event and surface handling,
and thread transfer. Event decoding, native resource management and the
live driver's outer scheduling still use those Rust APIs. K currently
borrows fixed-width buffers, leaving vector growth, ownership transfer
and typed object storage in the carrier. Native frame encoding, the
report's ordered maps, fixed precision metrics and terminal messages
are outstanding too. The prototype is insufficient to remove the Rust
native crate. Some of this work is feasible with more request protocols.
The syntax probes document narrower representation limits.

The additional direct probes used unmodified test files against the
twenty-module adapter. After building the example programs, all 123
cases in durable, relative_store, default_store, reload_stdio (debug),
turns, hostless, arrival, live and session passed. This was a diagnostic
during the build. Only the Cargo runs are eligible integration evidence.

## Differential and integration boundaries

The joined update 4 replay exercised 2,335 recorded answers and 23
private K checks. The second Rust pass linked the pinned native crate
and matched 417 records. It included 24 metrics, 97 script, 148 command,
57 store and 91 codec records. Of the codecs only 14 PNGs used the
public API. The 77 save-envelope cases still call a private body in
that binary. Many of the other oracles use original source spans with
substitute receivers to reach failure cases. Those spans can miss a
change in receiver behavior. The host test pass checks a different
property and alone cannot give full vector coverage.

The 21-module adapter passed 241 native tests and ignored 22. The
additional native-sound run passed 33 and ignored one. Each of its four
quiet tests failed at the unmodified 60-second watchdog. In a separate
one-test run, both the original Rust host and the adapter failed the
unseeded case with less than a second of CPU time each. Only the start
of the session crossed K in that run. The scheduling explanation is
plausible but unproven. See BLOCKERS.md for the paired timings.

The native runtime trace records the first call per binding and thread.
Repeated calls on the same thread collapse into one entry. Replaying
a test alone lets us also attribute calls without a named thread.
This proves a runtime crossing for that case. It does not show how
much of the test's result depends on K, or how much of its Rust file
is still required. Only the entries in oracle/scope.tsv are candidates
for runtime credit. Isolated decisions stay at build credit unless
the corresponding bodies were installed and observed.

## Compiler update 5

The full verification attempt under 91ed8193 rejected 17 functions,
starting in base_scale10. The two installed checker files compared
equal by SHA-256 even though the compiler announcement calls for
a changed checker. The remainder-loop reproducer is in repro/rem.lsrk.
The measurements for 9d7587d8 remain attributed to that pin.

At 09:59 Pacific the installed checker digest changed. The original
seven-line reproducer then verified. The unchanged 21-module join
built for native and wasm32 with 1,081 approvals and 626 residual
sites. A standalone three-arm replay passed all 2,358 tests.
The [update 5 benchmark](oracle/bench_update5.csv) had 11 matching
pairs. Median time in milliseconds per batch was 234.8 Rust,
1,556.5 K and 242.6 in the second Rust timing.

## Guide and native runtime calls

On 9d7587d8, all 22 exact-game-guide tests passed. The guide linked
the same overlay and reached six bindings. Its end-to-end game called
gn_capture. The native tests entered all 60 distinct bindings required
in oracle/scope.tsv. A second pass over 22 tests used a separate trace
directory per test, so a child running Drift or resolving a default
store could be matched to its parent. Only ten test files, comprising
99 cases, have evidence of a call in every case. The 13 source and
example rows with runtime evidence are all partial. The remaining
17 partial rows have build credit only. The failure in native-sound
is preserved separately.

## Final run on 91ed8193

The check driver rebuilt the Rust vectors, ran 5,000,010 stress
comparisons, passed all 2,358 cases on three arms, refused all 35
seeded mutants and matched the same 417 linked records. The native
tests passed 241 and ignored 22. The guide passed 22 and ignored none.
Native-sound passed 37, failed 0 and ignored 1. The recorded
exit code for that package is 0. The native bindings recorded
62 distinct entries. The trace covers all 60 required bindings
and the same 99 tests in ten files. The inventory audit also compared
the vendored sources with their upstream versions.

## Follow-up under 335a4d45

After the merge, none of this crate's files appeared in the silent
findings or stale base lists. The 289 joined declarations were unique.
The six calls with nonliteral eq_at needles all guard their extents.
The compiler includes the variable-needle correction. Six additional
checks change the signature, flag, operation, field key, catalogue
digest or pin while preserving its length. The joiner checks for
duplicates on each build. There are no Slice[i64] parameters or f32
arithmetic chains with a floating literal. The largest fixed numeric
array in the implementation is the 1,024-byte histogram. The wasm
build checks frame size. No Rust serde derive handles a ported format.

The follow-up benchmark on this machine used the same eleven pairs,
with medians of 150.1 ms Rust and 1,005.4 ms K for 100 images. The
second Rust median was 112.7 ms. The histogram footprint is unchanged.
The machine was shared and K remained slower. The samples are in
oracle/bench_update6.csv.

The example oracle records the native launcher bodies against typed
fixture stand-ins. It sees the selected title, launch values, producer
order, optional shader lookup, failure, admission and transfer. Original
Rust controls application configuration in the oracle. In the adapter
these decisions come from launch.lsrk. Host storage for a title with
static lifetime is initialized once per example process. The gate
oracle reads Rust's conditional platform and message and records both
supported and unsupported examples. Only the actual machine's linked
executor runs. The editor protocol includes the missing and refused
files and a matching flag after earlier arguments. A successful
interactive drawing session remains untested.

The directory listing used a second array of 65-byte slots and binary
insertion. K now requests the next entry, filters it, and runs a
max-heap over indices. Only two strings cross each comparison. Rust
stores the external list and performs the requested swaps. The iteration
refuses read and type errors and skips non-files. The remaining u32
count bound and typed step log are documented in BLOCKERS.md.

For the cursor, demand, grab, release, suspended and focused transitions,
the visibility sequence and the diagnostic are emitted by K. Rust
owns the actual Window handle. Its Drop implementation starts the K
release protocol during unwinding. The unmodified Screen test objects
exercise refused grabs and restoration. In the differential harness
4,096 four-operation words cover the capture and contact paths.

The implementation has explicit requests instead of callback objects
at the host boundary. Update 6 supports a private function argument
with a statically named target. Capturing, storing and later invoking
a Rust closure with its original lifetime still requires an opaque
host handle. BLOCKERS.md identifies the affected ranges and the
smallest rejected forms. The byte-array and index workarounds remain
appropriate for the joined ABI. A simple Arena can be lent to a K
sibling but its generated Rust file has no callable owner binding.

The generated differential now includes a million inputs per text
operation for the script, reload string, bool, u64 and f32, quoting,
operation tags, catalogue lookup, manifest pins and editor flags.
The operation tags use a table drawn from the Rust dispatch. This
does not exercise a million full reload sessions. The existing five
million envelope, command, logical name, file name and reload hex
comparisons and ten PNG cases also ran. The K replay after the last
test change passed on all three arms, 2,458 of 2,458.

The five implementation files supporting the completed-file candidates
received 194 additional kmutate trials. All 34 Wharf trials and 40
each for the bundle, launch and gates were refused. For the pointer
module 39 of 40 were refused. A failed lock could take the wrong
branch in the mutant without the old assertion detecting the request.
The new assertion requires the confined request. With that change the
original passes 120 of 120 and the same mutant passes 119, failing
test_gn_grab_protocol. The initial sample files are kept unchanged.
Some samples preceded the switch to Update 6. The check also seeds
its own faults on the compiler it runs with.

The sample reports for the changed partial modules examples and store,
and the changed tests in command, envelope, reload, script and shelf,
were refreshed on 335a4d45. All 28 additional faults were refused.
The earlier reports for replaced groups remain in Git history. The
Wharf keys sample finished under 91ed8193. The bundle and launch
campaigns overlapped the deployment at 11:57 Pacific, so their logs
do not establish a single compiler revision for every trial. Gates
and pointer finished on 335a4d45. Only the three-way replay and the
check's own 43 seeded runs are used as current differential evidence
for every group. The 222 new kmutate trials are sampled, not exhaustive.

## Integration outcome on Update 6

The full run reached Cargo with 417 linked comparisons matching the
corpus. The first native build failed on the FnOnce admission handle
in the Wharf example. See BLOCKERS.md for the compiler output. Sound
and guide passed in that run. After fixing the forwarding code I used
the integrate entry of the same driver. It reverified the source,
compiler binary, Rust version, pins and proof against the recorded
differential run. It rebuilt both targets, repeated the linked and
bypass comparisons and ran all three packages. The temporary overlay
used the earlier private workspace path to reuse Cargo compilation.
The original and faulty cursor programs also ran again. No test or
K implementation was weakened or skipped for this retry.

The successful run has 223 thread rows and 22 isolated case runs.
In the native suite 68 different generated bindings recorded a call.
With the launchers there were 70, including the 69 required entries.
Guide entered gn_capture in guide_game_runs_end_to_end. All 99 test
functions in the ten credited files have a direct or isolated trace.
No credit was assigned to a file with only some cases observed.

The ordinary and Metal Drift hashes both read 205bdf0c579be3a0 and
the corresponding Wharf hashes both read ee25497b02135c42. This is
a one-tick held simulation without a screenshot. The Vulkan wrappers
executed the platform refusal on this machine. Two directories in
place of files reached the bundle error emitter. An empty shader key
table with unrelated manifest bytes reached the Wharf pin refusal.
The editor stopped at its missing file. These checks do not qualify
a display, physical GPU, successful shader bake or interactive editor.

## Moving state and collections to K

This pass began on 335a4d45. Before any work on the implementation,
the old suite regenerated 2,421 vectors and passed 2,458 checks in
three arms, 43 seeded faults, 417 stock comparisons and 300 Cargo
tests with 23 ignored. The final inventory check caught a stale copy
of game/data/types.lsrk. I copied the integrated file unchanged.
The compiler subsequently advanced to 3214567e. The driver checks
the version 2 entry list, each test name, all three execution arms
and the absence of invalidations in each joined replay and mutant.
The separate cursor reproduction still checks the named failed case
and process exit. Each named program contains tests.

The vendored base files match snapshot 007. In particular, the
duration ranking calls base/order on IEEE order keys. The shader
prefix decoder is the unchanged game/render-core/keys module with
game/data/codec. The SHA implementation is gpu/manifest. Rust BTreeMap
remains in reference comparisons and in unrelated host code. In the
adapted held report, K replaces the three ordered maps. The palette
uses a byte radix ordering. For part numbers and producer rejections,
GnGroup holds two adjacent spans. A heap of indices orders the pair
of spans lexicographically with original position as the tiebreaker.
Each equal run yields a count, representative and occurrence ranks.
The shim copies UTF-8 bytes into contiguous backing storage and lends
it with row and result buffers. It still writes the outer JSON.

The largest file, world.rs, now charges a turn before ready can fail.
GnCounts records counters, the first frame and sample count. GnDemand
tracks the last cursor publication. The batch protocol consumes
wait, delivery and disconnection completions. It never calls a
consumer across the ABI. The window code packs pressed keys into
a unique ordered byte sequence with lengths and a replay cursor.
The staged reload parser and writer exchange GnAction spans with the
session. GnReplace owns the replacement request and retry number.
The attempt is incremented on retry only. Tests exercise attempts
zero through 1,023, exhausted retries and maximum process IDs.

The submission and notice modules select recovery and render remedies.
K builds the Metal archive name, chooses the Vulkan device-loss prefix
and marks surface faults to discard. The caller retains the objects
and runs the selected operation. The Linux implementation has not
run here. K emits screen selection, stored-data and asset diagnostics
and resolves priority when both applications shut down. Atlas keeps
its current extent, logical handle and sheet selection in GnPreview.
The Data resource and game registration stay with the Rust world.
Wharf Metal checks the full key prefix before the optional build pin.
Wharf Vulkan uses the original census digest, checked against the
fixture during overlay creation. No new row is labelled complete
on the basis of these partial interfaces.

## Comparisons and fault history

The linked comparison and the extracted-body comparison answer
different questions. The latter compiles the pinned Rust routines
with the minimum surrounding definitions, including the shader-key
encoder and decoder, SHA, wheel conversion, timing sort and action
parser. The group, palette and key stress programs use standard Rust
collections as models. Their generated inputs supplement the recorded
text vectors. They do not count as individual Cargo tests.

The first wheel experiment accepted any two NaNs. Requiring all 64
bits revealed 528 differences. The original typed K operation mapped
the signed payload to a canonical NaN. The new interface carries raw
scale bits, detects NaNs without floating-point operations and quiets
them while preserving every other bit. The scale of a line event is
irrelevant. The generator explicitly supplies f32 subnormals in line
events as well as f64 subnormals in pixel events. The rectangle
predicate receives each f32 edge in each coordinate. Rank selection
compares the five chosen values by bits. See the short program and
failure logs in BLOCKERS.md.

The first grouping sample missed unconditional sifting and rejection
of an empty first field. Descending keys and empty pairs exercise
both. A lone commitment distinguishes a committed reply from an
unrelated reply. A trailing seven-byte label exercises the exact
remaining-length boundary in the Vulkan refusal formatter. All four
changes were followed by focused samples. The empty shift in keys
is an equivalent mutation documented in mutation-survivors.tsv.

## Mutation provenance on Update 7

The [sample ledger](oracle/mutation-pins.tsv) separates the current
file samples from archived first attempts. It attributes individual
files to their recorded campaigns, or to the historical rollout
window when only the time of the sample is available. Capture, bundle
and launch overlap a rollout. No single pin can be established from
their logs. All inherited reports remain unchanged for modules with
no implementation or test changes. The latest admission sample
repeated all 14 mutations under a single compiler 3214567e because
the first pass overlapped its deployment. Both results are present.

Of the 401 trials in the 44 per-module reports, 397 were refused,
three survived and one timed out. The historical metrics and PNG
cases have regression tests and explicit mutations in the main
check. The historical pacing timeout and its repeat are discussed
above. The key mutation is equivalent. In the latest reports for
the 21 modules changed in this pass, 130 of 131 were refused, one
was equivalent and none timed out. Full-suite mutations are a
separate experiment. The archived pointer sample precedes the
stronger fallback test. The archived group sample precedes the
empty field and descending order checks.

## Final run on 3214567e

The corrected full run exited 0. The native and wasm32 release builds
used the same joined source. The native proof contained 1,456 approved
and 850 residual sites. All 2,490 tests passed on three arms. All 69
explicit mutations were refused. The 417 linked comparisons, 300
unmodified Cargo tests, 11 example probes and runtime audit passed.
The stricter wheel comparison passed two million generated pairs of
Rust and K results. The cursor retry mutant failed its named test.
A separate probe in repro/nan.lsrk still fails on all three arms by
design. It uses the plain expression that lost the NaN payload.

The 225 trace rows cover 84 native entries, 19 in native-sound and
six in guide. The programs overlap. The full reload transaction must
hit the action reader and writer together. The launcher checks verify
the editor and Metal admission refusals absent from the native tests.
All six base files still match snapshot 007. The final measurements
are in oracle/bench_update7.csv. The two Rust runs bracket a noisy
shared workload. Their medians differ by about 34 milliseconds per
batch. The histogram comparison measures storage for that array only.

## Independent checkout preparation on 3214567e

The pre-edit archive at b1514f676c passed 2,490 K tests on all
three arms and matched 417 stock cases. It exited 1 on four sound
watchdogs. A separate unmodified stock run later passed these tests.
The logs in BLOCKERS.md distinguish these runs. No test time limit
was extended. The aggregate repository gate also timed out. Its four
constituent commands passed separately.

The new check accepts tool, cache and tree locations through its
environment. It reads Cargo artifact paths from the build messages.
It keeps generated overlays, proofs, trace rows and new copies of
vectors outside the checkout. I also ran the build with RUST_TREE,
EXACT3_BASE, LANE_ROOT, KPORT and EXACT3_PIN unset. The source and
IR digests agreed with the full check. The command list in the
full evidence includes rustc --version for the Rust reference. The
K-only build has no such command.

Metrics and publication now use typed f32 values at the arithmetic
and comparison sites. Two additional tests exercise bad dimensions
together with short output, unchanged output on failure, maximum
width and height, the white endpoint, signed zero, adjacent rectangle
lengths and nonfinite values in each coordinate. The generated float
comparison checks NaNs by class and every other bit pattern exactly.
The earlier strict payload regression remains in the K tests.

For the Atlas tick boundary I compiled the original Rust increment
and the shim separately from the UI. The harness compares the panic
outcome and the counter after unwinding at 0, 1, MAX-1 and MAX.
At MAX the K refusal precedes any state change. The shim triggers
the original Rust arithmetic under the active overflow setting. When
that succeeds it requests the K wrap to zero. Both checked builds
left MAX after panic and both unchecked builds produced zero. This
does not qualify the interactive editor for rung 3.

The adapter checks directory counts, key buffer capacity and other
integer conversions. Hex output uses bounded chunks to avoid a single
doubled slice. The one-slice shader decoder and directory counts still
have u32 limits. I did not allocate multi-gigabyte directories or
shader bundles. The existing file-level partials retain those limits,
host object ownership and the remaining serde work.

Each generated wrapper was exercised with an early return. A second
control in a separate executable calls each wrapper normally, changes
the result at the ABI boundary, then repeats with a substitution of
the original answer after the call. The in-place case changes one
byte. This checks forwarding through the generated wrapper. It does
not replay the entire host suite with 119 separate faults or establish
that every host branch consumes every output. The case trace and
launcher probes are independent evidence of runtime entry.

The current kmutate samples for metrics and publication each rejected
eight changes. Animation, pointer and timing each rejected five. I
kept the other 39 module results and their historical attribution.
The ledger also contains three superseded first samples. Those are
excluded from the 44-module totals in REPORT.md. The timing samples
in oracle/bench_audit.csv are noisy. In particular the Rust control
median differs from the initial Rust median by 57.7 ms per batch.

The first clean run at dc0fbf2407 also failed all four sound watchdogs.
The control passed. Both binaries passed when run again side by side
(157.46 s adapted and 157.32 s stock). See BLOCKERS.md for the output.
All 283 files in the first archive's game/native directory were unchanged.
The benchmark covers this first build, before the shared encoder refresh.

The next merge added an RcSelection input to the shader key writer.
I refreshed render-core/types.lsrk and render-core/keys/keys.lsrk
verbatim. The admission decoder uses rc_bundle_end, which is unchanged.
The joined program now has two additional residual checks and the
same approval count. The five fresh mutation keys include the entire
vendor tree and the replay driver. Use fdcbffccfa for those keys.
None of their five joined test programs uses the key encoder. The
revised shared dependency was compiled into the complete test program
and the explicit admission mutation in the refreshed run.

## Refreshed clean run on c9ab88584d

I extracted git archive HEAD into a new scratch directory and ran
`./check.sh` there on macOS arm64 with GN_TEST_JOBS=1 and no LANE_ROOT,
EXACT3_BASE or GN_STAGE. The run exited 0. I compared SHA-256 and
nanosecond modification time for every file recursively under
game/native, including the nested crates in that archive. Both lists
contained the same 378 paths, hashes and timestamps. I copied the
resulting evidence and case log to the working tree after comparison.
The case log matched the previous committed log exactly. I then ran
the audit against the merged checkout. The six vendored base files
matched snapshot 007 and the other vendored files matched their sources.

The 2,492 K tests passed on all three arms. The cursor retry control
passed 121/121 before the fault and 120/121 after it. All 69 explicit
mutations were rejected. Native passed 241, sound 37 and guide 22.
The four quiet tests took 81.98 seconds combined. There were 23 ignored
cases and no failures. The native library emitted ten warnings. Runtime
traces covered 84 distinct native exports, 19 in sound and six in guide,
with overlap. Eleven launcher probes supplied additional coverage.
The entry table joins the binding names from the substitution trials
with scope.tsv and the package and example entries in evidence.json.
It credits 86 scoped entries at rung 3. The other 33 receive rung 1.
These are function counts, separate from the 69 Rust file rows.

I repeated the benchmark in that archive. All 11 batches compared equal.
The median paired K/Rust ratio was 5.00. See oracle/bench_refresh.csv.
The Linux and interactive paths remain unverified.
