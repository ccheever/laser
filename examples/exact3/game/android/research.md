# Game Android port study

## Pressure

The reference oracle links Cargo's unmodified package and encodes the two
independent levels after each transition. The fixed prefix includes the
trim, thermal and restart example in android_host.rs. A deterministic
LCG follows the boundary inputs. The API 34 mutant continues to accept
trim requests on the first API that ignores them.

The workload named in README repeats the 545 transitions 500 times per
sample. [Raw alternating pairs](oracle/bench.csv) include lookup, dispatch,
ABI and checksum. Both arms had zero Rust allocator bytes, the K kernel
uses scalar and record locals only. No C heap instrumentation or stack
high-water measurement. The K median was about 1.93 ms versus Rust's
0.66 ms, with several long K samples. One crossing per event and a
shared host limit what can be inferred. No replacement speed claim.

Cargo artifact discovery initially missed procedural macro shared libraries
and rustc reported E0463. Passing their search paths resolved the failure.
The compiler version comes from the running executable.

## Holder and keys

The Android test's entire 15-density sweep runs natively against Rust.
The three-arm replay uses sampled extents plus signed zero, nonfinite,
subnormal, out-of-range and random cases. game/host types and view are
vendored unchanged. The caller maps refusal tags to public strings.
The one-ULP adjustment can matter for an infinite quotient near overflow.
The key test initially expected 53 rows. All arms returned false and
inspection of the actual public table established 51. The order and
every byte of every name now come from the reference comparison.

## Mobile audio

The controller has one pending operation. An unpublished stream that
fails to configure or start must stop and drop before charging the next
retry. A failed resume closes without that charge. Separate continuations
keep the order visible. The oracle records configure, pause bit, start,
pause, stop, drop, disconnect and open in order, and checks externally
visible flags, delays and counts after every event. The ABI lends an
opaque Instant to the host for comparison and duration arithmetic.
The native tests also switch rates and render real PCM in the fixture.

## Vulkan

Linux can exercise the public device protocol with a double. The
matrix includes preexisting loss, loss during detach, rejected detach
with retained attachment, no attachment and the complete request order.
Capability vectors include each individual bit and random masks. GaTarget selects offscreen, Android attachment or resize and passes the
extent and id to the native owner. Device calls and owner acquisition
remain in Rust. Only the device double exercises actual detach here.

## Saves

The state machine checks the persisted sequence after the lock, handles
legacy migration before removal, reserves a mount before returning it
and advances the local sequence only on rename success. A stale offer
does not publish. K requests directory creation and repeats interrupted locks on the
same open file. It separates temporary write and rename for both a
migration and a current write. K writes file leaves, decimal sequence pairs and refusal messages. PathBuf
joining, the primitive flock call, OS error detail and the file and buffer
owners are Rust. The private test helpers still accept Read and File.
The shared integer reader and printer are unchanged from base 007.
The joining step omits the already satisfied fields import.
The native generated input comparison uses Rust's parse and prefix
operations for isolated private decoders. The differential for complete
public writes reads the actual file after each pair. The injected I/O
failures exercise the K continuation, without forcing a real disk failure.

## Carrier and frame host

The replay takes picture builders and the Forecast frame host from the
reference's tests. It checks the qualifying submission and pending barrier
after each reading, the lifetime drop counter across a drain, and actual
sequence numbers after publishing. Edge tie breaks, retry, wake and
notice decisions have private control tests. K owns the output and retry queues and sorted delivered pad ids. It
compacts live rows and requests growth capped at u32::MAX. The pump
retains Rust lease references, synchronization, input conversion, effect
execution and the drive loop. GaOutputs also replaces the host VecDeque.
Rust stores the original Output values in 32 externally borrowed slots
to preserve outputs() returning references. Rust executes the exceptional
sequence increment at u64::MAX under the workspace overflow setting.

## Lifecycle batches after the audit

