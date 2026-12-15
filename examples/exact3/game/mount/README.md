# exact-game-mount

Experimental frame-thread host port. This table specifies the interface. See
[coverage](coverage.csv) for the implemented subset and [research](research.md)
for evidence. Names below omit the gm_ prefix.

| Rust surface | K counterpart and ownership |
|---|---|
| Launch {make,args,at,kept,window,facts}, Mount::open | step OPEN. K stages construction, quarantine, bounds, shader registration, initial attachment, cancellation and readiness. The host borrows arguments and performs make once. |
| Mount::turn, run, Drop, Turn::{Frame,Wait,Ended} | step TURN, RUN, CLOSE. One private word loan per mount. K chooses deadlines, request order, failure, release and the result. FrameAnswer is an opaque return payload with separate scheduling and occupancy words. |
| Mount::host, counts, unsettled_picture, retained_stamps, receipt_indexes | host borrows its native handle. K ledger and step maintain counters, earliest id, live and index count. |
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

The pinned Rust tree supplies the tests. Run `RUST_TREE=... ./check.sh` with
LASER, LASER_LEAN_CHECK, CARGO_TARGET_DIR and LASER_CACHE_DIR exported.
The named benchmark is forecast deadline selection with deterministic clocks,
alternating optimized implementations and retaining all elapsed samples. No
shipping decision follows from this baseline.

Scaffolding in this slice consists of the Rust clock oracle and benchmark
(see `wc -l oracle/*.rs`) and the Python runner and overlay builder.
