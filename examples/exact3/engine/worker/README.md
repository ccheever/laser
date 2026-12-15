# Engine worker in Laser K

Experimental port of `exact-engine-worker`. The reference stays in Exact3.
The interface below is the implementation plan. [Coverage](coverage.csv)
records which parts have evidence.

## Interface and ownership

| Rust API | K entry or representation | Owner and effect |
|---|---|---|
| Sequence | u64 | Worker assigns on admission. Zero denotes a synchronous call. |
| Notification::Verdict, Opened, Stopped | ew_publish, ew_finish | K selects kind, sequence and terminal order. Host carries engine results, panic flag and opaque payloads. |
| Published<C>, Default, revision, revision_through, work, cancelled, notifications | ew_init, ew_publish, ew_read | Mailbox holds one revision or error with watermark, ordered work, cancellations and notices. Drain transfers ownership. |
| WindowEvent::Page, ResizeWithInsets, Owner, TextScale, PresentedDialogs | ew_admit window tags, ew_next | K orders the opaque window payload with input. Host invokes the optional callback. |
| Mailbox<C>, Clone, Worker::mailbox, Deref | shared worker state | Host borrows or clones a reference to one synchronized K state. Clones outlive the worker. |
| Mailbox::request_revision, is_settled | ew_request, ew_settled | K owns deferred take and settlement tests. |
| Mailbox::drain, url, take_revision, take_requests, take_work, take_cancelled | ew_read | K selects transfers, deferred wake and rearm. The host moves typed buffers or clones the retained URL. |
| Worker<E>, start, start_with_window_events, start_with_host, start_with_clock | ew_init, ew_next, ew_dispatch | K checks capacity and schedules construction, execution and publication. Host holds thread, clock and engine callbacks. |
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

## Reproduction

Set RUST_TREE to a clean Exact3 tree and supply the Laser tools, pins and
cache paths described in [PORTING.md](../../PORTING.md). Run `./check.sh`
for verification and `./check.sh bench` for paired measurements. Planned
workload is a burst of ordinary posts behind a blocked constructor followed
by rejection at capacity. Measure elapsed admission time and peak resident
memory in separate optimized processes, alternating order and comparing
results. No shipping performance claim.
