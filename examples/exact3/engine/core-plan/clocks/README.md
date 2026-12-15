# Session clocks

Scope is the two paths in coverage.csv. Join the frozen schema once, the
vendored dependencies, timers, formatting and live state in that order.
Run `RUST_TREE=... ./check.sh` with the compiler, Lean checker, target and
cache variables from PORTING.md. Use `./check.sh bench` for paired virtual
frame scheduling on the same anchors and frame indices, comparing exact
bits before reporting elapsed time. This is a baseline only.

## Interface and ownership

The session lends disjoint storage to the clock functions. Slot ids retain
their generation. Scalar transport preserves f64 bits. Only the session
can commit the returned candidate, after the core accepts its effects.
A refusal discards unpublished buffers. An unexpected trap invalidates
the candidate and leaves its charge unknown.

| Rust surface | K counterpart | State and lifetime |
|---|---|---|
| instant | cp_clocks_instant | Pure Gregorian range check |
| TimeContext, epoch_at_zero, utc_offset, locale, time_zone, Default, from_host_facts | CpTimeContext and cp_time_context | Clock context owns epoch and offset bits and copied UTF-8. Session supplies host facts. |
| LiveTimes, context, Default, Clone | empty snapshot and candidate copy in cp_live_times_stage | Session retains one published context, sorted slots and text storage. |
| LiveTimes::due, has_text | cp_live_times_due, cp_live_times_has_text | Borrow the published snapshot. |
| LiveTimes::stage | cp_live_times_stage and cp_live_times_write | Clock candidate owns property changes, CpLiveNode state, reservations, due times, ordered turn requests and cleanup. Core answers liveness and applies effects. |
| FIRE_LIMIT, row_interval, virtual_frame, beat_after | CP_CLOCKS_FIRE_LIMIT, cp_clocks_interval, cp_clocks_virtual_frame, cp_clocks_beat_after | Pure arithmetic. Frame multiplication precedes division. |
| TimerKey::{Str,Num,Bool}, from_value | cp_clocks_key | K validates values, normalizes zero and compares payloads. A staged key transfers with the update. |
| TimerSlot, armed, current_key, next_ms, frame_base, frame_k, rearmed_live | CpTimerSlot and clock slot buffers | Clock owns phase and key. Session retains lowered gate and key program handles. |
| TimerUpdate, init | CpTimerUpdate, cp_clocks_init | Lowering requests in declaration order. Install initial slots before boot gating. |
| gate_step, apply | cp_gate_step, cp_clocks_apply | Eval supplies results in request order. Discard all pending updates on refusal. |
| due | cp_clocks_due | Read armed finite slots in plan order, breaking ties by wait class then index. |
| step, reschedule_live | cp_clocks_step, cp_clocks_finish, cp_reschedule_live | Advance before action dispatch. Restore the change key even on refusal. Reconcile live phase only on success. |

External call targets remain with the plan, evaluator, session, core turn
and scene name tables. The adapter transports their requests and replies.