The pump now lends the live input queue and both state records to
ga_batch. K reserves enough rows for the entire drain before writing
anything. A growth request leaves the input, counters, pressure and
output untouched. A deferred gain follows the events that filled the
queue. Start then emits a pressure snapshot. Thermal and trim bypass
pending input. Stop and destroy charge save credits through ga_post.
Rust supplies a lifecycle tag and timestamp, resizes storage and calls
the mount. This change leaves the ownership of leases and wakeups in Rust.

The new replay drives ga_batch on the 288 existing Rust dispatch records.
Fixed tests check payloads, ordering, compaction, growth retries and
destruction. The initial sweep missed the exact 65-event limit and an
unnecessary extra reservation on a stop. A full input batch and an
exactly fitting one-row stop now reject both mutations. The remaining
flag substitution has no effect on a drain. Five invalid-argument tests
cover short and long backing slices, an excessive count, reversed queue
bounds and an end beyond capacity. All twenty prior replay groups were
byte-identical when adding this module.

## Input

The adapter lends the batch and fixed queue rows to K. K owns the live
length, coalescing, hold credits, keyboard contact compaction, deferred
focus gain, active pointer and controller reservations. GaContact rows form per-key chains with a free list. Rust allocates
backing rows at K's request. The negative control injecting a concrete
HashMap visitor still uses a separate test-only Rust table. Neither the
normal table nor the event ABI handles over u32::MAX simultaneous rows.
The shell distance and reservation implementation is vendored with its
libm roots dependency. Invalid controller samples do not reach the queue.
The replay compares 36-byte input and output records, including the
queue length, active ID and holds after each command. A first replay
incorrectly passed unused payloads with controller removal. All arms
disagreed with its zeroed return fields. Encoding the actual removal
variant without unrelated fields fixed this harness error.

## Hosted games and readings

K selects the first matching game, orders constructor and restoration
callbacks, translates pointer and pad fields and computes the read and
overwrite positions. Rust holds the World, observer and Rc. Numeric frame and tick rows are
GaReading records. K selects the independent hash subscriber, stores the
payloads and emits chronological snapshots. The original generic ring
section is compiled verbatim in the stock harness. A separate overflow
harness initializes both implementations at u64::MAX with two live rows.
After writing the slot, K asks the host to perform the exceptional Rust
increment. This preserves a checked panic and the unchecked wrap with
either setting of debug assertions. A wrapped ring still has all its slots. The device-zero and equal-capacity mutations have identical
results, recorded in mutation-survivors.tsv. game/session supplies pad
axis conversion. Vendored game/data supplies the decimal and hex printers.
The joined build also needs base 007 text, fields and number.

Debug Rust with the readings feature supplies the report oracle. Release
Rust omits this module. The K reader counts all valid indices even after
the destination fills so a later bad token still wins over excess count.
The generated comparison checks a million strings including Unicode
white space. A mutation switching to signed parsing survived the first
standalone replay. Added the negative-one and maximum-u64 boundaries.

## Carrier accounting

GaCarrier keeps the lease id, notices posted in the current turn, saves
still owed, stopped and destroyed flags, and drop count. Each command
has a single effect. Stop spends its save before the handle can refuse,
then changes foreground only on success. A wake or window end request
prevents an otherwise eligible sleep. The host still owns the atomic
wake and release flags, lifetimes of window owners, post inbox and
callbacks. GaDispatch carries the two queue cursors and registered count. The K-only state tests
cover unobservable intermediate states. The hostless first-picture and
controller fixtures exercise real handles and leases in the overlay.

## Shader example

The oracle runs the example in a child process because argument errors
call process::exit. The K test compares command classifications from 16
invocations, including a repeated output, a missing last meta value and
both named games. The integration check also compares the exit status
and both streams. Directory mode panics on this host. The thread id and
panic site vary between builds, so the comparison starts at the bake
error. The attempted positive cases stop with "cannot run spirv-val:
No such file or directory (os error 2); fix: install the pinned SPIRV-Tools
2025.1". No successful write or verification evidence. Filesystem work,
game fixtures, shader tool calls and printing stay in Rust.

