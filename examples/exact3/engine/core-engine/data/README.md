# Engine data group

The interface follows [PLAN](../PLAN.md). The table names the intended
interface. [Coverage](coverage.csv) records the verified subset.
The caller lends one engine at a time. No operation retains a caller view.

| Rust | K | State and publication |
| --- | --- | --- |
| Capability, ticket, info | EaCapability plus work record, ce_capability_ticket, ce_capability_info | API epoch mints the stamp. Session retains work until settlement. Data validates a borrowed capability on every use. |
| SurfaceMessage { target, text } | CeSurfaceMessage | K owns field ends and UTF-8 bytes in window loans until transfer. |
| DataPath on both CoreEngine selections | ce_data_dispatch, ce_request_data, ce_* operations below | Selection stays fixed. Without DATA only the selected clock can run. |
| deliver_reply, deliver_reply_unlanded, replay_delivered | ce_deliver_reply, ce_deliver_reply_unlanded, ce_replay_delivered | Data selects settlement mode, cache operation, writes and refusal. Session applies the answer. State owns the journal. |
| check_reply_admitted, accepts_reply | ce_check_reply_admitted, ce_accepts_reply | Read-only authority and work-state check. |
| issued_deadline, clock_due, clock_due_armed, live_due | ce_issued_deadline, ce_clock_due, ce_clock_due_armed, ce_live_due | Session owns the due queue, state the arm, data the cutoff, batch outcome and rescheduling decisions. |
| released_http, released_calls, cancelled_work, work_events | ce_released_http, ce_released_calls, ce_cancelled_work, ce_work_events | Session grants a batch. Data binds conditional requests to tickets and releases once. |
| take_clipboard_writes, take_haptics | ce_take_clipboard_writes, ce_take_haptics | Session relinquishes matching commands in action order. Data selects callback arguments. |
| take_surface_messages, pop_surface_message | ce_take_surface_messages, ce_pop_surface_message | Data transfers the whole FIFO or its head. |
| set_window_page, set_window_focus | ce_set_window_page, ce_set_window_focus, ce_data_page_request | Host sample is retained across opens after session commit or observed pre-open change. |
| update_host_facts, set_surface_record, set_time, set_place, set_delivery, set_activities | ce_update_host_facts, ce_set_surface_record, ce_set_time, ce_set_place, ce_set_delivery, ce_set_activities | Data validates a candidate. Session settles it before host replacement. |
| publish_module_value (both selections) | ce_publish_module_value | Data owns the resource to ticket and sequence table. Only successful publication spends a sequence. |
| IbexAppCarrier, LocalCall, LocalRequest | js-ibex handles of the same names | JS engine owns the executable and reply bytes. |
| open_ibex_carrier | External JS | Rust forwards the plan, bytecode and configuration to IbexAppCarrier::from_plan. |
| drive_ibex_calls, drive_ibex_calls_with_fence | ce_drive_ibex_calls, ce_drive_ibex_calls_with_fence | Data owns round credits, batch cursor, fence latch and verdict order. JS answers one admitted call at a time. |

Run `./check.sh` with the environment in [PORTING](../../../PORTING.md)
and RUST_TREE pointing at the pinned workspace. The oracle and adapter
are scaffolding and count separately.

## Implemented boundaries

The three files account for 1,640 Rust lines. K owns both subscription
selections. K indexes pages by the high 59 bits of the resource ID.
Each page owns 32 pairs of ticket and sequence, a group number and two
child links. K requests a reserve before the effect and links a fresh
page only after success. All 64 bits of a resource or ticket are usable.
The carrier drives the 64-round protocol in eight words. Rust forwards
open directly to JS and performs requested JS and engine calls. The K
driver retains the full batch and verdict counts, asking for one more
verdict slot at a time. The adapter lends the unpublished suffix.

The data.rs row is partial. The capability descriptor uses four words
for ticket, session, generation and owner. The API keeps the opaque
stamp. K skips unchanged page samples, selects the session or plan,
orders authority checks, selects HTTP and cancellation work,
and uses separate entries for live, unlanded and replayed delivery.

