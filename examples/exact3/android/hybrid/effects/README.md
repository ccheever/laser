# Session effects

The [crate interface](../README.md) shows where this group joins the session.
The session lends each operation its own mutable state and backing
storage. A return ends every loan. The session frees the stores after
retiring live operations. The effect boundary has four owners.

* Clipboard writes own a mount, FIFO bytes, serial and a single writer.
  Remount drops pending and active writes while preserving the serial.
* HTTP owns the exchange index, dispatch status, aborts, frame lengths,
  UTF-8 validation and ordered headers. The loader supplies resolved
  request rows. The host performs network operations.
* Local calls own serials, live sequences, continuations and the
  pending byte queue. The engine lends opaque capability identities
  and reports admission and delivery outcomes.
* Deadlines own a pauseable clock and one outstanding arm. The engine
  supplies its current deadline and verdicts. The host samples time.

See [coverage.csv](coverage.csv) for the status of each assigned file.

## Interface and ownership

These names describe the group boundary. The release manifest is
[join.txt](join.txt). All state belongs to one session. Host loans
expire on return. A size refusal permits retry before publication.
The host discards unpublished state on a trap.

| Rust item | K operation or layout | Owner and lifetime |
|---|---|---|
| Mount, Writes, Default | zeroed 15-word clipboard store | K retains session, generation, lifecycle, account and writer |
| Writes::observe, push | ah_clipboard_observe, ah_clipboard_push | K changes mount and owns FIFO bytes |
| Writes::next, active_ticket, finish | ah_clipboard_next, ah_clipboard_active_ticket, ah_clipboard_finish | K holds one write until finish or remount |
| PauseableClock::new, now_ms, pause, resume | AhClockSample, ah_clock_sample, ah_deadlines_now, ah_deadlines_set_clock_paused | Host samples Instant and lends a callback, K owns time and pause accounting |
| DeadlineState, Default | AhArmSlot, ah_alarm_stage, ah_alarm_read, ah_alarm_post | K owns arm lifetime, engine issues an opaque stamp |
| ScheduledDeadline, WakeOutcome | AhScheduledDeadline, AhWakeOutcome | Session returns a copied snapshot or Ignored, Ran, Refused (driver codes 0, 8, 9) |
| Session::install_live_clock, set_clock_paused | ah_deadlines_install_live_clock, ah_deadlines_set_clock_paused | K tracks installation and clears the arm on pause |
| Session::next_deadline, wake_deadline | ah_deadlines_next_deadline, ah_deadlines_wake_deadline, ah_clock_verdict, ah_deadline_step, ah_message_write | K owns turn order, target, refusal and publication, engine and loader perform each requested step |
| Session::set_test_clock_ms, set_clock_paused_for_test | ah_deadlines_set_test_clock_ms, ah_deadlines_set_clock_paused_for_test | K retains manual raw bits |
| PendingHttp | AhPendingHttp, AhPacketBank, ah_packet_start, ah_packet_read, ah_http_unpack, ah_packet_retire | Queue releases a copy to the caller on dispatch |
| QueueTransport::new, Transport::start, abort | ah_http_begin, ah_exchange_size, ah_http_start, ah_exchange_pending, ah_http_dispatch, ah_http_retire, ah_cancel_enqueue, ah_cancel_take | K orders start, dispatch and cancellation by id and ticket, loader owns opaque Exchange |
| encode_http_requests, encode_http_headers, decode_http_headers | ah_http_encode_http_requests, ah_http_encode_http_headers, ah_http_decode_http_headers, ah_http_piece | K validates lengths and writes bytes, spans and error text to caller storage |
| failure_kind_from_wire, preload_stands_in | ah_http_failure_kind_from_wire, ah_http_preload_stands_in | Stateless conversion and eligibility |
| launch_urls, launch_requests | ah_http_offer_url, ah_http_launch_urls, ah_http_launch_requests | Loader resolves rows, K preserves ordinal and filters duplicates |
| LocalCalls, Default | zeroed five-word header and ordered eight-word slots | K owns serial, activation, sequences, continuation identity and frame bytes |
| Session::pump_after_activation, pump_with_local_calls | ah_local_activate, ah_local_drain, ah_local_batch, ah_local_route, ah_local_lookup, ah_local_named | K budgets drains, checks fence outcomes and selects rows, the engine supplies capabilities |
| LocalCalls::next, issue, advance | ah_local_next, ah_call_reserve, ah_local_issue, ah_local_advance, ah_slot_change | K allocates tickets and controls invocation lifetime, Ibex lends Promise handles |
| unavailable | ah_local_failure, ah_local_result | K writes refusal text and decides which result to deliver |
| Session::take_local_calls | ah_call_output, ah_local_calls_take_local_calls, ah_script_prune | K revokes retired calls before publishing the pending prefix |
| Session::publish_local_sample | ah_local_sample, ah_local_calls_publish_local_sample, ah_sample_next, plan_values_decode_abi | K advances a live sequence only on acceptance |
| Session::complete_local_call | ah_slot_find, ah_local_calls_complete_local_call, ah_local_finish, ah_local_resume, ah_local_result | K retires before checking admission, engine receives at most one reply |

