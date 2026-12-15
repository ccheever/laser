# Replay port study

## Digest and envelope

The primary workload for this stage is 10,000 length-prefixed hashes of
the 1,891-byte legacy fixture per arm. Compare elapsed ns within each of
11 alternating pairs and retain every sample. Both arms borrow identical
storage and allocate no heap per hash. Each streaming state comprises six
64-bit words. This is a logical memory baseline, excluding stack spills,
allocator and process RSS. K includes the checked native call. The first
[run](oracle/bench.csv) took about 6.7 ms per K sample versus 5.7 ms
in optimized Rust. No parity claim on this shared machine.

The input is built with the pinned crate's malformed/cases.rs and legacy
fixture. Rust links the unmodified crate. Stock vectors are regenerated
under scratch and their SHA-256 is recorded. The comparison covers the
envelope up to its digest. A zero there does not validate a capsule.
Vendored game/data supplies streaming SipHash and byte matching. The core
types file is frozen. Both providers use private records or sums across
functions, requiring a fixed join even with native record import support.
The compiler pin comes from COMPILER.md. The source pin is supplied by
the lane because the reference tree has no .git directory.

Initial harness failures were missing transitive rlibs (E0463), missing
CARGO_PKG_NAME in components!, and 'clang: error: unable to execute
command: posix_spawn failed: No such file or directory'. Cargo uses
build/*/*/out on this host. Clang requests wasm-ld-21. A scratch link to
the toolchain's rust-lld supplies it. A nonunique mutation selector
also failed before the check targeted the replay call explicitly.

## Keeper

Keeper uses the directory example's reservation pattern. It inserts a pin
before releasing old pins, compacts in order and doubles spacing with
saturation until the cap holds. A K session owns the arena. Rust holds
opaque core Checkpoint objects in matching order and drops the pins K
released. The oracle compiles the unchanged reference keeper module and
feeds it real core checkpoints. Five traces cover history and replay
sizes, an offset start, cadence alignment and predecessor queries.
Freestanding C currently lacks LaserArena. Native parity includes the
keeper. Wasm runs the portable suite without the arena (reproducer in
the lane BLOCKERS.md).

## Record chain

K now owns both rounds of length-prefixed hashing, the two option tags
and the payload of each present fact. Rust still marshals core events
and constructs the tagged frame byte span. The legacy fixture exercises
pointer, axis, release and message payloads besides the pressed and
argument events in the current fixture. The local event reader walks
canonical game/core input bytes pending the events provider. It does
not implement Sim admission.

The first integration used RUSTFLAGS alone. Release replay and scenario
binaries passed, then rustdoc failed with E0433, 'cannot find module
or crate grbindings in this scope'. The adapter now supplies the same
external library to rustdoc.

## Tagged parts and divergence search

K classifies header, tick, crash and extension tags, measures counts and
writes the sealed envelope. Structural vectors cover both fixtures and
seven malformed binary inputs. This stage checks framing and record
invariants. It leaves full save inspection to core and chain verification
to a separate pass. The Rust adapter still maps fields, error arguments
and original bytes. The K search is a request loop. Rust answers calls
on two Probe values, including game-specific save differences. Eleven
traces compare requests, tick, chain comparisons and playback/fold deltas.
The K sort is vendored game/data. The first wasm build failed with
'undefined symbol: __multi3'. Boundary products now use explicit wrapping
within a bound established by division. No general wrapping policy changed.

## Reader and recorder

The first spill driver reported K and Rust archive lengths ten bytes
apart. Measuring the encoded event and record fields in the driver fixed
the expectation. Runtime replacements for the growth decision, supply,
slot bounds, archive sizing, replay and rollback gates passed 147 replay
and 68 scenario tests in debug, 101 and 61 in release.

Two fixtures and malformed line inputs exercised the text parser. The
first checkpoint requirement mutation survived with "2/2 passed" on all
three builds. Neither fixture held an optional checkpoint line. The stock
driver now records three ticks at checkpoint cadence one and requires
that it sees a checkpoint. The mutation is unchanged.
