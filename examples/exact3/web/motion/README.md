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
The shared motion runtime computes paired gesture changes. The web
module projects that state into its slots and applies the returned
presentation and hold updates only while the matching serial is live.

wm_call uses a padded request of at least 17 u64 words. For timed calls the
first three are operation, node or serial, and time in binary64 bits. Text is a
separate UTF-8 loan. Supply a reply of at least two words. Return zero
asks the host to grow state and reply to the two requested word counts
and resubmit the same call. A return of 0xfffffffe requests b[0]
binary64 scratch elements for DSL relations. MOTION_NONE signals a
malformed envelope or an unrepresentable capacity. Other positive returns
publish that many words, including the status. Interpret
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

session.lsrk keeps a 128-word header, 736 words per node and 288
words per active program. K appends nodes and indexes them by unsigned ID
in a binary radix tree. Leaves and branches share the node headers.
A node with custom linear stops also has two 736-word pages for its
declarations and running curves until removal. These pages follow the
node rows. Programs and the live gesture arena occupy the suffix.
Removing a node can relocate a leaf, a branch and curve pages. K updates
their links, moves the suffix and reuses retired storage.
The header stores clocks and the serial cursor. K assigns serials
and checks exhaustion. The Rust test host serializes access across
instances with a mutex and returns the shared cursor to K on each call.
One Wasm instance has its own cursor. The native caller releases the
vectors at drop. Raw session storage is opaque to clients.

wm_abi adapts the browser argument order, casts, options and status
bits. Code 38 cancels at the arena clock. Codes 40 through 44 handle
text, numeric input, scratch, event count and constants. The C shim
exports the original signatures, returns pointer addresses, and executes K
storage requests. The shim lends six growable ranges for session, text,
frame output, replies, relation scratch and event output. The linker
reserves a 1 MiB stack for parser scratch.
K specifies slot, copy count and capacity. The host traps on allocation
failure. Growth uses whole Wasm pages and leaves old pages allocated
until teardown. The shim reserves 64 hit words and 10 metadata words.
An oversized transition read yields 0xfffffffffffffffe from wm_abi and
the C adapter traps, matching the Rust panic. A DSL read beyond the
text loan returns zero. Read a published range before the next write.
Reacquire JavaScript views after memory growth.

## Checks

Set LASER and LASER_LEAN_CHECK to the pinned tools, and K_PIN or
LASER_PIN to the full compiler commit. For the reference, use EXACT3_PIN,
RUSTUP_TOOLCHAIN (1.100.1) and RUST_TREE pointing at the pinned checkout.
The script accepts EXACT3_BASE as a fallback. Set CARGO_TARGET_DIR and
LASER_CACHE_DIR for reusable output and cache locations. If omitted, the
driver creates temporary output and a cache beneath it. The full check
needs the wasm32-unknown-unknown target, Python 3, Node, Bun, a native
toolchain and the Laser Wasm toolchain. Cargo runs offline and locked.
Release builds disable Cargo LTO for standalone rustc linkage. On
Darwin the native laser test arms use clang's system linker. The same
K source, sanitizer options and Wasm build run on both hosts.
The gate compares both vendored base directories with the published
snapshots. The nested index is checked against the latest snapshot.

- `./check.sh k` builds and verifies the committed K for both targets
  without consulting a Rust source tree. It writes k-only.json.
- `./check.sh` builds both targets, compares committed Rust results,
  runs the three-arm replay, checks generated inputs, exercises seeded
  faults and runs the integration tests. It writes evidence.json.
- `./check.sh bench` alternates optimized implementations of the
  six-sample pan release after warmup. It compares output bits on every
  pair and writes raw times, a Rust control and sizes to baseline.json.
  This mode and the full gate also compare shuffled insertions, second
  observations, lowering and reuse up to 16,000 nodes. scale.json records
  the timings and peak resident memory.

Cargo writes to CARGO_TARGET_DIR. Harness outputs go in its wm subdirectory.
The JSON files committed here are snapshots copied after successful runs.
The comparison accepts two numerical NaN results regardless of payload or
sign. Other results use bit equality, including signed zeros. Integer IDs,
lengths, tags and event order remain exact. The seed 0xa41f6aaf905f
drives one million comparisons each for node decoding, hit chains,
transitions and gesture DSL registration. Both Wasm text exports also
receive the original byte streams, including invalid UTF-8.

The numeric comparison uses the libm 0.2.16 dependency from the
locked build. It checks ten outputs and a 2,000-step rotation against
libm-linked Rust. The evidence records platform differences separately.
The gate rebuilds the twelve edits in oracle/audit.tsv individually.
For example, after a full run, set TMPDIR to the wm directory and run
`python3 -B oracle/native_replay.py --browser A1` to check the hold
clock guard. See AUDIT-RESPONSE.md for the other witnesses.

The Rust package has no Cargo dependents. The dependent here is
web/src/motion-runtime.js with web/tests/motion-gesture-e2e.test.mjs.
Its prebuilt path points only at the K Wasm module. The gate separately
disables each of the session, codec and Wasm adapters and requires the
corresponding tests to fail. The native control intercepts the
generated bindings. Each public Motion method must complete the expected
operation inside K. A scratch build replacing both pan methods with their
original Rust bodies must fail that check. Each codec function is also disabled individually.
A scratch build using the original Rust codec must still pass with
all K codec bindings disabled.

## Additional mutation audit

After running ./check.sh with CARGO_TARGET_DIR set, use the commands
below. Each builds the K in the working copy that kmutate supplies. A surviving mutation gives
kmutate a nonzero exit code. See mutation-survivors.tsv and the raw
outcomes in oracle/kmutate/. The codec uses three-arm replay. The native
session uses a development archive with both traces. The browser test joins
the ABI in the copy, forwards its requests to the K module from
./check.sh and reads
the real answers back across separate Wasm memories.

```sh
export TMPDIR="$CARGO_TARGET_DIR/wm"
kmutate codec.lsrk --root . --run 'python3 -B oracle/codec_replay.py' --jobs 2 --max 40 --out "$TMPDIR/codec.tsv"
kmutate lib.lsrk --root . --run 'python3 -B oracle/native_replay.py --browser' --jobs 2 --max 40 --out "$TMPDIR/lib.tsv"
kmutate abi.lsrk --root . --run 'python3 -B oracle/abi_bridge.py' --jobs 2 --max 40 --out "$TMPDIR/abi.tsv"
```

For the eleven supporting modules the additional audit uses six faults
per file and a native archive containing both traces. Each module also
runs as part of the complete joined session.

```sh
for f in contacts diagnostics engine gesture holds programs recognizers relations session spring transitions
do
  kmutate "$f.lsrk" --root . --run 'python3 -B oracle/native_replay.py --browser' --jobs 2 --max 6 --out "$TMPDIR/$f.tsv"
done
```

## Size accounting

There are 1,928 local K lines including the web-facing motion runtime.
The vendored K files contain another 16,678 lines before the join
selects reachable declarations. Rust coverage is counted separately.

| Excluded scaffolding | Lines |
|---|---:|
| Rust harvest, comparisons, additional cases and benchmark in oracle | 1,863 |
| K replay and private checks in oracle | 527 |
| JavaScript Wasm comparison and packing | 515 |
| Python build, joining and verification | 845 |
| check.sh | 23 |
| Rust test adapter including shared event projection | 698 |
| C Wasm ABI shim | 78 |

Counts exclude vectors, mutation tables and compiler-generated bindings.
The adapter links exact-motion for Rust test types and constructors.
Only the reference harness links the exact-web-motion crate. Native
integration links the K archive, and the browser integration loads the
K Wasm module.
