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
| TimeContext, epoch_at_zero, utc_offset, locale, time_zone, Default, from_host_facts, PartialEq | CpTimeContext, cp_time_context, cp_context_open, cp_context_changed, cp_session_time_stage and cp_clocks_paged | K retains committed keys and independent field splits. Rust lends public strings and host facts. |
| LiveTimes, context, Default, Clone | CpLiveImage, CpLiveStore, cp_live_keep, cp_live_sizes, cp_live_lend | Clones share one handle to an immutable K bank with continuation pages for long keys. |
| LiveTimes::due, has_text | cp_live_deadline, cp_session_live_text | Query the published snapshot. |
| LiveTimes::stage | cp_clocks_layout, cp_live_times_write, cp_clocks_prune, cp_live_times_stage_context, cp_clocks_stage_stream, cp_session_present, cp_present_open, cp_present_issue and cp_present_reply | Clock candidate owns property changes, packed live node state, reservations, due times, ordered turn requests and cleanup. Core answers liveness and applies effects. |
| FIRE_LIMIT, row_interval, virtual_frame, beat_after | CP_CLOCKS_FIRE_LIMIT, cp_clocks_interval, cp_clocks_virtual_frame, cp_clocks_beat_after | Pure arithmetic. Frame multiplication precedes division. |
| TimerKey::{Str,Num,Bool}, from_value | cp_clocks_key | K validates values, normalizes zero and compares payloads. A staged key transfers with the update. |
| TimerSlot, armed, current_key, next_ms, frame_base, frame_k, rearmed_live | CpTimerWords, cp_timer_reset, cp_timer_adjust and cp_timer_read | Clock owns phase and key. Session retains lowered gate and key program handles. |
| TimerUpdate, init | CpTimerEdit, cp_clocks_batch, cp_clocks_requests, cp_clocks_init and cp_timer_boot_error | Lowering requests in declaration order. Install initial slots before boot gating. |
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
Use the full core-plan checkout so those modules are present.
For a K-only build run `python3 -B oracle/standalone.py`. It builds
the clock, live and timer libraries under `$CARGO_TARGET_DIR/clocks-k/abi`
and runs the shared K tests without consulting Exact3 Rust sources.

Oracle and adapter builds use a disposable Rust workspace. The stock
suites have a separate tree and Cargo target.
The full check writes evidence.json. It requires the same failing test
names and pass and ignore counts in both builds, complete test runs
and identical census output. Both cargo exits are recorded. Matching
an existing failure leaves rung 3 open.

The scratch harness appends tests to the original modules, collects
their vectors and compares them with oracle/vectors.tsv. Replay uses
three native test arms and Wasm32 in Node. The generated differential
covers text, string keys, arithmetic and mixed slot updates. A separate
optimized Rust driver extracts civil and english from the reference and
compares extreme calendar and relative dates with overflow checks and
debug assertions independently enabled and disabled.

The adapter probe must produce both the Rust answers and a trace of
successful generated K binding returns for each module. A second copy
of Rust LiveTimes in the probe binary must produce those same answers
and fail the call check. The harness checks all 18 entries individually, including the timer error helper.
Both skipping each entry and changing its K reply must change an
observation. A separate control calls K in the corresponding original
Rust entry, discards the result and runs the Rust body. Each control
must fail the same dependence check. For derived equality the call is
in a wrapper around the Rust operator. The integration step removes the probes and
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

Run `./check.sh mutations` when all three samples need regeneration.
Pass the changed file stems to resample a subset. Seed 41 selects up
to 40 faults per file with two workers. The first stage replays only
that module's fixed vectors. Only a passing fault runs the full K
replay with private guards. The native driver stops at the first
failed comparison. The manifest separates invalid range syntax and
independently reproduced stalls from test failures. See
mutation-survivors.tsv for equivalent changes.

Use `python3 -B oracle/seeds.py` for the targeted suite after its
inputs change. It checks each unmodified stage first. The main check
verifies the input hashes and counts of mutations.json and seeds.json.
The independent binding check in bindings/sample.json covers the K
entry points added for the shared context and effects. After a change
to those bindings run `python3 -B bindings/sample.py` with RUST_TREE
and CARGO_TARGET_DIR set. It samples only bindings/live.lsrk.
The lead graph takes the production order from join.txt. See NOTES.md for buffer layouts and completion codes.

## Scope of the adapter

The combined session is the persistent writer defined by PLAN.md.
The shared K owners retain the live image and both timer images.
The adapter supplies temporary Vec loans, one immutable bank handle
and projections for Rust hooks. The clock adapter files are templates.
oracle/owners.py installs the lead's snapshot, timer and Image bridges
in a scratch copy. The compiled adapter has no Rust TimerUpdate vector
or retained Rust slot words. The non-owner library imports the original
Image, RunLink, CpTimeContext and presentation modules. The boot error
provider is built with its private core-eval writer via evaluator().
The session installer replaces the timer template's entire map_err
block. The build asserts that the formatting placeholder is gone.
Only tag, number and borrowed text projections enter the binding. The owner builds import the records and
use the session generator for executable bodies as specified in PLAN.md.

Rust still provides the evaluator, linked Step vectors, Scope read loan,
action dispatch, public string storage, context Clone and Debug, host
overflow policy and typed Turn and Names calls. These keep both files
partial.

The production fragments contain 1,048 K lines excluding vendors.
The additional 27 K binding lines adapt the shared provider. The
scaffolding includes 1,489 Rust lines in oracle/*.rs, 743 lines
in five local Rust adapter templates, 807 K test lines and 1,350
Python lines under oracle/ and bindings/. The mutation shell script
has 18 lines and the Node runner has 11. No scaffold earns port credit.
