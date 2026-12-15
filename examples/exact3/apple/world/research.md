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
base 006. File names and payload comparison currently require u32 loans.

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

The build joins the needed declarations from 268 unchanged K files
across the dependency and base snapshots. Only game/host and base
declarations enter this library. The Rust game, mount, session, hosted
renderer, GPU device and Metal boundaries are still invoked in the
overlay. No hand-rolled substitute for another lane's guest world is
used. Local helpers cover checked addition, elapsed time, binary
Duration conversion, UTF-8 prefix selection, percent encoding policy
and target-specific request tags. The base snapshot provides the
underlying UTF-8 scalar, classification, rounding and percent routines.
The SDK detection was adapted from game/hosted. The per-thread call
audit follows the delivery experiment. A boolean or f32-bearing shared
record still needs the fixed join.

The first scene overlay also matched a fixture field and Rust refused
it with E0063, missing field visible. Limiting that edit to the hosted
world restored the fixture. The dependent audit first expected aw_open.
Chronobounce builds a RenderedWorld directly. Its test actually calls
aw_rendered, aw_notify and aw_record. The audit now requires those
three successful calls. The Rust test bodies, inline test modules and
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
