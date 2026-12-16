# Game Android port study

## Pressure

The release oracle links Cargo's unmodified package and encodes the two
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
does not publish. File paths, locking including EINTR, OS error strings,
the read and write buffers and the initial directory setup are Rust.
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
