# Engine worker in Laser K

Experimental port of `exact-engine-worker`. The reference stays in Exact3.
See [coverage](coverage.csv), the [audit response](AUDIT-RESPONSE.md) and the [last run](evidence.json).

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
three disjoint word slices. Start with the 32-word header containing
counters, flags, links and active motion. The request contains ten words
and the result seven. Index zero
in a request selects the operation. See [state.lsrk](state.lsrk) for
named offsets and [mailbox.lsrk](mailbox.lsrk) for the dispatcher.

| Operation | Inputs and returned effects |
|---|---|
| 0 | Limit, clock, AppKit and unchecked sequence flags. A zero limit refuses startup before spawn. |
| 1 through 16 | Call tag plus raw observation kind, phase, session, generation, node, node generation and revision. A sample completion supplies presence and binary64 bits. |
| 17 | Remaining reply count. Keep the lock for the batch. On completion signal once if K transferred any replies. |
| 18 | Wait, retire, refresh, or execute the returned slot and method. |
| 19 and 20 | Select a take and freeze its watermark, then commit revision kind, output counts, host output flag and verdict. The host follows ew_effect between the two calls. |
| 21 and 22 | Ask for another revision or query settlement. |
| 23 through 28 | Drain, take revision, take both request lists, take work, take cancellations or read URL. Only a drain rearms the host wake. |
| 29 and 30 | Stop with join and same-thread flags, then consume the panic result. Detach interrupted and queued slots in order before returning a terminal notice. Defer payload destruction until after unlock and wake. |

Responses 0 through 21 use the engine API verdict table. On 34, K
requests two eleven-word rows by u64 ID in result words zero and one.
The first is the tail for admission and the head for execution or release.
The second is reusable storage. ID zero supplies a blank row. Lend both
after the header and retry the same request under the lock. Return the
first row to its original nonzero ID. On 35 also store the second row at
the ID K returns, extending backing memory on first use. Move the payload
on 35 or 36. For single calls only 35 signals. A synchronous call takes a
physical slot with sequence zero. The watermark for an unread revision
survives individual reads until a drain.

Status 46 rejects malformed loans or completion tags. Status 47 reports
checked sequence overflow after admission and clock checks. The adapter
raises the reference panic while holding the lock. The pinned release
profile wraps the counter instead. Status 48 protects slot and publication
counts against overflow. All slot IDs, lengths and counts crossing the
host boundary are checked or full width. Keep state and row storage
private and pair each completion with its outstanding request.

## Boundary and size

The adapter borrows the reference declarations and forwarding constructors
in a scratch copy. It supplies typed storage, synchronization, channels,
clock and engine calls, destructor execution, wake callbacks and thread
operations. Test-only accessors expose the queue and the original fault
hooks. The generated FFI module alone has an unsafe allowance. The adapter
neither polls for queue credit nor maintains a separate FIFO. State and
slot position are K outputs. Foreign objects never cross the K ABI.

The implementation has 430 K lines. The 1,548 vendor lines are unchanged
engine API files and their base dependencies. The adapter has 619 Rust
lines plus 31 Python lines. The remaining harness, including check.sh,
has 2,012 source lines. These counts exclude generated bindings, vectors,
documentation and the borrowed reference declarations.

## Reproduction

Set `RUST_TREE` to the pinned Exact3 checkout. Supply `LASER`,
`LASER_LEAN_CHECK`, `LASER_CACHE_DIR`, `CARGO_TARGET_DIR`, `EXACT3_PIN`,
`K_PIN` and the pinned Cargo toolchain as in [PORTING.md](../../PORTING.md).
Use an offline Cargo cache containing the locked workspace dependencies.
The check also needs Python 3, Node, Clang, ar, a WebAssembly linker and
kmutate. Set `WASM_LD` to select a linker. Otherwise the check looks for
the Rust sysroot's rust-lld, then wasm-ld or wasm-ld-N on PATH. Both
spellings are made available to Clang in the build directory.
Run the commands sequentially because they share one scratch overlay.

The base files must match the newest published snapshot under
`../../base/snapshot` or `BASE_SNAPSHOTS`. An isolated copy uses the
[committed hashes](oracle/base.json). All generated K tests use committed
data. The worker has no parser or codec. Its clock accepts finite
nonnegative inputs and preserves their bits, including both signed zeros.
NaNs are compared by class. The expected result is refusal for every NaN.

- `./check.sh` builds both targets, compares the saved and newly observed
  schedules, runs the original tests and checks seeded failures. It writes
  `$CARGO_TARGET_DIR/worker-check/evidence.json` only after all checks pass.
  The same directory holds mutations.tsv and each bypass failure log.
- `./check.sh k` runs the K and Wasm suites without a Rust source tree.
- `./check.sh replay` tests the implementation in the current copy.
  It runs the three-arm prefix, boundary and capacity tests first. On
  success it compiles and compares all saved native transitions. The full
  check also runs long three-arm tests, Wasm, live Rust and the adapter.
- `./check.sh harvest` regenerates the stock schedules in scratch. To
  refresh the corpus, review and copy `observed.json.z` from the build
  directory to `oracle/traces.json.z`, then run the full check again.
- `./check.sh bench` prints twelve alternating pairs for the workload below
  and saves bench.json under the same build directory.

Checks leave the checkout untouched. To refresh the committed artifacts
after reviewing a successful full run and benchmark, run these commands
from the worker directory.

```bash
build="$CARGO_TARGET_DIR/worker-check"
cp "$build/evidence.json" evidence.json
cp "$build/mutations.tsv" oracle/mutations.tsv
cp "$build/bench.json" oracle/bench.json
```

The admission benchmark holds construction behind a channel while the
host posts 65,536 presses and gets one QueueFull. Measure elapsed admission
time and process peak resident bytes in separate optimized processes.
Check the sequence sum and every unrun sequence. The RSS sample includes
the terminal transfer. The timer excludes teardown.
