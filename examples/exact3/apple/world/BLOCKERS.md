# Apple world boundary probes

Compiler from lane-env, 9d7587d8. Each example is a separate input to
`$LASER check FILE.lsrk`. Host requests let portable policy proceed.

## Friction

### Host operations and callbacks

clocks.rs continuous_ns, host.rs layer binding, store.rs File and ffi.rs
dispatch need native operations. Wanted a typed effect import.

```
pub fn aw_clock() -> u64:
	return clock_gettime_nsec_np(4)
```

```
[LSR0102] Error line 2:2 (27..58): unknown K function `clock_gettime_nsec_np`
    hint: Declare the function or import it from its defining module.
```

lib.rs Sides::wake and WorldMake need indirect calls. Wanted a borrowed
callback carrying its thread and lifetime constraints.

```
pub fn aw_wake(callback: fn(u64) -> bool, ctx: u64) -> bool:
	return callback(ctx)
```
```
callback.lsrk: K line 1: [LSR0005] expected type; found `fn`
```

hosted.rs HostedWorld<S> and rendered.rs WorldSurface use Rust trait
objects, application types and callbacks.

```
pub fn aw_step[G](game: G) -> bool:
	return game.tick()
```
```
games.lsrk: K line 1: use fn name(parameters) -> type:
```

Use explicit requests, with native typed payloads and callback invocation
in the driver. No Rust callback is evidence for a K algorithm.

### Shared state and borrowed text

host.rs Status::ready needs synchronized access by independent threads.

```
record AwStatus:
	ready: AtomicBool
```
```
[LSR0101] Error line 2:2 (18..35): unknown type `AtomicBool`
```

The native host executes atomics and holds locks. Wanted typed atomic
slots that K could share safely with the main and frame threads.
hosted.rs held names cross tick boundaries.

```
record AwHeld:
	name: Slice[u8]
```
```
[LSR1001] Error line 1:1 (0..14): record `AwHeld` field `name` stores a second-class view type (violates Law 1/2)
    hint: Keep the storage separate. For a slice, store an offset and length as integers, then check them against the original storage when borrowing again.
```

Use offsets or typed payload slots. A persistent growable UTF-8 owner
with scoped read loans would reduce the number of adapter calls.

### Limb arithmetic

The initial untyped shift count in aw_event gave
`[LSR0105] binary operands have different integer types: u64 and u32`
(with backticks around the type names). Explicit u32 shift counts and
u64 products worked. A widening product and high/low extraction would
simplify the exact binary timestamp conversion.

### Native replay blocker

In the original game workspace run
`cargo test --offline --locked -p exact-apple-world --test d33_and_m3_m4 -- --test-threads=1`.
This case has failed in full reference and integrated runs.

```
thread 'm3_m4_rendered_world_rests_when_hidden_and_recovers_after_suspend' panicked at apple/world/tests/d33_and_m3_m4.rs:259:5:
M4: resumed visible RenderedWorld must resume producing pictures (pics=3, hidden=3, ended=false, refusal=None)
```

No cause established. The native renderer and callbacks remain real.
No tests were changed to work around this failure.

### Joined records and imports

Apple world shares GhView and GhPixels with game/host. Update 4 supports
flat public records with floating fields. The frozen game/host types are
private. Some carry nested records and booleans. The join selects the
original declarations by name in module order. There is no duplicate type.
The two local numeric arrays and borrowed slices do not need a published
arena. An internal arena cannot transfer ownership of a Rust Vec, a
guest callback or a synchronized slot across the ABI.

### Repeated integration friction

Indexing an inline byte literal in a test produced "index a named slice".
I wrote a local binding followed by indexing. Direct literal indexing
would make the prefix and truncation tests easier to read. Joining
before Cargo capture and reading the K tests afterward allowed the two
snapshots to diverge. One run saw [LSR0102] unknown K function aw_object
and aw_republish. The runner now joins after capture. The private K
sources are checked as a unit.

