# Engine data group

The interface follows [PLAN](../PLAN.md). The table names the intended
interface. [Coverage](coverage.csv) records the verified subset.
The caller lends one engine at a time. No operation retains a caller view.

| Rust | K | State and publication |
| --- | --- | --- |
| Capability, ticket, info | EaCapability plus work record, ce_capability_ticket, ce_capability_info | API epoch mints the stamp. Session retains work until settlement. Data validates a borrowed capability on every use. |
| SurfaceMessage { target, text } | CeSurfaceMessage | Window holds both strings until transfer. |
| DataPath on both CoreEngine selections | ce_data_path_* dispatch, ce_* operations below | Selection stays fixed. Without DATA only the selected clock can run. |
| deliver_reply, deliver_reply_unlanded, replay_delivered | ce_deliver_reply, ce_deliver_reply_unlanded, ce_replay_delivered | Data selects settlement mode, cache operation, writes and refusal. Session applies the answer. State owns the journal. |
| check_reply_admitted, accepts_reply | ce_check_reply_admitted, ce_accepts_reply | Read-only authority and work-state check. |
| issued_deadline, clock_due, clock_due_armed, live_due | ce_issued_deadline, ce_clock_due, ce_clock_due_armed, ce_live_due | Session owns the due queue, state the arm, data the cutoff, batch outcome and rescheduling decisions. |
| released_http, released_calls, cancelled_work, work_events | ce_released_http, ce_released_calls, ce_cancelled_work, ce_work_events | Session grants a batch. Data binds conditional requests to tickets and releases once. |
| take_clipboard_writes, take_haptics | ce_take_clipboard_writes, ce_take_haptics | Session relinquishes matching commands in action order. Data selects callback arguments. |
| take_surface_messages, pop_surface_message | ce_take_surface_messages, ce_pop_surface_message | Data transfers the whole FIFO or its head. |
| set_window_page, set_window_focus | ce_set_window_page, ce_set_window_focus | Host sample is retained across opens after session commit or observed pre-open change. |
| update_host_facts, set_surface_record, set_time, set_place, set_delivery, set_activities | ce_update_host_facts, ce_set_surface_record, ce_set_time, ce_set_place, ce_set_delivery, ce_set_activities | Data validates a candidate. Session settles it before host replacement. |
| publish_module_value (both selections) | ce_publish_module_value | Data owns the resource to ticket and sequence table. Only successful publication spends a sequence. |
| IbexAppCarrier, LocalCall, LocalRequest | js-ibex handles of the same names | JS engine owns the executable and reply bytes. |
| open_ibex_carrier | ce_open_ibex_carrier | Construction passes plan, bytecode and config to JS. |
| drive_ibex_calls, drive_ibex_calls_with_fence | ce_drive_ibex_calls, ce_drive_ibex_calls_with_fence | Data owns round credits, batch cursor, fence latch and verdict order. JS answers one admitted call at a time. |

Run `./check.sh` with the environment in [PORTING](../../../PORTING.md)
and RUST_TREE pointing at the pinned workspace. The oracle and adapter
are scaffolding and count separately.

## Implemented boundaries

The three files account for 1,640 Rust lines. K owns both subscription
selections. Its table asks for a larger loan before publication and
commits only following successful settlement. The carrier issues an
open request and drives the 64-round protocol in eight words. The Rust
bridge lends plan, configuration and bytecode in slots 1, 2 and 3. It
runs the JS constructor, performs each requested engine or JS operation,
and projects the ordered verdicts, with or without the fence flag.
The public JS types are borrowed from the JS dependency.

The data.rs row is partial. The capability descriptor uses four words
for ticket, session, generation and owner. The API keeps the opaque
stamp. The adapter holds the work record and the string pairs named by
message handles. Rust still fills the message pool, checks the stamp,
performs typed session and plan operations, visits clock work, derives
request keys, mutates kept images and writes the journal. K owns the
conditional table, header decisions and FIFO transfers. The active
delivery, unlanded delivery and replay have separate ce_data_path_*
entries. K orders authority checks and selects HTTP and cancellation
work. Other trait methods call the specific operations in the table.
Some disabled paths still return empty Rust values. set_delivery uses
the general host update path in the adapter. See [blockers](BLOCKERS.md).

## Reproduce

With the lane environment loaded, run `./check.sh` here. In another
checkout supply LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR,
RUST_TREE, RUSTUP_TOOLCHAIN, K_PIN and EXACT3_PIN. The runner stages a
private Rust copy, checks the unmodified cases, observes a separate
Rust run, then installs bindings and verifies the tests are unchanged.
It records the stock contract compile error and the three stock mirror
panics alongside the adapted results. It also checks the development
feature, which enables SSR. It reproduces both clipboard failures under
exact_native and runs the clipboard tests separately with RUSTFLAGS
cleared to reach the portable test writer. Matching known failures permit
the evidence run to finish. Rung 3 remains blocked. Logs live under
`$CARGO_TARGET_DIR/ce-data`. The unmodified checkout stays read-only.

Run `./check.sh bench` for the paired sample baseline. The normal check
reruns one fault per module and verifies the sampled sweep ledgers.
To regenerate the ledgers run
`./oracle/sweep.sh authority subscriptions ibex_carrier facts replies clock delivery kept`.
The equivalent survivor is described in [mutation-survivors.tsv](mutation-survivors.tsv).

Line counts exclude generated code. The eight group modules have 598
lines, with 81 dependency selection lines under support. The test
harness adds 894 Rust, Python and shell lines and 425 K test lines.
The separate adapter adds 690 lines including its installer and test
instrumentation. None of the scaffolding is counted in coverage.
