# Engine worker in Laser K

Experimental port of `exact-engine-worker`. The reference stays in Exact3.
See [coverage](coverage.csv) and the [last run](evidence.json).

## Interface and ownership

| Rust API | K entry or representation | Owner and effect |
|---|---|---|
| Sequence | u64 | Worker assigns on admission. Zero denotes a synchronous call. |
| Notification::Verdict, Opened, Stopped | ew_publish, ew_finish | K selects kind, sequence and terminal order. Host carries engine results, panic flag and opaque payloads. |
| Published<C>, Default, revision, revision_through, work, cancelled, notifications | ew_empty, ew_init, ew_publish, ew_read | Mailbox holds one revision or error with watermark, ordered work, cancellations and notices. Drain transfers ownership. |
| WindowEvent::Page, ResizeWithInsets, Owner, TextScale, PresentedDialogs | ew_admit window tags, ew_next | K orders the opaque window payload with input. Host invokes the optional callback. |
| Mailbox<C>, Clone, Worker::mailbox, Deref | shared worker state | Host borrows or clones a reference to one synchronized K state. Clones outlive the worker. |
| Mailbox::request_revision, is_settled | ew_request, ew_settled | K owns deferred take and settlement tests. |
| Mailbox::drain, url, take_revision, take_requests, take_work, take_cancelled | ew_read | K selects transfers, deferred wake and rearm. The host moves typed buffers or clones the retained URL. |
| Worker<E>, start, start_with_window_events, start_with_host, start_with_clock | ew_init, ew_invalid_capacity, ew_next, ew_dispatch, ew_effect | K checks capacity and schedules construction, execution and publication. Host holds thread, clock and engine callbacks. |
| post, post_reserving_slot, post_scroll_coalesced, post_scroll_or_wake | ew_admit, ew_follows | K checks credit, sample validity, contiguous scroll identity and revision, reserve and retry. Replacement keeps the old sequence. |
| deliver, deliver_pending | ew_admit, ew_pending | K selects the FIFO prefix and retry latch. Caller retains unsent replies. |
| set_window_page, set_presented_dialogs, set_text_scale, update_owner, resize_with_insets | ew_admit | K maps each tag to its reservation policy. Host passes typed fields unchanged. |
| resize, acknowledge, refuse, open | ew_admit, ew_dispatch | K issues ordered engine requests. Engine owns URL interpretation and settlement. |
| sync, turns | ew_admit, ew_next, ew_dispatch | K requests wait on physical fullness and publication before reply. Host supplies one-shot channels. |
| stop_and_join, Drop | ew_stop, ew_next, ew_finish | K closes admission, orders retirement and reports interrupted then queued sequences. Host joins when requested, wakes outside the lock and destroys retired payloads after terminal publication. |

K owns queue storage layout, growth decisions, slot selection, credits and
publication state. Rust provides backing memory, engine-owned objects, thread
and lock operations, panic capture and callback invocation. A clock refusal
leaves the previous tail unchanged. A trap invalidates unpublished work and
leaves its charge unknown.

## Worker protocol

The host serializes each call to `ew_step` with the same mutex and supplies
three disjoint word slices. The first 32 words of the worker loan hold
counters, flags, links and active motion. Eleven words per allocated slot
follow. The request contains ten words and the result seven. Index zero
in a request selects the operation. See [state.lsrk](state.lsrk) for
named offsets and [mailbox.lsrk](mailbox.lsrk) for the dispatcher.

| Operation | Inputs and returned effects |
|---|---|
| 0 | Limit, clock and AppKit flags. A zero limit refuses startup before spawn. |
| 1 through 16 | Call tag plus raw observation kind, phase, session, generation, node, node generation and revision. A sample completion supplies presence and binary64 bits. |
| 17 | Remaining reply count. Keep the lock for the batch. On completion signal once if K transferred any replies. |
| 18 | Wait, retire, refresh, or execute the returned slot and method. |
| 19 and 20 | Select a take and freeze its watermark, then commit revision kind, output counts, host output flag and verdict. The host follows ew_effect between the two calls. |
| 21 and 22 | Ask for another revision or query settlement. |
| 23 through 28 | Drain, take revision, take both request lists, take work, take cancellations or read URL. Only a drain rearms the host wake. |
| 29 and 30 | Stop with join and same-thread flags, then consume the panic result. Detach interrupted and queued slots in order before returning a terminal notice. Defer payload destruction until after unlock and wake. |

Responses 0 through 21 use the engine API verdict table. Larger responses
request an effect. On 34, grow the two backing loans to the requested slot
and word counts and retry with the same clock completion. On 35 or 36,
move the payload into the selected slot. For single calls only 35 signals. A
synchronous call takes a physical slot with sequence zero. The watermark
for an unread revision survives individual reads until a drain.

## Boundary and size

The adapter borrows the reference declarations and forwarding constructors
in a scratch copy. It supplies typed storage, synchronization, channels,
clock and engine calls, destructor execution, wake callbacks and thread
operations. Test-only accessors expose the queue and the original fault
hooks. The generated FFI module alone has an unsafe allowance. The adapter
neither polls for queue credit nor maintains a separate FIFO. State and
slot position are K outputs. Foreign objects never cross the K ABI.

The implementation has 405 K lines. The 1,468 vendor lines are unchanged
engine API files and their base dependencies. The adapter has 591 Rust
lines plus 30 Python lines. The remaining harness, including check.sh,
has 1,239 source lines. These counts exclude generated bindings, vectors,
documentation and the borrowed reference declarations.

## Reproduction

Set `RUST_TREE` to the pinned Exact3 checkout. Supply `LASER`,
`LASER_LEAN_CHECK`, `LASER_CACHE_DIR`, `CARGO_TARGET_DIR`, `EXACT3_PIN`,
`K_PIN` and the pinned Cargo toolchain as in [PORTING.md](../../PORTING.md).
Use an offline Cargo cache containing the locked workspace dependencies.
The check also needs Python 3, Node, Clang, wasm-ld and kmutate.

- `./check.sh` builds both targets, compares the saved and newly observed
  schedules, runs the original tests and checks seeded failures. It writes
  evidence.json only after all checks pass.
- `./check.sh k` runs the K and Wasm suites without a Rust source tree.
- `./check.sh replay` runs the shorter mutation suite, with prefixes of
  long schedules. The full check also replays every long schedule to its end.
- `./check.sh bench` prints twelve alternating pairs for the workload below
  and saves [the raw samples](oracle/bench.json).

The admission benchmark holds construction behind a channel while the
host posts 65,536 presses and gets one QueueFull. Measure elapsed admission
time and process peak resident bytes in separate optimized processes.
Check the sequence sum and every unrun sequence. The RSS sample includes
the terminal transfer. The timer excludes teardown.
