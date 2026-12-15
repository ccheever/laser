# exact-game-mount

Experimental frame-thread host port. This table specifies the interface. See
[coverage](coverage.csv) for the file inventory and [research](research.md)
for evidence. Names below omit the gm_ prefix.

| Rust surface | K counterpart and ownership |
|---|---|
| Launch {make,args,at,kept,window,facts}, Mount::open | step OPEN. K stages construction, quarantine, bounds, shader registration, initial attachment, cancellation and readiness. The host borrows arguments and performs make once. |
| Mount::turn, run, Drop, Turn::{Frame,Wait,Ended} | step TURN, RUN, CLOSE. One private word loan per mount. K chooses deadlines, request order, failure, release and the result. FrameAnswer is an opaque return payload with separate scheduling and occupancy words. |
| Mount::host, counts, unsettled_picture, retained_stamps, receipt_indexes | host borrows its native handle. K ledger and step maintain the counters. observe reads them and selects the earliest submission at run time. |
| FrameHost::{Executor,Window,executor,format,monotonic,wall,attach,resize,fits,detach,close_lost,envelope,output} | Host requests from step. Host owns thread-affine handles, clocks and storage effects. K requests and consumes each completion before advancing. |
| Closure::{Released,DeviceLost}, FrameTiming {clock,kind} | detach status, began/target/period/kind words. K holds timing until settlement. |
| Output::{FreshPresses,RecordReady,WindowTimeout,Refused,Reading} | publication requests. Host forwards once, keeping external refusal payloads. |
| Reexports FrameExecutor, NoticeWake, TargetKind, Wait | GPU device operations, wake handle, display/forecast tag and wait completions Update/Wake/Deadline/Rest. External executors retain their own resources. |
| Forecast::new, with_clock, now, wall_time, cap, target_kind | forecast ops. K owns interval, cap, enabled state, saturating arithmetic and park decisions. Host samples elapsed and epoch and parks. |
| Forecast FrameExecutor implementation (Binding, wait, updates, poll_by, expires, register, visible, rate, end_generation, close_retained_generation, recover), FrameHost implementation, last_picture, saved, aside, last_refusal | forecast and wait select actions, timing and destination. Host stores public native values and forwards Recorder operations. |
| channel, channel_with_wake, Handle, Notices::wake, endpoint Drop | channel state per pair. Host supplies synchronized transfer, arm/signal, poison recovery and opaque payload slots. K owns reservation, retirement and notification decisions. |
| Posted::{Device,Focus,Post}, Handle::input, focus, contact_input, ContactEdge::{Begin,Sample,End} | channel operations with stamp, charge and slot. K reserves release capacity, rolls back refusal and tracks focus. |
| Unsent {value,why,kind}, UnsentKind::{Capacity,NotReady,Closed,Invalid} | refusal codes. Failed send returns original payload to caller. |
| Handle::size, visible, stop, start, pressure, unmount | channel ops and step drain. K coalesces sizes, orders notices, saves and terminal detach. |
| Handle::window, end_window, WindowId(u64), INITIAL | windows. K owns sequential identities starting at one, publication fences, sticky ends and seal. Host stores opaque window handles. |
| WindowWait {id}, wait, WindowEnd::{Completed,TimedOut {first}} | window completion loan per holder group and wait bound. Host executes timed condition wait and notify. |
| Handle::take_record, Snapshot {sequence,text} | record exchange. K controls index ownership and dirty notification. Host provides atomic swap, text storage and transfer. |
| MAX_PICTURES, MAX_STAMPS, Outcomes {presented,skipped,not_reported,unmeasured}, Reading::{Picture {id,update,outcome},Input {stamp,shown}} | ledger. K owns bounded queues, ordering, attribution, expiry, settlement, publication and retirement. |

## Run

Use the pinned Rust toolchain, the Laser compiler and Lean checker, Node,
Python 3 and kmutate on PATH. Export LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR,
CARGO_TARGET_DIR and RUST_TREE (the root containing game and gpu). Set K_PIN
(or LASER_PIN) and EXACT3_PIN to the full compiler and reference commits.
Keep this directory in the Laser checkout. The mutation driver builds the
three Pilot libraries from that checkout with Cargo offline and locked.
The active Rust and Laser dependencies must be in the selected Cargo
cache. The headless workspace removes the unused winit and x11rb edges
in scratch. See the [audit response](AUDIT-RESPONSE.md) for the lock
projection, four additional Cargo probes and compiler controls.

- `./check.sh` builds the release ABI and compares the saved vectors with
  fresh Rust answers. It runs native parity, wasm, sampled mutations, both
  Cargo suites, trace comparison, contact tests and negative controls.
  Only after success does it write evidence.json under the printed scratch
  directory. The checked-in [evidence](evidence.json) is a snapshot of a
  successful run. The runner never updates tracked files.
