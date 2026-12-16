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
| LiveTimes, context, Default, Clone | CpLiveImage, CpLiveStore, cp_live_keep, cp_live_sizes, cp_live_lend | The session retains a handle to an immutable K snapshot. Clones share that handle. |
| LiveTimes::due, has_text | cp_live_deadline, cp_session_live_text | Query the published snapshot. |
| LiveTimes::stage | cp_clocks_layout, cp_live_times_write, cp_clocks_prune, cp_live_times_stage_context, cp_clocks_stage_stream and cp_clocks_advance | Clock candidate owns property changes, packed live node state, reservations, due times, ordered turn requests and cleanup. Core answers liveness and applies effects. |
| FIRE_LIMIT, row_interval, virtual_frame, beat_after | CP_CLOCKS_FIRE_LIMIT, cp_clocks_interval, cp_clocks_virtual_frame, cp_clocks_beat_after | Pure arithmetic. Frame multiplication precedes division. |
| TimerKey::{Str,Num,Bool}, from_value | cp_clocks_key | K validates values, normalizes zero and compares payloads. A staged key transfers with the update. |
| TimerSlot, armed, current_key, next_ms, frame_base, frame_k, rearmed_live | CpTimerWords, cp_timer_reset, cp_timer_adjust and cp_timer_read | Clock owns phase and key. Session retains lowered gate and key program handles. |
| TimerUpdate, init | CpTimerEdit, cp_clocks_batch, cp_clocks_requests, cp_clocks_init and cp_clocks_boot_error | Lowering requests in declaration order. Install initial slots before boot gating. |
| gate_step, apply | cp_run_resolve, cp_image_read, cp_clocks_eval, cp_gate_step, cp_clocks_apply, cp_timer_stage and cp_timer_publish | Eval supplies results in request order. Discard all pending updates on refusal. |
| due | cp_clocks_due | Read armed finite slots in plan order, breaking ties by wait class then index. |
| step, reschedule_live | cp_clocks_step, cp_clocks_invoke, cp_clocks_finish, cp_reschedule_live | Advance before action dispatch. Restore the change key even on refusal. Reconcile live phase only on success. |

External call targets remain with the plan, evaluator, session, core turn
and scene name tables. The adapter transports their requests and replies.

## Reproduction

Run `./check.sh` with RUST_TREE or EXACT3_BASE and the environment
from PORTING.md. Use a fresh CARGO_TARGET_DIR when changing Exact3 pins.
The standalone build uses the shared schema, vendor snapshots, production
fragments and the lead's shared modules and session owner generators.
Use the full core-plan checkout so those modules are present. Oracle
and adapter builds use a disposable Rust workspace. The stock census has its own tree and Cargo target. Each
command has a timeout. The full check writes evidence.json and exits
nonzero if either census fails.

The scratch harness appends tests to the original modules, collects
their vectors and compares them with oracle/vectors.tsv. Replay uses
three native test arms and Wasm32 in Node. The generated differential
covers text, string keys, arithmetic and mixed slot updates. A separate
optimized Rust driver extracts civil and english from the reference and
compares extreme calendar and relative dates in release mode.

The adapter probe must produce both the Rust answers and a trace of
successful generated K binding returns for each module. A second copy
of Rust LiveTimes in the probe binary must produce those same answers
and fail the call check. Early returns at each adapter entry must alter
the observed answers. The integration step removes the probes and
instrumentation before running the unmodified tests.

Text, string keys and math each use a deterministic generated stream.
Malformed UTF-8 is compared against Rust's UTF-8 boundary before
constructing a Rust string. The arithmetic comparison uses libm 0.2.16
from the pinned lockfile and separately measures platform differences
for floor, ceil, round and Euclidean remainder, in that order. NaN
results compare by class. Every other floating result compares by bits,
including signed zero. NaN keys are refused.

Run `./check.sh unicode` to compare both case mappings of every Unicode
scalar with the pinned Rust compiler. See unicode.json for the run.

Run `./check.sh mutations` for the additional sample of 40 mutations
per implementation file with seed 41. The driver joins each mutated
copy, builds it with Lean and checks the committed vectors and private
tests. Each survivor needs an explanation in mutation-survivors.tsv.
Use file stems after mutations to resample just the changed files.
The main check separately requires 33 specific changes to fail
under laser test. The lead graph takes the production order from
join.txt. See NOTES.md for buffer layouts and completion codes.

## Scope of the adapter

The combined session is the persistent writer defined by PLAN.md.
The shared K owners retain the live image and both timer images.
The adapter supplies temporary Vec loans, a list of name page handles,
and projections for Rust hooks. The clock adapter files are templates.
oracle/owners.py installs the lead's snapshot, timer and Image bridges
in a scratch copy. The compiled adapter has no Rust TimerUpdate vector
or retained Rust slot words. The non-owner library imports Image and
RunLink operations directly. The owner builds import the records and
use the session generator for executable bodies as specified in PLAN.md.

Rust still provides the evaluator, typed Step vectors, ActionError
Debug spelling, Scope read loan, session action dispatch, public context
traits and Turn and Names calls. These keep both files partial.

There are 1,017 production K lines excluding vendors, 1,216 Rust lines
in oracle/*.rs including the benchmark and probes, and 709 lines in
the five local Rust adapter templates. The 699 K test lines and all
harness and bridge code receive no port credit.
