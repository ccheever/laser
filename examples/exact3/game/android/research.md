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
Capability vectors include each individual bit and random masks. Device
calls, native owners, success mapping for resize and platform-specific
construction still belong to Rust.

## Saves

The state machine checks the persisted sequence after the lock, handles
legacy migration before removal, reserves a mount before returning it
and advances the local sequence only on rename success. A stale offer
does not publish. K requests directory creation and repeats interrupted locks on the
same open file. It separates temporary write and rename for both a
migration and a current write. File paths, file ownership, the primitive
flock call, OS error strings and read and write buffers are Rust.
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
notice decisions have private control tests. The Rust pump still owns
its outbox, lease references, wake synchronization, callback execution,
removal retries and drive loop. Those paths are mixed integration.

## Input

The adapter lends the batch and fixed queue rows to K. K owns the live
length, coalescing, hold credits, keyboard contact compaction, deferred
focus gain, active pointer and controller reservations. Rust maintains
the sparse table and stores opaque contact vectors. The injected cost
callbacks in the private unit tests retain their original Rust types.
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
overwrite positions. The Rust host retains the World, observer, Rc and
slot contents. The device-zero and equal-capacity mutations have identical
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
wake and release flags, lifetimes of window owners, ordered outbox,
deferred removals, post inbox and callbacks. The K-only state tests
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
text is rendered in the shim. The mismatch diagnostic also asks the Rust
host to display the projected pixel dimensions.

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

## Results on this host

The replay contains 3,034 records including 16 example commands. The
mixed library comparison reproduced all 3,018 library records. The
three K builds agreed on 24 tests and Node ran the same 24 exports.
The native64 and wasm32 API each verified 178 functions with 499 sites
approved and 290 residual. The replay refused the 13 selected semantic
faults. The separate binding probe refused 50 skipped calls. The wider
campaign refused 460 of 466 faults. Six equivalent changes remain in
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