- `./check.sh k` runs the portable suite from committed data without a Rust
  tree. `./check.sh oracle` checks the stock probes against saved answers.
- `./check.sh bench` prints nine alternating optimized pairs of 200,000
  forecast waits. See [the baseline](oracle/baseline.txt) for units.
  All commands keep intermediate artifacts under CARGO_TARGET_DIR.

The hosted dependent uses a headless copy of its Greybox fixture on both
sides. The harness omits native-window and Apple exports to avoid the Metal
toolchain. It checks that hosted and mount tests match the original tree.
The Rust-only production mutation script searches for the deleted source
bodies. Its acceptance cases and the ignored holder test run against K.
The script itself is excluded. See [research](research.md) for limits.

## Ownership and transport

`order` lists the joined sources. Host view validation uses the original
K host types and view code. The remaining vendored files document the
dependency snapshots. Native callers still supply World, Device, Recorder,
FrameExecutor, NoticeWake and platform objects. No callback crosses an
active K stack frame. `gm_step` takes action 1 to open, 2 to turn, 3 to run,
4 to release or 0 to resume. Each return is a request or a public result.
The adapter executes that operation, writes the completion and resumes.
It can reenter for cleanup after a panic. The first failure is retained
separately from subsequent cleanup errors.

The frame thread lends 1,728 u64 words (13,824 bytes) per mount. Control
and completion fields occupy 0..128, ledger fields and rows 128..320,
stamps 320..1024 and synchronous output 1024..1728. K chooses indices,
admission and release. GROW requests an append at a K-selected run index.
K requests at most 64 surface pairs or 64 five-word replies per loan.
Rust keeps the original batch for delivery. The state and helper ABI are
private to the adapter. Passing arbitrary words to them is unsupported.

The transport provides a mutex around 13 mailbox words and 130 typed slots,
a separate lock around 776 window words and 128 owners, per-holder
condition variables, and atomic exchange of the middle record index.
Only the K operations assign charges, choose ring positions and decide
which window ends, record and timestamps to publish. Rust owns physical
allocation of the loans, native strings, bytes, clocks, closures, handles
and synchronization objects. It translates K status codes to the public
Rust errors. Forecast settings are stored as typed fields between calls.

## Audit boundary

The check builds in a fresh scratch directory. The overlay verifies its
Rust inputs, copies the unmodified tests, and logs completion of every
local generated binding and the imported view validator after a successful
native call. A separate library bypasses the frame driver. Its ordinary
forecast acceptance test must fail. The 29-line public limits driver also
checks refusal text, invalid view dimensions and insets, a full ring, and
the order of closure, identity and capacity errors. There is no parser,
serde derive, base snapshot or platform math call in this crate. The
native strings, post text and save bytes are opaque. The view comparison
observes integer dimensions or refusal, including on NaN input.

The generated ABI uses checked u32 slice lengths. Counts and global
positions stay u64. The reply passes use bounded pages and the surface
search borrows only the requested part of the history. K matches the GPU
command index modulo 2^32 and signals an exhausted submission serial
so the adapter can restore the original panic. The tests simulate high
positions without allocating billions of elements.

The full check requires a separate completion for each Forecast opcode
and detects equivalent Rust answers substituted for wall_time or poll_by.
Use `python3 -B oracle/reviewer.py DIR` to relink M1, M4, M5 and M6,
where DIR is the scratch directory printed by the full check.
Run `python3 -B oracle/pages.py DIR` for a separate stock versus adapter
comparison with actual batches of 63 to 257 replies.

Each local implementation has up to 40 seed-1 trials. The mutation driver
joins the changed files from the private copy and the tests built from
committed vectors. It runs Pilot with 5,000,000 units for seeded histories
and 20,000 for short cases. It checks the unchanged copy first. A timeout
or an unexplained survivor fails. See [equivalences](mutation-survivors.tsv).
The full unmodified suite still runs under Lean, native parity and wasm.

For a separate negative control, run `python3 -B oracle/skip.py DIR`
with the scratch directory printed by `./check.sh` or `./check.sh oracle`.
This creates its own overlay under DIR and writes results.json there in
a fresh skip directory. It requires both rejection by the call audit and
a failed test or probe, or changed public output for every skipped binding.
The [recorded outcomes](oracle/skips.json) include 15 unsuccessful exits
and six transcript mismatches. The failure category includes panics in
probe programs and an abort during teardown in the bypassed drive suite.
Run this diagnostic with core dumps disabled.

## Size

The ten implementation files total 1,584 K lines excluding vendor code.
Scaffolding is excluded from coverage. The adapter has 1,711 Rust lines,
including public declarations and private test projections. The original
55-line host trait and data declarations have no method bodies and remain
in the overlay. The oracle adds 590 Rust lines, 1,029 Python, 1,067 K, 13
JavaScript and 13 shell lines. Bindings, opcode constants and generated
test functions are build output.
