# exact-web-motion

Experimental numeric web interface at Exact3 fa6a2bcc. Shipping Rust stays in
place. K owns the Motion session, browser ABI and codec. See coverage.csv
for file status and research.md for the dependency snapshot, experiments
and limitations.

## Interface and ownership

The K dispatcher wm_call takes one request, mutable session storage and a
private reply buffer. Names below are operations with the wm_ prefix omitted.
The caller lends storage to one session. K lays out the tables, allocates and
retires slots, checks input, chooses the next state and publishes reply lengths.
No input view survives return. On a space request the host supplies the requested
storage and retries. Discard unpublished work on trap. The wasm adapter holds
addresses and executes the memory requests. The Rust test adapter translates
types and presents the original signatures.

| Rust public items | K operation or value and owner |
|---|---|
| TARGETS | property order in observe and lower, Translate through Opacity |
| Motion, Motion::new, Default::default | init, one lowered engine and gesture runtime per session |
| transitions | transitions, K replaces the row and tracks newly enabled translate |
| observe, observe_with_cause | observe, K advances time and consumes the velocity opportunity once |
| height, retire_height, remove | height, unheight, remove, K retires holds and playback with the slot |
| set_visible, is_visible, set_still, is_still | visibility by node and session stillness in K |
| register_gesture_program, register_gesture_dsl | register, dsl, K owns program IDs, declarations and validation |
| remove_gesture_program, gesture_cancel_node | unregister, detach, runtime cancels holds and publishes ordered events |
| gesture_touch_action | action, intersection of runtime programs |
| gesture_pointer, gesture_advance, gesture_next_deadline | pointer, advance, deadline, runtime owns contacts and timers, web owner invalidates playback |
| begin, update, begin_pair, update_pair | begin, update, pair_begin, pair_update, K checks the live serials before writes |
| track, measured, end, live, held | track, measured, end, held, K stores fits and retires only accepted releases |
| settle_time, lower | settle, lower, K owns ordered frame output, played descriptors and cancellation |
| pan_sample, pan_release | pan_sample, pan_release, one consuming contact per session |
| codec, MAX_F64_IN, MAX_SAFE_JS_INT | codec.lsrk, WM_MAX_F64_IN, WM_MAX_SAFE_JS_INT |
| TAG_LIFECYCLE, TAG_PRESENT, TAG_HAPTIC, TAG_COMMIT | K event tags 1 through 4 |
| STATUS_ACCEPTED, STATUS_HAS_EVENTS, STATUS_RELEASED | K status bits 1, 2 and 4 |
| node_from_f64, decode_hit_chain | node_from_f64, decode_hit_chain, K checks every ID before publication |
| property_from_u32, property_to_f64, commit_direction_from_u32, pointer_phase_from_u32 | property, property_code, direction, phase, K maps wire codes to motion ordinals |
| event_kind_to_f64, haptic_kind_to_f64, touch_action_to_u32 | event_kind, haptic_kind, touch_action, K emits wire codes |
| encode_program_events, status_bitmask | encode, status, K owns framing, lengths and release detection |
| m_in, m_out, m_scratch, m_in_f64, m_gp_events, m_gp_events_out | ABI buffers, K requests text and spring storage and sets lengths and scratch values, the shim lends disjoint ranges |
| m_transitions, m_observe, m_observe_cause, m_set_visible, m_set_still, m_height, m_unheight, m_remove | ABI dispatch to corresponding Motion operations |
| m_begin, m_pair_begin, m_pair_update, m_update, m_end, m_measured, m_track, m_held | ABI hold dispatch with K scratch publication and release mode |
| m_lower, m_settle, m_gesture, m_pan_sample, m_pan_release | ABI lower, settle, thresholds and consuming pan |
| m_gp_register_dsl, m_gp_register_swipe, m_gp_register_detents, m_gp_register_photo_transform, m_gp_register_photo_drag | ABI register and dsl with K validation and first ID projection |
| m_gp_cancel_pointer, m_gp_remove, m_gp_touch_action, m_gp_pointer, m_gp_advance, m_gp_next_deadline, m_gp_cancel_node | ABI gesture dispatch, K owns event replacement, refusal and status |

## Calling the K implementation

Run python3 -B oracle/join.py to emit the module from committed sources.
The join reads no Rust files. It puts the shared motion types and the
reachable numeric, color, libm, engine, parser, program and arena functions
before the web functions. The module builds on native64 and wasm32.

wm_call uses a padded request of at least 17 u64 words. For timed calls the
first three are operation, node or serial, and time in binary64 bits. Text is a
separate UTF-8 loan. Supply a reply of at least two words. Return zero
asks the host to grow state and reply to the two requested word counts
and resubmit the same call. A positive return publishes that many words,
including the status. MOTION_NONE signals a malformed envelope. Interpret
the status within the operation family. For engine calls 0 means absent,
1 success and 2 through 5 mean clock reversal, nonfinite value, bad shape
and serial exhaustion. Gesture calls carry tagged errors with the static
diagnostic bytes or structured details. Registration accepts the compact
browser constructors or a 160-word typed program with its original counts.
See oracle/adapter/program.rs and programs.lsrk for the matching layouts.

