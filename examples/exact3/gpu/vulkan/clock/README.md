# Vulkan frame clock

This group owns the 11 paths in coverage.csv. The interface below assigns
work across the executor, callback thread and queue. The ledger records which
parts have executable evidence. Each loan belongs to a single source, device
or worker. Hold the sink lock during publication and release it before doing
a native callback, park or join. Never publish a failed loan.

| Rust interface | K interface | State and effects |
|---|---|---|
| DisplayUpdate { at, target, period }, UpdateRequest | GvUpdate, run in GvUpdateCallback | The source posts one borrowed run. A delivered display update belongs to the one-slot handoff. |
| UpdateSink::default, clone, requested, post_callback | gv_sink_publish | A zeroed loan per sink. Clones share it under one host mutex. K gates posts on thread, terminal, backlog and outstanding request. |
| UpdateSink::publish, observed, timeline | gv_sink_publish, gv_clock_timeline, gv_clock_target, gv_clock_observe | K selects timeline getters and preserves the greatest target and measured interval. The host reads each getter outside the lock. K rechecks the run before publication. |
| UpdateSink::fail, exited | gv_sink_publish | K retains the first fault and decides when to wake. K stores the first payload until the consuming call reads it. |
| UpdateSource::now, start, ready, resume, stop, end, park | gv_source_step, gv_executor_step, gv_clock_ns | The implementor performs each requested clock, channel, thread and park operation. K owns deadlines, readiness probes and retry. |
| VulkanFrameExecutor::with_source, FrameExecutor::Binding, updates, wait | gv_source_step, gv_executor_step, gv_clock_rearm | One executor owns its source, rate, phase and readiness. Update carries no image binding. |
| FrameExecutor::poll_by, expires | gv_clock_poll_by, gv_clock_timing | One observer per device. Core owns each chain FIFO through gv_timing_step. |
| FrameExecutor::visible, rate, register | gv_clock_mode, gv_executor_step, queue provider | Only a live surface accepts visibility and only a successful platform request changes the cap. Manifest registration belongs to the queue. |
| FrameExecutor::end_generation, recover, close_retained_generation, Drop | gv_clock_generation | The executor holds the closing device, then its reopen handle and replies. Queue and present own physical teardown. |
| worker::Control::stop, Worker::new, control, ready, close, stop, Drop | GvClockTask, gv_clock_worker, gv_clock_message, gv_join_step | K owns stop, pending and collected status. The host stores thread, control, channel and join handles. |
| ALOOPER_POLL_ERROR, poll_continues | gv_clock_poll | The sink receives a terminal error on −4. |
| Warmth::TRACKED, began, ended, Untracked, AtomicUsize | gv_clock_mode | Plain has no counter. Host synchronization protects the paced count. |
| Mode::Warmth, PoolCache, PACED, shown, pacing, Plain, Paced | GvMode, gv_clock_mode, gv_clock_timing | The queue owns visibility, deadline, optional native timing handle, chain map and pending set. Paced selects dedicated pools. |
| monotonic_ns | gv_clock_ns | OS binding supplies raw samples. K checks status and converts to nanoseconds. |
| AndroidWindow::from_owned_raw, set_rate, Drop, GraphicsQueue::attach_android_surface | gv_clock_android | One transferred NDK reference. A surface retains an additional reference until destruction. The host performs Vulkan and NDK calls. |
| AndroidUpdateSource::default and UpdateSource methods, VulkanFrameExecutor::android | gv_clock_android, gv_source_step, gv_clock_worker, gv_sink_publish | Android selects platform 4. Host supplies the dynamic loader, looper, native callback and worker primitives. |

Run `./check.sh` with the port environment and RUST_TREE pointing to the
pinned checkout. `./check.sh bench` measures target phase over matched
timestamps with alternating optimized runs, comparing checksums and
reporting raw nanoseconds and fixed storage. Timing is descriptive.

The Rust oracle has 368 lines including the phase benchmark. The adapter
directory has 571 lines of Rust fragments and 200 lines of Python staging,
including the timing input harness. Other local Python runners have 304
lines. These counts exclude generated bindings, the shared group runner
and the unchanged workers adapter. None count as ported code.

## Loan conventions

Use zeroed u64 words, one loan for each owner. Keep the loan while its owner
is retained. The caller binds nonzero tokens to host objects. A shared sink
is accessed under its host mutex. Use one local cursor per in-flight callback.
A request that leaves the invocation carries the full generation and ticket.
A synchronous getter's cursor lives only on the active callback stack.
Arguments below are in word order with zero-based indices.

* **gv_sink_publish** takes 28 words. Words 0 through 8 hold run, active
  thread, enabled time, latest display time, last-taken flag and target,
  rate, phase and backlog. Words 9 through 14 hold pending, observed time,
  target, period, fault token and terminal. Words 15 through 20 hold
  greatest flag and value, previous flag and value, measured period and
  display wake count. Words 21 through 27 are command, request or argument,
  time, target, interval, posted or selected flag, and answer.
  Commands 0 through 9 query eligibility, post, publish, observe without
  update, publish timeline, fail, exit, retire, take fault and change cap.
  Result 1 means eligible, posted, wake, delivered or resume as appropriate.
  A return of 0 requires no effect. Errors 2, 3 and 4 denote invalid rate,
  short storage and unknown operation.
* **gv_clock_timeline** takes time, length, preferred index, prior-sample
  flag, cursor phase, index, signed reply bits, selected flag, expected
  timestamp and neighbor spacing. With an eligible request start at phase
  zero. Supply the deadline for 1 or target for 2 at the returned index.
  On 0 submit the selection under command 4 with the original run. The
  selected target can legitimately be zero.
