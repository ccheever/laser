# Joining exact-motion

The lead owns this contract, [types.lsrk](types.lsrk), README, the build, coverage and evidence. Version 1 of the type file is frozen before bodies. A declaration alone earns no file credit. Other writers own only their group sources, oracle inputs, mutations and adapter fragments. The lead integrates group contributions and updates shared files. Each group is one writer, even where its methods edit another group’s owner.

## Representation

Use [join](join) for the exact order. Read the vendored sources once, then types.lsrk, the shared modules, wasm_runtime.lsrk and engine/engine_index.lsrk before the groups in numeric order. Apply the shared record build below. Use tabs and a newline between files. The lead maintains the explicit file list in the checker. Use motion_ for functions, MOTION_ for constants and Motion for types. A group uses its source path with slashes changed to underscores and the suffix .lsrk. Keep nested mod files distinct. The Rust module path disambiguates free functions, and the type name disambiguates methods. [README](README.md) specifies the public names. Read the type file once even when several groups provide methods on the same record. No writer needs another writer’s source to construct a test input.

* Records contain scalars, inline copies or owner-local references. MotionSpan counts rows, or UTF-8 bytes for a string. Check first against length before subtracting. A u32 field annotated with a collection names a table in that owner. Option references use MOTION_NONE for absence. A scalar enum field is its zero-based ordinal. A sum with payload uses a checked tag plus the corresponding Motion…VariantData row in a parallel arena. No alias survives the owner. Engine link mode replaces the function table. The lowered word is a bit mask. The four doubles of MotionValue retain the separate Oklab flag. MotionCurve is the call form of Easing with its Rust ordinal and borrowed pairs.
* Pass immutable input slices and exclusive output slices for one call. Validate UTF-8 before accepting text. Use u32 item indices, u64 byte charges, node IDs and serials. No retained foreign references. Reject unrepresentable lengths before conversion. Callers can hold a copy of a returned value. Row references are private to one live snapshot. A checked constructor or lookup must establish bounds and identity before use.
* For variable output, preflight capacity and reserve unpublished rows. MotionProgress reports status, consumed input, published count, remaining capacity and byte charge. Success publishes only the indicated prefix. On refusal roll back uncommitted rows and return the last committed cursor and actual remaining credit. Retry from that cursor. Cancel releases staged work once. Discard the whole unpublished operation on trap, with charge unknown. The same rules apply to frame drains and event queues. Preserve validation error order. Use domain error ordinals plus one for Result errors with zero for success, separate from transport status.

## Shared record build

The [join](join) manifest fixes the input order. Both `./check.sh build`
and the [full check](oracle/check.py) use [one assembler](oracle/library.py).
The build command runs only the two release builds with Lean. It requires
a native64 archive containing the complete module graph and a wasm32
module from the same sources. The full check also generates Rust bindings
and runs the tests.
[The splitter](oracle/schemas.py) publishes the 188 frozen records from
types.lsrk as schema.lsrk. The 58 sums stay in the entry module.
Motion imports the 34 referenced records including nested types. Each
[shared implementation](EXPORTS.md) is a separate sibling. Both the
library and the replay import its records and functions directly.
No defining declaration occurs twice in a module graph.

The check records the concatenated input digest and the separate module
digests. It probes every frozen declaration on both targets and tests
record round trips through a provider and consumer. Focused mutation
controls use the original declarations and reached implementations inline.
Sibling storage tests also run in the linked replay.