## Dependency and numeric notes

The byte comparison covers the unmodified Android shell input and
view, base 007 fields, number and text, base libm roots and its license,
game host view and types, game data types, text and digest, and game
session data. The local queue credit calculation was replaced with
ash_spare. No stand-in for an entire crate was used. GaEvent, GaSample,
GaPicture and the constructor and device request tags are local projections
of Rust event, reading, mount, world and GPU types. They carry just the
fields needed for these decisions. The driver still calls Rust for
opaque values, callbacks and unported operations. The game host refusal
text is rendered in the shim. The mismatch diagnostic gets projected pixels from
vendored K gh_pixels. Rust formats the density and dimensions.

Large pointer coordinates use the Android shell's f64 distance fallback.
On Linux x86_64 the K roots implementation matched libm 0.2.16 on all
1,000,000 distances between generated finite f32 coordinates. Platform
f64::hypot matched on 968,148 pairs and differed by one ULP on 31,852.
Among 470,621 comparisons with at least one absolute coordinate above
u32::MAX, 120 strict orderings changed. This is a real observable
difference on extreme coordinates. The port rule selects libm. The
normal quantized path compares integer sums of squares.

## Failures found during development

* The stock Cargo build initially reported "The file `alsa.pc` needs to be
  installed". The optional Linux helper resolves the installed runtime,
  reads its version and creates a scratch link and pkg-config file.
* A joined hosted replay missed base_digits. Joining the base number
  source in standalone replay fixed the build. Rust requires references
  to some exported records and passes smaller records by value.
* An audio mutation could leave the replay waiting for completion. The
  harness now bounds operation count and rejects unfinished traces.
* Faults in delayed focus, a full queue, historical samples, an empty
  move tail, reserving a release for a new touch and a zero-number legacy
  save survived earlier sweeps. The new state tests cover each. Two
  misspelled options and reentry after an argument error now have tests.
* The first integration comparison of stderr failed with AssertionError
  on the two general usage cases. The adapter said `<bundle.shaders>`
  where the original diagnostic says `<bundle>`. Corrected the rendering
  and selected the workspace's executable explicitly for each comparison.
* An evidence check refused stale input sweep line 20 after the move to
  ash_spare. The replacement sweep was running. Results are accepted only
  with matching source lines. The sweeps sample up to 40 faults per
  implementation file. They do not prove all possible mutations fail.

## Scope of verification

The check copies the Android package to the target directory and uses
the original workspace's dependencies. It replaces functions in that
copy only. Rust's crate-level forbid becomes deny in the copy to allow
a scoped exemption for the generated FFI module. The unchanged test
files and the original embedded test modules remain the oracle. The
test-only pressure, input and save controls can deliberately bypass
real operations to ensure a seeded bad implementation is detected.
The overlay emits warnings for imports and helpers used only in the
original bodies or test controls.

Skipping one generated Android binding at a time in a separate probe
must fail an assertion. These checks cover the ABI. They do not prove
every original integration test enters every function. The full library
vector comparison additionally exercises the Rust-facing API twice,
once in the reference and once with the K overlay. Device and Java
integration are outside the vector set. The test corpus is incompletely
harvested. Test coverage rows for mixed runs use rung 1 conservatively.
Neither Linux build supplies runnable dependent tests.

## Additional verification after compiler update 7

The pre-change rerun passed with the previous 3,034 rows, 24 tests
and 178 verified functions. The new implementation adds 288 pump
lifecycle steps, 768 keyboard transitions, 240 ring writes and 32
filesystem cases. Each file case publishes an envelope, checks the
exact stale refusal and reads back the aside file. The host trace
also checks the output schedule for 105 frames and a midstream drain.
The product startup test enumerates asset support, restored state,
opening and end-of-stream. It is an internal schedule test only.
No Android product has been compiled or run on this machine.

