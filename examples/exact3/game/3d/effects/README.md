# Surface effects, glow tracks and particle emitters

The lead claimed these six paths in 0cf4fd56e. The table defines the
interface before implementation. Coverage records actual progress.
All records come from ../types.lsrk. Float fields use u32 payloads.

| Rust API | K entry and lifetime |
|---|---|
| Atmosphere and Default | G3Atmosphere and g3_atmosphere_default return a value. g3_atmosphere_words writes 32 slots |
| SurfacePattern, SurfaceEffect and Default | G3SurfacePattern and G3SurfaceEffect carry the material discriminants, including zero for each default |
| GrowTrack, new, end_tick | G3GrowTrack, g3_grow_new and g3_grow_end retain both tick words and the endpoint scales |
| effects_list and effects::list | g3_effects_list publishes the IDs and registration order |
| Effects, Hooks and HOOKS | g3_effects_register, g3_effects_text and g3_effects_sync own atmospheric state, shader edits and renderer requests |
| Effects::sync_models, note_record, forget_view, until | g3_effects_models, g3_effects_note, g3_effects_forget and g3_effects_until own scoped deadlines and the animated set |
| Glow, new, glow_list | g3_glow_new returns G3Glow referencing one track in a caller bank. g3_glow_list lists its track look |
| glow_words and glow_drawn | g3_glow_words publishes 12 words. g3_glow_drawn reads those words, a u64 tick and phase, then returns three channel words |
| glows, Glowing and Glows | g3_glow_register and g3_glow_text request displayed time and shader changes. g3_glow_set, g3_glow_has and g3_glow_write manage the owner index, track and solid loans, reissue requests and payload patch |
| ParticleBlend, ParticleShape and SpawnShape | G3ParticleBlend and G3ParticleShape hold enum tags. G3SpawnShape stores point, box, sphere or cone data |
| Emitter3D::burst and stream | g3_emitter_burst and g3_emitter_stream return G3Emitter3D. The caller binds its spawn index |
| Emitter3D::life, spawn, velocity, accel, drag, turbulence, colour, size, stretch, shape, blend, world_space, tick_hz | g3_emitter_edit returns the updated value for a tagged edit. The emitter keeps no references to the edit |
| particles_list and particles::list | g3_particles_list publishes the look order |
| Particles3D, Default, new | g3_particles_3d_new binds a G3Particles3D session to the producer's live bank |
| Producer::register, until, forget_view, sync, draw, report | g3_particles_3d_register, g3_particles_3d_until, g3_particles_3d_forget, g3_particles_3d_sync, g3_particles_3d_draw and g3_particles_3d_report own the live emitters, both blend counts, deadlines, submission order and placement |
| LiveEmitter and encode | G3LiveEmitter selects a scoped owner, payload and end tick. g3_emitter_encode writes 160 bytes |

The renderer provides typed handles for K's requests. State retains
indices and generations. Removing the last value releases its cache
slot. Forgetting a view removes only that view's rows. Session teardown
releases the remaining rows and borrowed render handles. The K owners
select the work and the adapter performs typed calls.

## Glow storage and checks

`g3_glow_space` requests the next pair of dimensions. The retained word
bank contains a two-word count header and sorted 15-word records. Key
bytes are complete owner encodings ordered by tag, unsigned big-endian
numeric fields and canonical instance bytes. The search returns a row
and a high presence bit, valid until the next edit. Each edit selects
an insertion, preservation or removal in the opaque Solid loan table.
The reissue count tells the renderer when a track-only change requires
the retained solid. Packing a track touches only payload bytes 48 to 95.

The effects check harvests the pinned track tests, observes 200 edits
against the private Glows methods and checks a complete shader string.
The channel and suffix are K constants. Core supplies the sampling
source and deadline function, math supplies the mix definitions and
data supplies search and replacement. The standalone gate checks all
three native arms and Wasm. The root check also captures per-test
native entry names for the nine development glow cases.

## Surface storage and checks

The atmosphere bank has 32 payload words and three control words for
ownership and pending changes. Sealing a world batch emits at most one
update. The view bank retains growth deadlines and animated parts with
their full owner keys. Removing a view compacts just its records, leaving
world records and other views intact. The adapter forwards model inputs
from the ModelLook methods owned by the models group. Growth currently
uses runtime ABI calls in place of the original Rust const functions.

Shader construction takes two loans that alternate for 18 passes.
The renderer supplies kept WGSL snippets. K formats the payload index,
chooses each splice and signals missing anchors and retries. The oracle
compares 16 combinations of the three options and model presence. The
typed render operations stay in the disposable adapter.

## Particle storage and transport

Emitter fields carry exact float bits. The zero-based volume tag selects
a supplied G3SpawnShape. Builder edits accept a borrowed word slice.
The tags 0 through 12 follow the order of the methods in the table.
A validation result gives the first failure, a finite deadline or a loop.
The producer validates the entire incoming batch before publishing any
change. The encoder fills 40 words, including integer bit patterns that
are NaNs if treated as floats.

The four-word header stores rows, used key bytes and the two blend
counts. Each live emitter uses eight words and one full owner key.
Use g3_particles_3d_space to size the two loans before each change.
K returns a renderer request. A missing removal still asks for record
cleanup. A live removal also releases the typed loan at the returned
slot by swap-removal. Insert and update bind that slot to the supplied
payload and sort key. Forgetting a view repeats until K returns zero.
The world and view zero have distinct scope bits. K also chooses the
pipeline flags and batch key ranges, projects corners using the render
core provider and writes the placement tint and depth.

## Integration

The disposable overlay removes the Rust implementations of all three
modules. It retains the host enum spellings, typed loans, callback
signatures, shader macro and the original private test module. The
particle component table and the three static registrar labels come
from K. Every runtime list lookup checks its IDs against the linked
library. Validation calls K in pass one for every supplied emitter.
Pass two sends scoped changes to K. Payload handles follow the returned
slot instructions. Renderer placement consumes the provided projection,
viewport, pose and payload directly. The original tests are unchanged.
The integration trace counts successful wrapper returns per test thread.
The cone, ring and torus case is a geometry test in this group's file.
It cannot earn replay credit from unrelated shader or emitter calls.
