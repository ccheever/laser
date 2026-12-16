# Session effects

Use the [public interface](../README.md) for all Rust and K names.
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

These are the ownership targets. See coverage.csv for measured progress.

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
| PauseableClock::new, now_ms, pause, resume | zeroed clock words, ah_deadlines_now, ah_deadlines_set_clock_paused | Host samples Instant and lends a callback, K owns time and pause accounting |
| DeadlineState, Default | clock and arm words | K owns arm lifetime, engine issues an opaque stamp |
| ScheduledDeadline, WakeOutcome | AhScheduledDeadline, AhWakeOutcome | Session returns a copied snapshot or Ignored, Ran, Refused (driver codes 0, 8, 9) |
| Session::install_live_clock, set_clock_paused | ah_deadlines_install_live_clock, ah_deadlines_set_clock_paused | K tracks installation and clears the arm on pause |
| Session::next_deadline, wake_deadline | ah_deadlines_next_deadline, ah_deadlines_wake_deadline, ah_deadline_step | K owns turn order, target, refusal and publication, engine and loader perform each requested step |
| Session::set_test_clock_ms, set_clock_paused_for_test | ah_deadlines_set_test_clock_ms, ah_deadlines_set_clock_paused_for_test | K retains manual raw bits |
| PendingHttp | AhPendingHttp and header spans | Queue releases a copy to the caller on dispatch |
| QueueTransport::new, Transport::start, abort | zeroed exchange store, ah_http_start, ah_http_retire | K orders start, dispatch and cancellation by id and ticket, loader owns opaque Exchange |
| encode_http_requests, encode_http_headers, decode_http_headers | ah_http_encode_http_requests, ah_http_encode_http_headers, ah_http_decode_http_headers | K validates lengths and writes bytes, spans and error text to caller storage |
| failure_kind_from_wire, preload_stands_in | ah_http_failure_kind_from_wire, ah_http_preload_stands_in | Stateless conversion and eligibility |
| launch_urls, launch_requests | ah_http_launch_urls, ah_http_launch_requests | Loader resolves rows, K preserves ordinal and filters duplicates |
| LocalCalls, Default | zeroed five-word header and ordered eight-word slots | K owns serial, activation, sequences, continuation identity and frame bytes |
| Session::pump_after_activation, pump_with_local_calls | ah_local_activate, ah_local_drain, ah_local_route, ah_local_next, ah_local_issue | K budgets drains and allocates tickets, engine supplies capabilities, Ibex owns Promise objects |
| Session::take_local_calls | ah_local_calls_take_local_calls | K revokes retired calls before publishing the pending prefix |
| Session::publish_local_sample | ah_local_calls_publish_local_sample | K advances a live sequence only on acceptance |
| Session::complete_local_call | ah_local_calls_complete_local_call | K retires before checking admission, engine receives at most one reply |

## Checking the group

Run `./effects/check.sh` from the crate. It regenerates the capture in
a scratch package at the Exact3 pin. It compares all 385 records in
order before building three-arm and wasm32 replays. The capture adds
observers around the original calls. It records the actual engine
completion sequence on a wake, including the sample used by Rust.
For HTTP and local calls it records the pre-call queue plus the
observed publication, removal or refusal. The installed adapter is a
separate build. It replaces these four modules in a fresh copy. A
failed assertion with one K call disabled is required for each entry.
The two extra probes exercise a paused clock, failure classification
and script serials. They do not count as upstream tests.

`./effects/check.sh audit` also repeats each mechanical sample.
`./effects/check.sh stress` runs the seeded native comparison alone.
`./effects/check.sh bench` runs optimized paired batches of 100,000
three-header decodes. The first pair warms the code. Later rows give
the pair number and Rust and K elapsed nanoseconds. Both paths return
owned strings. The adapter lends 4,096 span bytes and 128 error bytes
per decode. See [the crate research](../research.md) for limitations.

The five release files contain 609 K lines. Scaffolding uses 583 Rust
lines for harvest, marshaling, extra probes, comparison and timing,
594 Rust lines for the adapter, 386 K replay lines, 171 Python lines
and 10 shell lines. The parent accounts for shared utilities.