The native edge comparison supplies 1,331 combinations of density and
coordinates to Rust and K. It checks view fields, axes, promoted pointer
bits, motion admission and output bits. Inputs include both zeros,
subnormal values, infinities and NaN. The platform is x86_64 Linux.
The example grammar harness compiles the original argument branches
with diagnostic exits captured as tags and stops at the first device
or file operation. It compares one million argument lists and a million
queries each against find_game and chosen. Process output and exit
status use the separate 16-case unmodified executable comparison.
The malformed byte tests for the save and tick decoders are separate
from these UTF-8 argument and registration interfaces.

The binding probes deliberately skip each entry and separately perturb
a successful call, restoring edited buffers as well as replacing its
result. A substituted correct observation masks that perturbation and
must be classified as insensitive. Eight bindings used by the four
complete files have a second run through the actual shims with stock
Rust as the answer. Many other observations are private protocol values.
Only the eight public probes exercise end-to-end substitution.
The partial rows retain gaps in that evidence.

The build combines the private fragments into one module importing
the shared public records. New modules declare their own record
imports. The join normalizes them into a single sibling import per
root, including when a single older fragment is replayed. The sweep
index binds implementation files to the replay tests, vector bytes,
compiler pin and vendored sources. Native supplemental comparisons do
not replace or modify the archived three-arm replay suites.

The following issues were corrected during this pass.

* The first local filesystem comparison reused the same scratch
  directory and failed with AlreadyExists. The frame host comparison
  also reused the previous publication. Isolating the scratch roots
  produced matching stock and mixed bytes.
* Direct rustc linking of the CLI fixture initially failed with
  "unable to find library -lasound". Its search path now includes
  the same local link Cargo uses.
* The first final Wasm link reported "undefined symbol: memmove" on
  Clang 18. The layout launcher was copied unchanged to enable
  -mbulk-memory. The same 40 tests then executed in Node.
* Testing u64::MAX exposed the need to retain live rows after the write
  counter wraps. The new wrapped flag preserves both the lost count and
  the chronological snapshot. All four overflow and debug combinations
  agree, including after a caught panic. This comparison covers the
  reading ring. It does not establish parity at exhaustion of every
  other counter or for fields longer than a u32 slice.

One post-audit run stopped at the command grammar link with “crate
`x11_dl` required to be available in rlib format” and the same error
for `alsa_sys`. I had launched a separate stock Cargo test against the
same target directory while changing PKG_CONFIG_PATH. Cargo rebuilt
both libraries during the direct rustc step. The fallback now omits
an empty trailing search entry. I ran the stock and mixed checks
sequentially for the final comparison.

## Results on this host

The replay contains 4,373 records including 16 example commands.
The mixed library comparison reproduced all 4,357 library records.
The three K builds agreed on 44 tests and Node ran the same 44 exports.
The native64 and wasm32 API each verified 201 functions with 570 sites
approved and 395 residual. The replay refused 30 selected semantic
faults. The separate binding probe detected 68 skips and 68 answer
substitutions. The archived campaign refused 725 of 734 faults.
The nine equivalent changes and the reviewer’s equivalent clamp
mutation are listed in
[mutation-survivors.tsv](mutation-survivors.tsv). The declaration-only
types file offered no fault sites.

Cargo reported 179 passes in each mixed configuration. On this host
26 hosted pump, 5 hosted readings, 29 hosted touch and 20 hosted Vulkan
cases printed "not run, no Vulkan device" and returned successfully.
The stock build printed the same 80 messages. The executor test uses
DisabledSource and exercises the hostless wake path. Both dependent
binaries ran zero cases. No Android product claim or independent review.

The [end-of-port rerun](oracle/bench-final.csv) had medians of 0.774 ms
for Rust and 1.995 ms for K. All checksums agreed and the Rust allocation
counter again observed zero bytes on both sides. Timing is for the
pressure workload alone. This rerun and the original baseline were on
a shared machine.
