# Stable K imports for 3D

Stage the files from [shared](shared/) by basename as sibling modules.
Import each record from the file that declares it. Keep the existing
[types.lsrk](types.lsrk) unchanged. A different layout requires a new
record name. The [shared checks](shared/check.sh) compile callers
against these imports separately from the combined native library.

## Model work

Import G3ModelWork, g3_model_work_new, g3_model_work_note and
g3_model_work_publish from [model_work.lsrk](shared/model_work.lsrk).

| Item | Contract |
|---|---|
| G3ModelWork | Two u64 fields, batches followed by visits. Keep one row per catalogue and one private row per pass. |
| g3_model_work_new() | Returns a zero row for a new catalogue or pass. A moving catalogue starts fresh. |
| g3_model_work_note(edit delta, event, count) | Requires event at most 1. Event 0 adds submitted batches, including a stand-in run. Event 1 adds visited owners. Count is u64. |
| g3_model_work_publish(edit work, delta, development) | Adds both counters only in a development build. The pass row remains unchanged. Both additions precede writes. |

The host can retain the generated value in a cell. K chooses the field,
accumulates the pass and decides whether to publish it. A failed pass
drops its private delta. Invalid event tags fail before any write.
See [the caller](shared/model_work_tests.lsrk) and [the Wasm boundary
check](shared/model_work.mjs).

## Animation work

Import G3AnimationWork from [types.lsrk](types.lsrk), and G3MotionBook,
g3_motion_new, g3_motion_clear, g3_motion_note and g3_motion_retained
from [animation_work.lsrk](shared/animation_work.lsrk). The nested
readout keeps its ten original u64 counters in the same order. Two
u32 fields, hosts and moving, follow it. One palette session owns
the record. Socket callbacks borrow it only during a call.

| Item | Contract |
|---|---|
| g3_motion_new() | Returns an empty session row. |
| g3_motion_clear(edit book, fresh) | Clears all counters. Only a fresh session discards the retained sizes. |
| g3_motion_note(edit book, event, first, second) | Requires event at most 5. Adds the two u64 deltas to the selected fields. Events 0 and 1 are pose and upload, 2 and 3 are candidates and visits, 4 is resolution and composition and 5 is writes. Single counters use first. |
| g3_motion_retained(edit book, hosts, moving, pending) | Publishes the current two sizes and replaces the queue gauge. |

The [K caller](shared/animation_work_tests.lsrk) tests the reset and
replacement rules. The [Wasm caller](shared/animation_work.mjs)
checks that out-of-range events leave the row and return slot intact.

## Active playback

Import G3Progress from [types.lsrk](types.lsrk) and G3PlayingSlots,
g3_playing_new, g3_playing_publish, g3_playing_find and
g3_animation_lower from [playing_slots.lsrk](shared/playing_slots.lsrk).
The header holds three u32 fields, active, scopes and words. Slot
IDs occupy a sorted u64 prefix. The other buffer holds scope and
count pairs, two words per distinct scope.

| Item | Contract |
|---|---|
| g3_playing_new() | Creates an empty index. |
| g3_playing_publish(edit state, next, capacity, words) | Publishes the lengths from a successful g3_animation_active update. Checks the full u64 counts against both loans. Any failed or oversized result leaves the header unchanged. |
| g3_playing_find(state, rows, slot) | Requires at least state.active rows. Searches the active prefix only. |
| g3_animation_lower(rows, n, stride, key) | Requires a positive stride. Returns the first index whose key is at least the target, n at the end or u32 maximum for a short loan. |

The animation owner changes the two sorted prefixes. Socket callers
borrow those rows and the published header only while reading. The
[example caller](shared/playing_slots_tests.lsrk) exercises stale
suffixes and short loans. The [Wasm test](shared/playing_slots.mjs)
also calls the raw exports with invalid lengths and stride.
