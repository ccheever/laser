# Apple world boundary probes

Compiler from lane-env, 3214567e. Each example is a separate input to
`$LASER check FILE.lsrk`. Host requests let portable policy proceed.

## Remaining source boundaries

These are physical line counts at the Rust pin. The ranges count the
declarations and functions affected by each boundary, including comments
and blank lines within them. They are conservative upper bounds on the
code held back within those functions. Several now call K for their
portable decisions. They do not measure the share of work done at runtime.

| File | Affected lines | Share | Missing capability |
|---|---|---:|---|
| src/ffi.rs | 19–80, 197–352, 880–1030 | 369/1,303 (28.3%) | Retain and invoke an arbitrary foreign callback with its caller-owned context across threads. |
| src/hosted.rs | 222–225, 246–282, 289–356, 943–991, 999–1003 | 163/1,053 (15.5%) | Instantiate a caller-selected Rust Game registration with its typed ECS data. |
| src/lib.rs | 143–232 | 90/1,039 (8.7%) | Expand a downstream Rust application's world table into its own exported mount function. |

Run these individually from the crate on compiler 3214567e.

```text
$LASER check repro/ffi.lsrk
repro/ffi.lsrk: K line 3: expected one typed field per line
$LASER check repro/hosted.lsrk
repro/hosted.lsrk: K line 2: use fn name(parameters) -> type:
$LASER check repro/lib.lsrk
repro/lib.lsrk: K line 2: unexpected token in K
```

These are rejected examples of the required interfaces. They each
isolate one construct. They do not establish that all equivalent
interfaces are impossible. The current host can dispatch a numeric
request to an existing object. It still has to own the foreign value,
instantiate the particular guest type and supply the application's
link-time exports. A finite table of known fixtures would exclude user
applications. K already drives the closed request sets for mount,
shutdown, hosted batches, store transactions and surface callbacks.

## Unmodified tests with no Apple-world input

One test function in each of the following files goes outside the
adapter. The counts include the function body and signature. The
original Rust test itself is the reproducer. There is no failing
K construct in these three cases.

| Test file | Lines | Share | Target under test |
|---|---|---:|---|
| tests/d33_and_m3_m4.rs | 90–136 | 47/265 (17.7%) | D33 calls three game implementations directly via into_made. |
| tests/host_safety.rs | 437–462 | 26/532 (4.9%) | The controller case compiles and executes a separate Swift program. |
| tests/metal_hosted.rs | 377–382 | 6/504 (1.2%) | The synthetic uniform clear calls a test-local image validator. |

Filtering those tests or arranging unrelated calls into K would give
misleading replay counts. All three remain in the default macOS run.
M4 is a separate live Metal failure described below.

## Friction

### Retained callback after Update 7

The old public function probe now gives LSR0105. A private function
with a concrete named operation passed all three arms. The C caller can
supply a different target at every mount. The new probe stores such a
target in a field and fails even before invocation. K now selects the
signal or release slot and the exact context, including zero. Rust keeps
the actual foreign targets in the native Arc and calls them on request.
The two original private tests also construct WakeCallback directly.
The resize driver gives K the main-thread and layer completions before
forwarding the notice. The affected FFI spans above include operations
that already have K implementations.

### Host operations and callbacks (earlier compiler)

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

### Previous default integration

An earlier run failed M4 on both trees with the same diagnostic. It also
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
series again passed 20/20 in each configuration. Later runs replace the raw repeat logs.

### Before the independent audit

Stock and integrated each passed 73/74. Both reported the M4 diagnostic
above with pictures and hidden count equal to three. The isolated M4
runs passed 0/3 in each arm. The earlier anchor failure did not recur
in this default run. No test, timing bound or reference implementation
was changed to resolve these failures.

In a disposable stock Rust copy, oracle/diagnose.py logged the scheduler
and executor in game/mount/src/lib.rs around the same untouched test.
The last three observations before the assertion were

~~~
hidden=false active=true asking=true full=false lost=false deadline=false
return=rest
hidden=false active=true asking=false full=false lost=false deadline=false
~~~