The root check validates [GROUPS.tsv](GROUPS.tsv), runs each landed group’s check in its own directory in table order, then checks the full library and dependent. Every group has a [separate ledger](README.md#group-ledgers). The shared check verifies the Rust path inventory against the reference tree, the group allocation, source sizes, K inputs and test ownership. The root ledger has no file rows. Group requests and decisions are tracked in [LEAD-NOTES.md](LEAD-NOTES.md).

### Standalone consumers

The contract parsers are independent imports. Keep the [published
files](EXPORTS.md) out of the main join so each graph has one copy of
the parser. Run `python3 -B oracle/publish_parser.py --write` to
republish the reachable K declarations after a source change. Check any
change to a published name or layout before committing. A different
layout requires a new name.

## State and lifetime

| K owner | Reserve, publish and release |
|---|---|
| MotionVelocityTracker | Owns 16 inline time, x, y samples. Reject invalid samples before editing, replace ties and evict the oldest at capacity. Publish the next value to its caller. Reset invalidates all slots. Dropping the value releases the ring. |
| Parser and lowering call | Own temporary number, stop, frame, command, text and diagnostic arenas. Publish a validated immutable span to the declaration owner, or a copied error. Free scratch on return. Never expose a partly formatted token. |
| Declaration holder | Own copied strings, keyframe rules, light/dark values, path commands, transitions and programs. Resolve names in source order. Engine or runtime takes its own snapshot before the caller drops the declaration. Release replaced or removed snapshots after retiring their final plays. |
| MotionEngine | Owns observed bits, sparse slots, targets, live curves, clock origins, timelines, visibility, paths, ordered pending, running, played and dirty keys, holds and trackers. Only the engine advances the clock and publishes a frame. Group methods edit this same state exclusively. Removal retires all indices and invalidates tokens. Drop the tables on teardown. |
| Process serial issuer | K checks exhaustion and computes an atomic reservation request. A host atomic compare/exchange must preserve cross-engine uniqueness. On conflict retry the reservation, on failure publish neither hold. Release and cancellation invalidate the live owner without reusing serials. |
| MotionGestureArena | Owns generations, contacts, recognizers, dependency edges, timers and their histories. Publish ordered events after arbitration. Prune retired contacts, cancel on detach or disable and drop remaining state at teardown. |
| MotionReorderSession | Owns list order, slots, keys, viewport snapshots, armed or active drag, displacement and timeout. Publish a lifted visual or a drop only after validation. Cancel, settle or removal clears displaced rows and releases snapshots. |
| MotionGestureRuntime | Owns the arena and reorder session, program indices, haptic state and active token copies. Requests engine changes through its API. Drain lifecycle, presentation, haptic and commit events in order. On interruption end surviving holds and release all child owners. |

## Writer order and interfaces

[GROUPS.tsv](GROUPS.tsv) fixes ownership of every Rust path for the launcher. The groups are listed in build order. All were completed by the lead before publication. Each group now owns its K implementations and its coverage, check and evidence files in its named directory. The lead maintains shared types, the wasm runtime, the common oracle and adapter, this plan and the combined build. The original source order is preserved across the directories.

The dependency column names earlier groups that supply operations or integration targets. The foundation uses vendored num, color and base 007. Engine dispatch to later methods is bound at final integration. Each test stays with its original source assignment, including cases that exercise later operations. Paths here are relative to motion/. Each group has one writer.

| Group | Needs | Rust lines | Rust sources and test inputs | Interface |
|---|---|---:|---|---|
| 01 foundation | - | 1,638 | `src/velocity.rs`, `tests/it/engine.rs`, `src/word.rs`, `src/easing.rs`, `tests/it/easing.rs`, `src/math.rs` | MotionVelocityTracker by value. new/reset return empty state, push takes time and MotionValue and returns the new ring, estimate takes now and returns MotionValue. UTF-8 Slice[u8] to MotionNumber, keyword table index or byte prefix length. No suffix match returns MOTION_NONE. MotionCurve + interleaved Slice[f64] stops to validation code or f64 progress with before flag. CSS writer uses edit Slice[u8]. Binary64 exp, expm1, sin, cos, ln and sqrt with the 0.2.16 reduction and rounding sequence. |
| 02 springs | foundation | 1,677 | `src/spring.rs`, `src/uikit.rs`, `tests/it/spring.rs`, `tests/it/uikit.rs` | MotionSpringConfig + initial displacement, speed, t to MotionSpringSample. First rest scan to duration, then ordered MotionKeyframe rows. UIKit resolves MotionResolved or MotionUikitError. |
| 03 paint | foundation | 1,571 | `src/property.rs`, `src/color.rs`, `src/color/css.rs`, `tests/it/paint.rs`, `src/path.rs`, `tests/it/path.rs` | MotionProperty ordinal and MotionValue for classification, mixing, axis tags and shape. CSS parser to MotionParsed tag plus payload and owned bytes. MotionSpan of MotionPathCommand rows to checked matching, interpolation into fresh rows and absolute UTF-8 path text. |
| 04 transitions | foundation, springs, paint | 1,272 | `src/transition.rs`, `src/parse.rs`, `tests/bounded_motion_1209.rs` | UTF-8 to MotionTransitions or MotionParseError. start/interrupt consume prior MotionRunning and a change. sample returns MotionRunningSample. |
| 05 animation | foundation, paint, transitions | 2,972 | `src/animation.rs`, `src/animation/parse.rs`, `src/animation/schedule.rs`, `src/animation/tests.rs`, `tests/it/animation.rs` | MotionSlots classifies one word. parse/resolve freezes MotionKeyframes in rule order. sample takes clock, direction and underlying values. next_change returns an optional time. |
| 06 engine | foundation, paint, transitions, animation | 2,333 | `src/engine.rs`, `src/engine/slots.rs`, `src/engine/links.rs`, `tests/it/height.rs`, `tests/it/culling_and_cause.rs`, `tests/it/presence.rs` | MotionEngine owns node/property slots and ordered indices. observe, advance, set_visible and drain change one engine. Link mode selects full or settle. Other engine files supply methods on this owner. |
| 07 playback | foundation, paint, transitions, animation, engine | 3,119 | `src/engine/animate.rs`, `src/engine/clock.rs`, `src/engine/first_frame.rs`, `src/engine/timeline.rs`, `src/engine/schedule.rs`, `tests/it/clock.rs`, `tests/it/first_frame.rs`, `tests/it/schedule.rs`, `tests/it/cadence.rs`, `src/engine/path.rs`, `src/engine/played.rs`, `tests/it/descriptor.rs`, `tests/it/played.rs` | Edit the engine playback tables via MotionAnimationPlay and MotionNamedTimeline. Join clocks before publishing pending starts, schedule against shown time. MotionPathTrack snapshots and MotionTransitionEnds produce MotionPlayedCurve data and SpringFrames, returned in engine-owned order. |
| 08 holds | foundation, paint, transitions, animation, engine, playback | 1,880 | `src/engine/hold.rs`, `tests/it/hold.rs`, `tests/it/transform_hold.rs` | Preflight both slots before MotionSerialRequest. Accept a process-wide reservation, then publish MotionHoldStart or MotionTransformHold. Update, release, cancel and stale-token tests share the same serial check. |
| 09 programs | foundation, springs, paint, transitions | 4,505 | `src/gesture/mod.rs`, `src/gesture/types.rs`, `src/gesture/program.rs`, `src/gesture/commit.rs`, `src/gesture/dsl.rs`, `tests/it/gesture/commit.rs`, `tests/it/gesture/dsl.rs`, `tests/it/gesture/program.rs` | MotionGestureSpec, MotionGestureProgram and MotionRelation validated by value and span. Map bounds, resolve releases, decode the DSL, publish MotionGestureCommit or a bounded payload refusal. |
| 10 arena | foundation, paint, playback, programs | 3,812 | `src/gesture/arena/mod.rs`, `src/gesture/arena/step.rs`, `src/gesture/script.rs`, `tests/it/gesture/mod.rs` | MotionGestureArena takes MotionPointerSample + hit-chain, advances deadlines and emits MotionGestureEvent rows. Replay MotionScriptAction against this same owner. |
| 11 reorder | foundation, holds, programs, arena | 3,645 | `src/gesture/reorder/mod.rs`, `src/gesture/reorder/helpers.rs`, `src/gesture/reorder/a11y.rs`, `tests/it/gesture/reorder.rs`, `tests/it/gesture/reorder/clipping.rs` | MotionReorderSession takes list, handle and viewport snapshots. Emit MotionLiftedVisual, MotionAutoScrollHint, actions and commit rows. Measure by ordered request/reply. |
| 12 runtime | foundation, springs, paint, transitions, animation, engine, playback, holds, programs, arena, reorder | 1,588 | `src/gesture/runtime.rs`, `src/lib.rs`, `tests/it/main.rs` | MotionGestureRuntime consumes arena events, pairs hold tokens, applies companion updates and publishes ordered MotionGestureProgramEvent rows. Re-export existing functions and aliases once. Join the whole crate, verify the Rust facade and run the unmodified motion and web/motion suites. |

## Acceptance

Merge only one definition per shared name. Verify the joined source with Lean and replay unmodified Rust answers under optimized native code, forced sanitizer checks and Pilot. Run each seeded source mutation and check a real mismatch. The scratch adapter must replace bodies and preserve original tests, including private tests. Count a test file only when every case has run against its K behavior. Run wasm32 for the portable interface. The first slice joined velocity and words. Both are now in foundation.

Before measuring, use the seven-sample 60 Hz drag in tests/it/engine.rs as the primary workload. Compare release builds of the public tracker including creation, updates, estimate and drop. Warm up, alternate order, include a duplicate Rust control, report raw ns and check output bits for every pair. Record object sizes and process memory separately. Treat the paired median and middle half as descriptive only. No shipping decision follows from a shared-machine baseline.
