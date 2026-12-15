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
| LiveTimes::stage | cp_clocks_layout, cp_live_times_write, cp_clocks_prune, cp_live_times_stage and cp_clocks_advance | Clock candidate owns property changes, packed live node state, reservations, due times, ordered turn requests and cleanup. Core answers liveness and applies effects. |
| FIRE_LIMIT, row_interval, virtual_frame, beat_after | CP_CLOCKS_FIRE_LIMIT, cp_clocks_interval, cp_clocks_virtual_frame, cp_clocks_beat_after | Pure arithmetic. Frame multiplication precedes division. |
| TimerKey::{Str,Num,Bool}, from_value | cp_clocks_key | K validates values, normalizes zero and compares payloads. A staged key transfers with the update. |
| TimerSlot, armed, current_key, next_ms, frame_base, frame_k, rearmed_live | CpTimerSlot fields in clock slot buffers | Clock owns phase and key. Session retains lowered gate and key program handles. |
| TimerUpdate, init | CpTimerUpdate fields, cp_clocks_batch, cp_clocks_requests and cp_clocks_init | Lowering requests in declaration order. Install initial slots before boot gating. |
| gate_step, apply | cp_clocks_eval, cp_gate_step, cp_clocks_apply | Eval supplies results in request order. Discard all pending updates on refusal. |
| due | cp_clocks_due | Read armed finite slots in plan order, breaking ties by wait class then index. |
| step, reschedule_live | cp_clocks_step, cp_clocks_invoke, cp_clocks_finish, cp_reschedule_live | Advance before action dispatch. Restore the change key even on refusal. Reconcile live phase only on success. |

External call targets remain with the plan, evaluator, session, core turn
and scene name tables. The adapter transports their requests and replies.

## Reproduction

Run `./check.sh` from this group. The defaults use the sourced toolchain
and RUST_TREE or the local Rust reference. In a clean checkout the
fallback is EXACT3_BASE and an isolated temporary target. Use a fresh
CARGO_TARGET_DIR when changing Exact3 pins. The static K build reads
only the frozen schema, vendor snapshots and production fragments.
The scratch copy of Exact3 receives private Rust tests for the five
vector harvests, generated comparisons and two adapter probes. None
of the original clock bodies change during reference collection.

The skip check builds a separate instrumented adapter. It compares
the same two probes against the original Rust, then returns early from
one adapter function at a time. Each change must affect the observed
trace. The full integration restores the original manifest and tests
and replaces both production modules with the ordinary adapter. The
test sections are retained verbatim. It runs the unmodified stock
census, the complete dependent exact-core-cost and exact-core-plan.
Candidate ledgers go to scratch. A failing suite makes the script exit
nonzero after writing evidence.json.

Text, string keys and math each use a deterministic generated stream.
Malformed UTF-8 is compared against Rust's UTF-8 boundary before
constructing a Rust string. The arithmetic comparison uses libm 0.2.16
from the pinned lockfile and separately measures platform differences
for floor, ceil, round and Euclidean remainder, in that order. NaN
results compare by class. Every other floating result compares by bits,
including signed zero. NaN keys are refused.

Run `./check.sh mutations` for the additional sample of 40 mutations
per implementation file with seed 41. The driver joins each mutated
copy, builds it with Lean and checks the committed vectors and private
tests. Each survivor needs an explanation in mutation-survivors.tsv.
The main check separately requires seventeen specific changes to fail
under laser test. The lead graph takes the production order from
join.txt. See NOTES.md for buffer layouts and completion codes.

## Scope of the adapter

The combined session is the persistent writer defined by PLAN.md.
The adapter supplies Vec storage and dispatches requests against the
Rust plan, evaluator, session, core and names. K sizes the working
stores, owns their initialized prefixes, stages timer keys, validates
and orders evaluation, sets and restores the invoke context, prunes
dead slots, constructs text and controls effect order and completion.
The adapter maps results to the existing Rust types and lends buffers
for the duration of a call. It does not format dates or schedule work.
Rust keeps the public context view and slot fields read by other files.
External acceptance and the lifetime of the session remain with their
respective owners. This is a replacement of the two assigned modules
inside a Rust application, with no claim about the full K session.

The 776 production K lines exclude vendors. Private Rust oracle tests
and probes total 736 lines. The two Rust adapters use 539 lines. The
benchmark, generators, probes, scripts, generated bindings and vectors
receive no port credit.
