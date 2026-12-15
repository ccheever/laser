# Session clocks

Scope is the two paths in coverage.csv. Join the frozen schema once, the
vendored dependencies, timers, formatting and live state in that order.
Run `RUST_TREE=... ./check.sh` with the compiler, Lean checker, target and
cache variables from PORTING.md. Use `./check.sh bench` for paired virtual
frame scheduling on the same anchors and frame indices, comparing exact
bit checksums before reporting elapsed time. This is a baseline only.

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
| LiveTimes, context, Default, Clone | empty prefix and cp_live_times_begin | Session retains one published context, sorted slots and text storage. |
| LiveTimes::due, has_text | cp_live_times_due, cp_live_times_has_text | Borrow the published snapshot. |
| LiveTimes::stage | cp_live_times_stage and cp_live_times_write | Clock candidate owns property changes, packed live node state, reservations, due times, ordered turn requests and cleanup. Core answers liveness and applies effects. |
| FIRE_LIMIT, row_interval, virtual_frame, beat_after | CP_CLOCKS_FIRE_LIMIT, cp_clocks_interval, cp_clocks_virtual_frame, cp_clocks_beat_after | Pure arithmetic. Frame multiplication precedes division. |
| TimerKey::{Str,Num,Bool}, from_value | cp_clocks_key | K validates values, normalizes zero and compares payloads. A staged key transfers with the update. |
| TimerSlot, armed, current_key, next_ms, frame_base, frame_k, rearmed_live | CpTimerSlot fields in clock slot buffers | Clock owns phase and key. Session retains lowered gate and key program handles. |
| TimerUpdate, init | CpTimerUpdate fields, cp_clocks_init | Lowering requests in declaration order. Install initial slots before boot gating. |
| gate_step, apply | cp_gate_step, cp_clocks_apply | Eval supplies results in request order. Discard all pending updates on refusal. |
| due | cp_clocks_due | Read armed finite slots in plan order, breaking ties by wait class then index. |
| step, reschedule_live | cp_clocks_step, cp_clocks_finish, cp_reschedule_live | Advance before action dispatch. Restore the change key even on refusal. Reconcile live phase only on success. |

External call targets remain with the plan, evaluator, session, core turn
and scene name tables. The adapter transports their requests and replies.

## Reproduction

The scratch tree lives below CARGO_TARGET_DIR. It receives extra Rust
tests for access to private functions. The five tests use the original
clock bodies unchanged. The stock control restores the original sources.
The overlay replaces both production modules and retains their complete
test modules byte for byte. It links the generated static library and
runs all tests of exact-core-plan and exact-core-cost, even after a
census failure. See evidence.json for results. The candidate ledger goes
to scratch. The reference ledger is never regenerated.

The main check runs two private loan probes, the schema import,
the Rust comparison, replay and the targeted mutations before reporting
integration status. Its exit code stays nonzero if any Cargo suite fails.
Run `./check.sh mutations` for the larger seeded sample. This runs 40
mutations per implementation file with seed 41, the committed vectors,
a Lean build and a C driver that invokes the boolean tests. Each surviving
mutation needs an explanation in mutation-survivors.tsv. The main
check also requires twelve specific changes to fail under laser test.
The K build uses join.txt in the lead graph. oracle/replay.py gives the
standalone join order. See NOTES.md for the buffer layouts.

## Scope of the adapter

CpSession owns the arena loans in the full graph. The Rust adapter
supplies Vec storage for those loans in this isolated experiment. K
allocates locations in the live prefix, sorts and compacts slots, stages
keys and text and issues write requests. Rust passes plan rows, invokes
the requested evaluator or action, maps returned errors, supplies core
liveness and dispatches the requested core and name operations. It keeps
the Rust TimeContext projection and the slot fields read by hooks.
The adapter acquires key backing space before commit. No allocation is
required in cp_clocks_apply. Rust drops discarded backing allocations.

The 646 production K lines exclude vendors. The private Rust oracle
uses 429 lines across five test files. The Rust adapter uses 510 lines.
The separate benchmark, test generators, K probes, scripts, generated
bindings and vectors receive no port credit.