The mount received resume and show. Its executor returned Wait::Rest
while a frame was requested. The mount's existing handling of Rest
sets Next::Rest and disables updates. No deadline remained. The next
wake was logged after the test panicked. The missing update inside the
Metal wait remains unexplained. Changing the mount or the executor
would cross the lane boundary. This probe is excluded from parity.

### Borrowing short EXAW metadata buffers

I wanted to pass a shorter writable view of the 30-byte metadata
array to the refusal test. Passing `edit dst: meta.as_mut_slice().take(29)`
gave `[LSR0105]` because the prefix was a Slice and the callee needed a
MutSlice. Reading a view and then editing that same array in the test
also hit `[LSR1003]`. I used distinct 29-byte and 30-byte fixed arrays
and finished writes before borrowing the header and trailer. A writable
prefix with a scoped reborrow would let both tests share storage.
The integrated codec now sends three short windows and a u64 total.
The caller still owns the game and queue payloads.

### Clean clone after the independent audit

The default stock and integrated suites both failed line 259 with
`pics=3, hidden=3, ended=false, refusal=None`. In the three isolated
pairs stock failed the first trial and passed the other two. The
integrated binary failed all three. This difference remains open.
Each of the three anchor configurations passed all 20 isolated runs.
The original tests, deadlines and callbacks are unchanged.

### Hosted history under Update 7

The fixture still needs the open Game type in repro/hosted.lsrk.
The new nested numeric row and edit support does cover the private
anchor history. The shared K state owns the count and writes the
previous rows through an initialized 128-row loan. I tried borrowing
a short list with rows.as_slice().take(2). This produced LSR0107
(unknown method take for this receiver) and trailing LSR1003 alias
errors. Separate one-, two- and three-row arrays work. A shorter
read-only row window would let these tests use a single source.
The focus bit, held pointer position and cancellation state now share
one K record. The native host still instantiates the guest queue,
lends strings and delivers the game and GPU commands.

### Session records under Update 7

The open application constructor in repro/lib.lsrk is still a Rust
macro argument. A named K operation cannot supply a downstream Rust
export. The session also retains a typed handle, thread captures and
the Debug operation for an opaque refusal Fragment. The old retry
slot held an Option<String> alongside K metadata. Now K selects the
replacement, take and window boundaries, and writes the retained bytes
through an edit slice. The host supplies resizable backing under the
existing mutex and converts back to String on take. The private copy
has a destination capacity precondition. A bounded reader can reject
a record that a subsequent unbounded reader must still receive, so the
allocation cannot assume MAX_RECORD_BYTES bounds the input.

### Held actions and mutable rows

Previously the host called Vec::retain and pushed a cloned String on
each press. A fixed key count or byte ceiling would reject legal Rust
inputs. K now runs a cursor across adjacent rows. It requests byte
comparisons, compaction, press, release and cancellation. Two-row
windows and chunked byte loans avoid narrowing the total to u32. Rust
lends the allocations and emits the requested InputKind for Sim.

The first negative-control build supplied integer zeroes for every
mutable slice. Rust rejected that for AwAnchorRow with E0308. The
generator now uses the element's Default value. The generated test
build also caught an ungated test helper referring to a test-only K
module (E0433). Both the helper and module now use cfg(test).

### Update 7 integration

Before edits stock passed 74/74 and integrated passed 73/74. In the
final default run each passed 73/74. The only failing test on both was
m3_m4_rendered_world_rests_when_hidden_and_recovers_after_suspend at
tests/d33_and_m3_m4.rs:259.

```
M4: resumed visible RenderedWorld must resume producing pictures (pics=3, hidden=3, ended=false, refusal=None)
```

Isolated M4 passed 0/3 stock and 2/3 integrated. Each of the three
anchor configurations passed 20/20. The matching failure does not
identify the cause. No deadlines, filters or test assertions changed.

### Second review on 3214567e

The frame counter increments on Picture after anchor publication.
Waiting for the second counter update in isolated copies eliminated
the observed repeat race in 60 trials. Default tests remain unmodified.
The Metal M4 failure persists in pinned Rust and in the overlay.
The latest outcomes are in REPORT.md and oracle/resume.json.