A seeded right-shift to left-shift in aw_skip failed to advance the
UTF-8 offset. The optimized and sanitizer arms kept running. I stopped
those two scratch child PIDs in the first survey. The mutation harness
now bounds CPU per child so a non-returning mutant is rejected. A
common execution budget and attribution of the failing arm would help.

### Remaining ownership by file

- ffi.rs needs foreign C calls with retained context, main-thread-only
  Objective-C pointers, dispatch queues, and audio callback lifetimes.
  The callback and native-call reproducers above apply. Rust still
  decodes pointer and handle lifetimes, owns the layer and delivers PCM.
- host.rs still needs atomic counters, shared snapshots and trait-backed
  Metal devices, frame executors and host layers. K owns the refusal
  cursor and pacing. Native locks, typed slots and executor stay live.
- hosted.rs needs generic Game registration, Sim and InputQueue values
  and lifetime-bound surface hooks. K has no way to materialize this
  Rust game type or hold its borrow. Rust retains held key strings,
  game batches, simulation and typed command and side-channel storage.
- lib.rs retains Arc, lock and thread ownership, panic payloads, world
  table macros and native mount handles. The host needs to share their
  lifetimes across callbacks and the detached reaper.
- rendered.rs retains dynamic WorldSurface and AudioPull objects and
  the Rust hosted world. It delegates rendering and stores Rust
  payloads behind the K record state.
- store.rs requires OS path and lock handles, atomic exclusion on
  failure, returned Vec storage and strings. K byte loans are u32.
  The adapter cannot lend an arbitrary Rust usize-length allocation.
  There is no claim for paths or one-shot output beyond the loan limit.

The frame wait tests spawn unnamed threads. The sorted direct-call
audit conservatively leaves their names uncredited. The D33 budget,
uniform-clear sentinel and Swift controller executable operate on other
components and have no Apple world K input. The M4 failure is separate.

### Owned bytes and concurrent slots

Three separate files checked with the same compiler. SaveStore::load
returns a Vec. Status::untaken and the world record slot use a Mutex.

```
record AwOwner:
	payload: Vec[u8]
```
```
[LSR0101] Error line 2:2 (17..33): unknown type `Vec`
```

```
record AwMailbox:
	queue: Mutex[u64]
```
```
[LSR0101] Error line 2:2 (19..36): unknown type `Mutex`
```

```
@export_abi
pub fn aw_length(bytes: Slice[u8]) -> u64:
	return bytes.len
```
```
[LSR0105] Error line 3:2 (56..72): type mismatch: expected `u64`, found `u32`
```

I used lent arrays, u64 byte credits, native payload slots and a K FIFO.
Widening the length after an ABI loan cannot lift its input bound. A
transferable growable byte owner with a chunked native IO interface and
synchronized leases would allow wider Rust values and cross-thread reuse.

### Update on M4

One integrated suite with the controls module passed 74/74.
Stock Rust in the same run passed 73/74, with the same M4 diagnostic
as above. This is a variable outcome. It is not evidence that any
particular implementation change fixed the platform lifecycle.

The separate two-contact build passed 65 cases. In the first three alternating
pairs of isolated M4 runs, stock passed once and the integrated binary
never passed. All five failures had the original diagnostic. This
prevents a repeatability claim even though the full overlay passed.

### Fresh default integration

The new run failed M4 on both trees with the same diagnostic. It also
failed one additional assertion on the mixed build. Stock passed it.

```
thread 'anchors_update_with_zero_record_commits_and_hidden_view_rests' panicked at apple/world/tests/world_host.rs:348:5:
assertion failed: session.frame_count() >= 2
```

The test observed an anchor after resize and step, then read the count.
The host increments this counter on output after the world publishes the
anchor. Timing is a possible explanation. The first isolated 20 runs
each passed on stock, integrated and traced integrated binaries. The
extra failure is unresolved. Preserve both the live ordering and the
original assertion for further investigation.

With compiler 9d7587d8, three more isolated M4 pairs passed 0/3 stock
and 1/3 integrated. The same five failures recurred. The second anchor
series again passed 20/20 in each configuration. See oracle/resume.json
and oracle/anchors.json for the last series.
