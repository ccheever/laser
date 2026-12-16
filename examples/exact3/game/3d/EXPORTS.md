# Stable K imports for 3D

Stage the files from [shared](shared/) by basename as sibling modules.
Import each record from the file that declares it. Keep the existing
[types.lsrk](types.lsrk) unchanged. A different layout requires a new
record name. The [shared checks](shared/check.sh) compile callers
against these imports separately from the combined native library.

## Imports by group

[shared/types.lsrk](shared/types.lsrk) holds the frozen schema.
It has 91 records and 502 fields. The original root path links to it.
Keep the file beside the three modules when staging a caller.
The [direct import receipt](shared/handoff.json) covers all three
sibling clients on native and Wasm. The schema is defined only once.

The middle column lists the original records named directly by each
group's production K. The last column includes the modules its adapter
uses. The [seam ledger](SEAMS.tsv) lists the affected Rust rows in
descending order of waiting lines.

| Group | From types.lsrk | Additional imports |
|---|---|---|
| values | G3Progress, G3Material, G3Override, G3Solid, G3Sun, G3Fill, G3Fog, G3Environment, G3Shadows | — |
| geometry | G3Progress, G3Request, G3Bounds, G3Vertex, G3Shape, G3HeightfieldError | — |
| clusters | G3Lamp, G3Spot, G3LampRow, G3ClusterBounds, G3ClusterWork, G3ClusterFault | — |
| sky | G3Request, G3CloudShadow, G3Lighting, G3BouncePatch, G3DiffuseBounce, G3EnvironmentMap | — |
| effects | G3Span, G3Progress, G3Request, G3SurfacePattern, G3SurfaceEffect, G3GrowTrack, G3Atmosphere, G3Glow, G3ParticleShape, G3ParticleBlend, G3SpawnShape, G3Emitter3D, G3Particles3D | — |
| sun | G3Shadows | — |
| visibility | G3Progress, G3Request, G3ShapeOrder | — |
| atlas | G3Request, G3LocalShadows, G3LocalShadowWork, G3LocalShadowFault | — |
| models | G3Progress, G3Request, G3Override, G3GrowTrack, G3ModelFx, G3ModelLook, G3ModelArrival | [model_work](shared/model_work.lsrk) |
| maps | G3Progress, G3Request | [model_work](shared/model_work.lsrk) |
| animation | G3Progress, G3ClockPair, G3Upload | [model_work](shared/model_work.lsrk), [animation_work](shared/animation_work.lsrk), [playing_slots](shared/playing_slots.lsrk) |
| sockets | G3Progress, G3AtJoint | [animation_work](shared/animation_work.lsrk), [playing_slots](shared/playing_slots.lsrk) |
| producer | G3Progress, G3Request, G3Material, G3Sun, G3Fill, G3Environment, G3Shadows | [model_work](shared/model_work.lsrk) |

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
