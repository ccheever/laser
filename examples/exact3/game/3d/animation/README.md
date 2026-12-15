# Animation ownership

The lead reserved the sixteen paths in [coverage.csv](coverage.csv).
The ledger records the strongest evidence for each path. The shared records live in [types.lsrk](../types.lsrk).

| Rust surface | K entry and lifetime |
|---|---|
| Animate and From<&FrameClips> | G3Animate names an immutable playback row retained until its last owner and both clock references have gone. |
| ClockPair | g3_clock_pair_new, set and turn replace a G3ClockPair value. States, active, moving, at and phase_key query the bracketing rows. A repeated tick preserves the earlier endpoint. |
| AnimationState and Solids::animated_models | g3_animation_build reserves an animation session, catalogue, owner slots, pose rows, per-view staging and weight storage before attaching the animated producer. Last release retires the generation. |
| AnimationState::assets, node | G3AnimationState.assets names the retained model handle. The adapter lends the typed reference. g3_animation_node resolves an owner, samples if needed and returns one matrix without scheduling a device upload. |
| AnimationWork, work, clear_work and socket_retained | g3_animation_work computes the pose and upload deltas. g3_motion_note accumulates them in G3MotionBook. g3_motion_retained publishes the live sizes. g3_motion_clear clears counters without losing those sizes. |
| Motion and animated sync | g3_animation_sync assigns slots and clip indices, records refusals and updates playing and dirty lists. g3_animation_frame evaluates each sample key once, then stages world and skinning rows. |
| Palette bytes and upload | g3_palette_encode writes twelve little-endian f32 words per complete matrix. g3_palette_stage merges adjacent writes and returns ranges into retained staging. Only the renderer consumes those bytes. |
| Animated drawing | g3_animation_pipeline selects the pipeline. g3_animation_bind prepares joint weights, g3_model_draw issues part commands and g3_animation_report projects the result. Socket owners share node samples but own their own attachment state. |
| lit3d_frames, animation_cpu, palette_stage | g3_model_frames uses the GPU wire provider. g3_animation_cpu and g3_palette_work return workload counts. The animated scene and palette workload consume the same state transitions and buffers as native tests. |

## Sampling and staging

The immutable record owns its checked section table. Once the asset
provider accepts it, `g3_animation_open` checks the row budget before
publication. `g3_animation_pose` takes up to three triples of clip index,
16.16 position and weight bits. It borrows the matching directories and
key pool for `gci_sample`, then uses `ga_compose` to write the parent
chain and inverse bind products. Empty clocks select the rest pose.
The adapter lends scratch storage and copies only successful results
into typed matrix rows. View ownership, dirty rows and packed ranges
are separate from the contents of a model.

The pose fixtures use the original arm and crowd. The mix fixture runs
the original three-clip builder against the arm. Every matrix word in all
16 poses is compared, including repeated and clamped times. Failure
checks also exercise a rigid bake, a truncated header, insufficient row
and section capacity, mismatched scratch extents, bad spans, a nonfinite
weight and an index with a nonzero upper word.

## Pairing, cache and materials

The checked span table gives K the clip directory, binding rows and raw
weights. Pairing returns a distinct motion, ID or length refusal for
each clock endpoint. The evaluator selects a usable endpoint, resolves
its phase key and requests a cache hit, restoration or composition.
`g3_animation_bind` checks all source and target ranges, copies weights,
compacts rigid nodes in ascending order and publishes the stride.
`g3_animation_material` writes only the four words at offset 64.
The source of the five binding vectors is the original Rust loop and
material method applied to the test suite's altered rigs.

## Draw paths

The shader expander reads the model vertex body, adds the deformation
input and emits the two facing variants for each installed fragment.
It uses the vendored data replacement and base search routines. A short
destination returns u32 maximum. The adapter publishes only a completed
result. Rust and K matched across all 17,529 output bytes from the
13,397-byte model shader with the 1,571-byte deformation block.

Projection reads the selected part and weights from the retained bake,
evaluates its rigid row or four weighted joint rows, and projects through
the render-core view. A part behind the camera and an absent part are
different outcomes. The observer uses the original projection loop and
four geometry variants under three cameras.

## Retained rows

`g3_animation_seek` asks for one owner row at a time. It compares
the optional view, owner kind, entity index and generation or instance
namespace and bytes. Slot selection uses a retained free stack. When
all slots are occupied, K returns the model's rest row and queues a
retry in key order. Playback inserts, replacements, removal and global
or per-view deadlines all use the same key ordering.

The [active index](../shared/playing_slots.lsrk) publishes the lengths of
the active list and deadline buffers together. The adapter lends a
spare slot and a spare pair. g3_animation_active writes the edits and
g3_playing_publish validates the resulting counts. Socket callbacks
query membership with g3_playing_find. A read cannot see stale rows
past the published prefix. Adding a new scope
checks both capacities before shifting either buffer. The observer
calls the crate's original active method for 192 changes, including
duplicates and the maximum view ID. The replay compares every occupied
slot, every scope and its count at each step. Moving model records use
the same K part, winding, stand and count operations as the rigid
producer. The animation adapter shares the typed callback code in the
models group.

## Browser and timing inputs

The browser client feeds the two live socket-scene frames through the
model wire encoder. K issues the initial frame and phase requests and
sums the returned byte counts modulo 2^32. The palette benchmark borrows
separate 64-owner pose, world, skin, socket and staging buffers. K samples,
composes, serializes and constructs one palette write and 64 socket writes.
The data buffers are borrowed only during a call. The renderer owns the
device and the lifetime of any returned browser storage.

## Catalogue, arrivals and frame accounting

The sorted catalogue is independent of view and slot order.
`g3_animation_index` resolves a handle. `g3_animation_notify` takes
the slot-to-model index vector, with an all-ones vacancy, and returns
successive owners for re-pairing. An empty catalogue or empty slot
vector schedules nothing. `g3_animation_bake` checks both storage
bounds before committing a revision. `g3_animation_invalidate` selects
cache reset and rebind actions. `g3_animation_refusal` orders the
capacity, motion and playback failures and suppresses socket duplicates.
`g3_animation_node` guards reads of published node rows. The typed
adapter carries the catalogue references and borrowed matrices across
calls. Work deltas are computed by `g3_animation_work`.

The component registry uses `g3_animation_name` and `g3_animation_list`
for the published label and the Animate look. Both IDs are compared
with the original registration. The adapter emits the corresponding
static Rust declarations in the disposable crate.

## Browser workload

The animation Wasm replay also runs oracle/workload.mjs. It lends
the six output buffers directly in Wasm memory so an undersized
buffer can be tested independently of the other five. It uses the
committed crowd and arm vectors. The second crowd sample supplies
the world and palette words at the half-time position. The client
checks all 64 owners, socket transforms and all 65 upload commands,
including the zero padding in each 64-byte socket write. These are
supplementary comparisons. The native test still runs the original
palette_work::run for up to 1,000 frames.

The Node client runs the unmodified Wasm workload, then a separate
test-only copy of stage one with stale output written before each
compose. Otherwise a skipped call can return the correct warm-up
values. Scaling the first inverse bind also makes a mistaken world
read distinguishable from a palette read in the checksum. Both
checks use the same matrices and count as the ordinary replay.