## Host boundary

The 21 deadline words hold everything needed to post the arm
except the private engine stamp. Rust retains the stamp and samples
seconds and subsecond nanoseconds since session creation. The live
clock callback reads K. Each wake step requests just one engine or
loader operation. The final word selects the host zero-tie rule.
Diagnostic formatting uses the shared error store.

HTTP and local calls remain partial. The host holds opaque exchanges,
capabilities and Ibex invocations in slots. It lends backing storage,
calls the engine and VM, and materializes Rust strings, requests and
values. K specifies slot order, release, queue edits, continuation
identity and progress. Each retained bank must fit the u32 slice
ABI. K encodes large frames in parts. It requests a host overflow
probe only on the edge that would overflow Rust's next ID.
See [research.md](research.md) for limits, source contracts and measured costs.

## Checking the group

Run `./effects/check.sh` from the crate with the pinned environment
in [PORTING.md](../../../PORTING.md). The default check writes
[evidence.json](evidence.json). It harvests 539 records in a scratch
Rust package, compares them byte for byte with the committed vectors,
and replays the effects library independently on optimized native,
ASan/UBSan, Pilot and wasm32. The native comparison exercises another
million inputs per HTTP operation. A separate comparison checks one
million local sample payloads. Another compares one million deadline
calculations by bits. The test-only source scanner replays 27 deadline
observations and 22 HTTP observations. The OS supplies file contents
and metadata. A fresh package then runs the original tests with the
effects, flight and session adapters together. The original cases
keep their ignore attributes. Six extra
probes cover a paused clock, script serials, loan slots, sample decoding,
large frames and two concurrent requests within one real Ibex invocation.

* `./effects/check.sh adapter` isolates the effects adapter.
* `./effects/check.sh replay` runs the three-arm comparison alone.
* `./effects/check.sh stress` repeats the native seeded comparison.
* `./effects/check.sh trial deadlines` runs the focused comparison
  with 4,096 generated inputs. `trial contracts` runs the source queries.
* `./effects/check.sh sweep deadlines` and `sweep contracts` refresh
  only the selected subject. Use `carrier` for local calls and
  `transport` or `fragments` for HTTP. Each sweep tries up to 40 faults with
  two workers. Wasm refusal stops that trial immediately. Three-arm
  parity checks the rest. The check verifies the input and result
  hashes before reusing a sweep.
* The earlier sweep inputs and compiler pins are in
  [history.json](oracle/history.json). The current check verifies
  [the combined graph](oracle/inputs.json) and the separate focused
  ledgers. A change to the replay graph invalidates cached directed
  results. `audit` runs the same checks without forcing unchanged
  sweeps.
* From the effects directory, `python3 repro/check.py` runs the two
  shared storage limit examples without allocating the payloads.
* `./effects/check.sh bench` prints the owned byte counts and paired
  times for 100,000 three-header decodes. See [raw pairs](oracle/bench.tsv).

## Size

Nine release files contain 951 K lines. Group scaffolding includes
1,092 Rust lines for the oracle, comparison, probes and timing, 971 Rust
adapter lines, 1,021 K replay lines, 1,011 Python lines, 17 JavaScript
lines and 16 shell lines.
Separate copied scaffolding includes 471 lines of loader Rust, 119
lines of plan decoder and pool templates and 154 Python lines. These
counts exclude parent utilities and compiler output. Coverage counts
only the seven assigned Rust files.