* **gv_executor_step** extends the sink to 40 words. Supply interruption,
  time, deadline flag and value, enabled, source state, call time and
  silence bound at 28 through 35. Read resume, token or delay, target and
  period at 36 through 39. Results 1 through 9 mean fault, wake, deadline,
  advance source, update, rest, timed park, park and retry. Return 10 is
  short storage. Never retain the sink lock across source calls.
* **gv_source_step** takes the 16 words listed in source.lsrk. States
  0 through 3 are closed, starting, retiring and running. Modes 0 through
  2 are advance, stop and retire. Clear echo fields 10 and 11 at entry,
  preserve the ticket counter, refresh time and echo the generation and
  ticket for each reply. Commands 2305 through 2309 request start, ready,
  stop, end by the returned instant and bind the thread then resume.
  Results 0 through 7 mean done, delay, host failure, short storage, stale,
  startup timeout, shutdown timeout and ticket exhaustion. Discard an
  exhausted request loan. Drop or recovery must retain any open handle.
* **gv_clock_worker** holds live, stopping, event and outcome. Events 0
  through 4 install, probe, stop, close and finish collection. Return 6
  signals stop once, 7 requests collection through the workers provider.
  A timeout returns 1 and retains the receiver. Refusals 5, 8 and 9 name
  startup disconnection, join failure and a collected panic. K renders the diagnostic strings
  with gv_clock_message. **gv_clock_ns** takes the Windows flag,
  raw status, seconds or ticks, nanoseconds and output. It returns 2 on
  clock failure, 3 for short storage and 0 on success.
* **gv_clock_mode** takes paced, visible, warmth, event, value and width.
  Operations 0 through 4 initialize, read visibility, begin and end warming
  and set visibility. **gv_clock_poll_by** uses the 13 words in mode.lsrk.
  A return of 1 publishes word 12. **gv_clock_timing** takes paced, core
  operation, present ID, submission, time and pending membership. Retain
  32 core words and supply 11 reply words per call as in PLAN.md.
* **gv_clock_generation** uses the eight words in recovery.lsrk. Start
  with event 0. Commands 1, 8, 9 and 13 request stop, close, reopen and
  open. Complete a successful stop with event 1, close with 2 and open
  with 3. On failure retain the owner and restart with event 0. Events 4
  and 5 end a generation or take a retained closure. Answers 5 through 7
  refuse conflicting, mismatched and older generations. Answers 10 through
  12 request end, final close or delivery of retained replies.
* **gv_clock_android** holds mode, generation, ticket, pending opcode,
  echoed generation and ticket, raw result, target handle, rate or platform,
  symbol index, deferred error, stopping, post permission, argument and ABI
  width. Modes 0 through 3 are looper, rate, attach and drop. Opcodes 2320
  through 2332 are listed in android.lsrk relative to 2304. The looper uses
  libandroid and the API 33 post, length, preferred, deadline and target
  symbols in order. Rate uses libnativewindow and API 30 setFrameRate.
  A failed lookup or rate call still requires unload. The host must
  retain the looper and callback context until unpublication.

## Limits

The group ledger gives each file's strongest verified subset. The
additional K code has no external Rust dependency. Only the oracle
uses the real device and ash types. Live WSI, NDK and loader operations,
atomic primitives, thread identity, the generation handle registry,
executor diagnostic strings, and persistent chain maps remain host work.
No shipping replacement or speed claim follows from these checks.

## Chain storage

gv_clock_chain owns a sorted table in a zeroed loan. Allocate one count
word plus 34 words per surface. Each entry contains a u32 surface key,
a pending flag and 32 words for the core timing queue. The command loan
contains operation, key, core operation, present, submission, timestamp,
returned position and pending flag. Commands 0 through 4 ensure, apply,
drain and remove, find the next pending surface at or above the key, and
look up a surface. Missing keys return 5. A full table returns 3 before
any shift. Copy all live words to a larger loan before retrying. The
host's live BTreeMap remains until present adopts this interface.

## Native session

The join imports the lead's records and functions. The additional owner
archive uses the same sources with private linkage, as required by the
native owner build. Each UpdateSink mutex protects one GvClockSession.
Its callback, slot, fault and byte arenas persist between calls. A separate
session on the executor retains the generation and closing tag. Host
storage holds OS values, the test-visible projections, timing history and
the concrete device and instance. The original tests deliberately write
untaken, pending payloads and timeline history. Only test builds import
the first two edits from the projection.

Exchange uses the existing sink events, event 10 for wait, 11 for start,
12 for enable and 16 to extract the consumed diagnostic. The consuming
call reports the byte length in word 27. Returning a short buffer leaves
the published bytes available. Status 20 signals short storage, 21 an
out-of-order read and 22 a failed reservation. Discard a failed owner
before further use. Messages are opaque bytes from valid Rust Strings.
There is no decoder or text grammar. The slice and span limits and
required queue transfers are in NOTES.md.

## Worker session

GvClockTask owns one worker_control row per worker. Task creation installs
the row before use. A close emits stop once and keeps the join alive
across spawn refusal and timeout. The first successful or panicking join
invalidates the thread, control and startup channel indices. The host binds
those indices to the underlying OS objects. The worker invokes the same
UpdateSink session described above. No separate worker callback queue is
needed. Error code 10 names a failed looper poll. The message renderer
takes a code and optional OS error bytes. It returns the required byte
count and writes only into a sufficiently large output loan.

The original clock campaign is listed in mutation-survivors.tsv. New
file campaigns are in oracle/*-sweep.json. The explanations are in
oracle/mutation-survivors.tsv. The normal check validates the compiler,
command and input hashes before reusing a sweep. The adapter controls
enumerate the staged calls and generated owner methods. Each must detect
a call returning early and a call with a substituted result.
