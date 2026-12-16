# Browser device

The browser owns JS objects, promise scheduling, GPU handles and method
execution. The K session owns the outstanding request, creation sequence,
canvas selection, refusal text and debug stale-write switch. The host
retains the arguments and completes one requested action at a time. The
executor owns generation, loss, attachments, queues and recovery.

| Rust public item | K counterpart and owner |
|---|---|
| lib.rs browser module, WebDevice | wb_start, wb_complete drive one browser operation per exclusive session. The module is wasm32 only. |
| make | K probes navigator and GPU, requests device creation and optional attachment on surface zero. |
| recover, attach, resize, detach | K requests executor operations, selecting canvas type and preserving errors for retry. |
| adapter | wb_key supplies the ordered property names. K stops on the first failed get or set. |
| lost, generation, pending | K requests the loss promise, generation or pending state. The host returns the value. |
| submit | wb_submit decodes, formats malformed-frame errors and repairs only debug WriteBuffer generation fields before handoff. |
| poll | wb_poll encodes the executor's ordered replies. |
| destroy, fail_recovery_once, seed_queue_order, seed_excess_upload, seed_loss_guard, uploaded | K requests the corresponding debug operation and the host supplies the result. |
| seed_stale_handle | K latches the session switch until disposal. |
| fixture, fixture_surface | wf_case, wf_scene_at in the vendored K fixture own acceptance recordings. |

Run `./check.sh` with the port environment and RUST_TREE set to Exact3.
The planned benchmark alternates optimized Rust and K decoding of the
reply corpus, checking matching outputs. The native Rust test uses
exact-gpu-device directly. A codec pass gives no live browser evidence.