K keeps message payloads and transfer order in two exclusive loans.
surface.lsrk encodes the shared CeSurfaceMessage offsets, controls
compaction and grants, and returns validated spans to Rust for string
conversion. Rust no longer retains messages in a free list or pool.
The header reader uses batches of 16 CeSpan rows and carries the first
valid ETag and Last-Modified across batches. K validates and selects
the header spans and decides conditional and forbidden storage.

visits.lsrk replaces the callback loop in visit_due_bounded. The frame
counts fires per batch or per raw timestamp. Two K predicates select
the deferred mutations to restore and the live turns to reschedule.
The adapter issues the session requests chosen by the frame.
For replay K rejects incomplete live recordings before geometry sync,
selects times by their raw bits and tests the actual due head against
the scheduled step. For call metrics K computes both new counters and
overflow flags. The host applies its compilation policy at each flagged
store in order.

The shared interfaces come from the lead's shared directory.
Each K file imports the declarations it uses. The group assembly resolves
those files once and runs separate import tests for all three consumers.

| Shared module | Ownership in data.rs |
| --- | --- |
| services.lsrk | paths.lsrk passes the immutable DATA and SELECT fields through CeEngineServices to ce_request_data for all 12 operations. The adapter projects the result into the corresponding Rust type. |
| facts_update.lsrk | CeFactsUpdate consumes the callback once, selects the session and permits publication only after ce_update_host_facts returns 44 or 45. The caller still supplies the captured Rust closure. |
| conditional.lsrk and loans.lsrk | conditional_map.lsrk owns CeConditionalMap and its sorted prefix of CeConditional rows. On a short loan the caller grants another row. Failed growth prevents the new validators from being published. |
| journal_store.lsrk | turns.lsrk tracks the absolute clock and replay indices. After the state ce_record conversion, K appends a handle for each API payload and uses the batch suffix for live sample lookup. |

Rust still checks the opaque stamp, holds typed HostFacts and API Turn
payloads, executes session transactions, derives keys, decodes typed
answers and mutates images. See [blockers](BLOCKERS.md).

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
the evidence run to finish. The full graph check is mandatory and runs
last. The lead assembler reads the complete manifest directly.
A failed join returns a nonzero exit after saving the earlier
results. Rung 3 remains blocked. Logs live under
`$CARGO_TARGET_DIR/ce-data`. The unmodified checkout stays read-only.

Run `./check.sh k-only` to build both production targets with no Rust
source tree. `oracle/controls.py` discovers every installed binding and
injects one bypass per symbol. Its probe still gets the expected return
from the Rust fixture. It must detect the missing call in the trace.
The suite also substitutes default results in selected real Rust tests
and requires those tests to fail.

Run `./check.sh bench` for the paired sample baseline. The normal check
reruns one fault per module and verifies the sampled sweep ledgers.
Refresh only edited subjects, for example with
`./oracle/sweep.sh clock replies`. Each ledger is
checked against the current K_PIN, source, assembled program, generated tests,
vendor bytes and ledger in oracle/sweep-pins.json.
Equivalent survivors are described in [mutation-survivors.tsv](mutation-survivors.tsv).

Line counts exclude generated code. The fifteen group modules have 946
lines, with 82 dependency selection lines under support. The test
harness adds 2,122 Rust, Python and shell lines and 913 K test lines.
The separate adapter adds 892 lines including its installer and test
instrumentation. None of the scaffolding is counted in coverage.

A separate three-module native build passes CeSpan rows from a client
to header_rows.lsrk and checks the resulting offsets across calls.
The production header_batch builds on native64 and wasm32 with its
local FixedArray of imported CeSpan rows. A sibling test file imports
all three modules and runs on the native arms, Pilot and Wasm32.

The native generated comparison uses unmodified methods from the Rust
pin with controlled session inputs. Only NaN results are compared by
class. Every other result is compared bit for bit, including both zeros.
Two fixed runtime probes measure the target Rust min and max tie rules.
K tests cover both policies independently of the host. A separate
boolean distinguishes an absent seek from any floating-point end time. Evidence identifies
the host and observed rules. A run covers only its actual machine.
The probe under repro shows why the general host update callback remains
outside the K ABI. The check verifies the compiler's diagnostic too.
