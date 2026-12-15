# Timer and wall clock emitters

This group owns the three crate-private modules below. See [the web plan](../PLAN.md)
for publication and [coverage](coverage.csv) for current evidence. There are
no public exports outside the crate.

| Rust item | K counterpart | State owner |
|---|---|---|
| clock::enabled | web_clock_enabled | Plan lends the selected timer count |
| clock::requirement | web_clock_requirement | K selects the first refusal in plan order |
| clock::action_clock | web_clock_action | K checks decoded instructions and reachable roots. Facts retains the answer |
| clock::cold_origin | web_clock_cold_origin | K compares all timer reads with the cold selection |
| clock::handoff | web_clock_handoff | K writes the ordered index array and deadline transfer |
| clock::wire | web_clock_emit | K owns hook validation, ordering, rows, keys, helper selection, elapsed and origin scripts |
| clock::retire | web_clock_retire | K selects the static retirement text |
| wall_time::SOURCE | WEB_TIMERS_SOURCE | K constant shared with resource selection |
| wall_time::admit | web_wall_time_admit | K validates the row and fields in declaration order |
| wall_time::reads | web_wall_time_reads | K selects fields in lexical order. Facts retains the answer |
| wall_time::row | web_wall_time_emit | K owns defaults, projection, validity checks and gates |
| wall_time::sample | web_wall_time_sample | K emits the sampler, locale search and development lookup |
| wall_time::events | web_wall_time_events | K selects listeners and cleanup |
| turn_work::instrument | web_turn_work_emit kind 0 | K counts and splices the turn hook |
| turn_work::number | web_turn_work_emit kind 1 | K counts and splices the parse hook |
| turn_work::rows | web_turn_work_emit kind 2 | K counts and splices the row hook |

The caller lends immutable plan tables, decoded bytecode, expression results
and UTF-8 bytes for one synchronous call. Only the parent publishes the returned
prefix. Negative lengths discard all scratch bytes. Retry capacity failure
with a larger destination. A domain refusal returns diagnostic bytes with
status 5. No views survive return. The emitted browser code owns the timer
queue, visibility listeners and time samples at execution.

Run `RUST_TREE=/path/to/exact3 ./check.sh` with the port environment sourced.
The baseline workload will splice one turn counter into a runtime, comparing
complete output bytes and timing alternating optimized pairs including result
allocation. Record retained output capacity separately. No shipping change is proposed.