| Code | wm_call operation |
|---|---|
| 0 through 5 | init, transitions, observe with cause, height, retire height, remove |
| 6 through 9 | set and read visibility, set and read stillness |
| 10 through 17 | begin, begin pair, update pair, update, track, measured, end, held |
| 18 through 21 | lower, settle, pan sample, pan release |
| 22 and 23 | value and spring descriptor for private test queries |
| 30 through 37 | typed registration, DSL, touch action, pointer, advance, deadline, unregister, detach |

session.lsrk keeps a 128-word header, 2,016 words per sorted node and 288
words per active program. The shared motion arena follows these rows.
Its live extent travels with it when K inserts or removes a row.
K uses binary search and reuses retired program storage.
The header stores clocks and the serial cursor. K assigns serials
and checks exhaustion. The Rust test host serializes access across
instances with a mutex and returns the shared cursor to K on each call.
One Wasm instance has its own cursor. The native caller releases the
vectors at drop. Raw session storage is opaque to clients.

wm_abi adapts the browser argument order, casts, options and status
bits. Code 38 cancels at the arena clock. Codes 40 through 44 handle
text, numeric input, scratch, event count and constants. The C shim
exports the original signatures, returns pointer addresses, and executes K
storage requests. The shim lends four growable ranges for session, text,
frame output and replies. The linker reserves a 1 MiB stack for parser
scratch.
K specifies slot, copy count and capacity. The host traps on allocation
failure. Growth uses whole Wasm pages and leaves old pages allocated
until teardown. The shim also reserves 64 hit words, 9,216 event words
and 10 metadata words. Read a published range before the next write.
Reacquire JavaScript views after memory growth.

## Checks

Set LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR and RUST_TREE
to the compiler, checker, caches and Exact3 source. Run ./check.sh from
this directory after loading the lane environment.
Run ./check.sh bench for the six-sample pan release from tests.rs. It
alternates optimized implementations after warmup, compares output bits on
every pair and retains raw samples, a Rust control and memory measurements.

The script selects the Rust tree's active toolchain and uses Cargo offline
with the lockfile. It needs the wasm32-unknown-unknown target, Python 3,
Node, Bun, a native toolchain and the Laser Wasm toolchain. Build outputs
go under CARGO_TARGET_DIR/wm. The full run rebuilds the two targets,
checks Lean, compares committed Rust results, runs the three-arm replay,
builds the seeded edits and runs the integration tests. See evidence.json
for commands. The Rust package has no Cargo dependents. The dependent here
is web/src/motion-runtime.js with web/tests/motion-gesture-e2e.test.mjs.
Its prebuilt path points only at the K Wasm module.

## Additional mutation audit

Run the following after ./check.sh. Each command builds the K files
from the working copy that kmutate supplies. A surviving mutation gives
kmutate a nonzero exit code. See mutation-survivors.tsv and the raw
outcomes in oracle/kmutate/. The codec uses three-arm replay. The native
session uses a release archive. The browser test joins the ABI in the
copy, forwards its requests to the K module from ./check.sh and reads
the real answers back across separate Wasm memories.

```sh
export TMPDIR="$CARGO_TARGET_DIR/wm"
kmutate codec.lsrk --root . --run '. "$LANE_ROOT/lane-env.sh" && python3 -B oracle/codec_replay.py' --jobs 2 --out "$TMPDIR/codec.tsv"
kmutate lib.lsrk --root . --run '. "$LANE_ROOT/lane-env.sh" && python3 -B oracle/native_replay.py' --jobs 2 --out "$TMPDIR/lib.tsv"
kmutate abi.lsrk --root . --run '. "$LANE_ROOT/lane-env.sh" && python3 -B oracle/abi_bridge.py' --jobs 2 --out "$TMPDIR/abi.tsv"
```

For the eleven supporting modules the additional audit uses two faults
per file and a native archive containing both traces. Each module also
runs as part of the complete joined session.

```sh
for f in contacts diagnostics engine gesture holds programs recognizers relations session spring transitions
do
  kmutate "$f.lsrk" --root . --run '. "$LANE_ROOT/lane-env.sh" && python3 -B oracle/native_replay.py --browser' --jobs 1 --max 2 --out "$TMPDIR/$f.tsv"
done
```

## Size accounting

There are 1,753 local K lines including the web-facing motion runtime.
The vendored K files contain another 14,935 lines before the join
selects reachable declarations. Rust coverage is counted separately.

| Excluded scaffolding | Lines |
|---|---:|
| Rust harvest, comparisons, additional cases and benchmark in oracle | 787 |
| K replay and private checks in oracle | 260 |
| JavaScript Wasm comparison and packing | 393 |
| Python build, joining and verification | 492 |
| check.sh | 9 |
| Rust test adapter including shared event projection | 682 |
| C Wasm ABI shim | 76 |

Counts exclude vectors, mutation tables and compiler-generated bindings.
The adapter links exact-motion for Rust test types and constructors.
Only the reference harness links the exact-web-motion crate. Native
integration links the K archive, and the browser integration loads the
K Wasm module.
