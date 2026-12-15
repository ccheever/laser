# exact-game-clips in Laser K

## Implemented scope

K evaluates indexed and packed curves, typed key and segment bounds,
six-sweep rotation means, line and plane weights, spring motion, travel,
mixed clocks and frame positions. Packed keys are 14 words each. The
callback interface requests the next key by index. Clocks return their
next state by value. The owner of the sample loan keeps clip bytes alive.
The delivery writer returns an unpublished prefix on insufficient space.

The adapter retains Rust clip construction, contents and codecs, named
channel and event dispatch, root transforms, World registration and
queries, and the error display layer. Rust supplies the named sample
table. For the separate indexed example, K reads an embedded model,
samples the poses, adds the rotation words and drives the timing requests.
The CLI still needs a host for clock reads and formatted output.

The adapter bypasses curves.rs and the interpolation macro. It replaces
the handwritten Spring methods but keeps generic Data metadata and
typed diagnostic conversion. Only these paths qualify for the integrated
rung. The full command also tests asset-bake and Belfry and keeps their
failures in its return status.

## Checks

Run `./check.sh` with `LASER`, `LASER_LEAN_CHECK`, `LASER_CACHE_DIR`,
`CARGO_TARGET_DIR` and `RUST_TREE` set. The Rust tree is the root above
`game/`. A sourced lane supplies a default tree and pin files. Outside the lane,
set K_PIN and EXACT3_PIN to the full tool and reference revisions. Cargo runs locked
and offline. The harness joins production K in the order listed in
`modules`, verifies both targets with Lean, compares regenerated vectors
with [the recorded answers](oracle/vectors.txt), runs three K execution
arms and Wasm, and rejects seeded edits. The Rust suite runs both on
stock and on a separate adapter copy. A failing test leaves a nonzero
exit and is retained in [evidence](evidence.json).

Run `./check.sh bench` for six alternating pairs with checksums and peak
process RSS. The [samples](oracle/bench.csv) time only the named workload
in [research](research.md). All build products stay under the target
directory. The harness and replay contain 1498 lines and the adapter
contains 279 lines. These are physical lines of Rust, K, Python and
JavaScript under the two oracle directories, excluding vectors, mutation
data and generated bindings. The shell launcher adds 21 lines.

The second join in `indexed.modules` uses the indexed provider's own
frozen clips dependencies. It is a separate Wasm module. Its K entry
`gcx_indexed_frames` has a status and an output slot. It does not
export the original unchecked Rust symbol. The older request interface
`gcx_indexed` and `gcx_poses` remains a separate trace comparison.

## Interface plan

The table covers the Rust surface, including planned names. Consult the
[ledger](coverage.csv) for the implemented subset. A planned name alone
does not imply a callable function. Shared core declarations are vendored
unchanged. The production modules avoid imports so private types can cross
the joined source and the same file can build for Wasm.

| Rust module | Rust surface | K counterpart | Owner and lifetime |
|---|---|---|---|
| lib | list, Seeded, curves module | gcx_register, GcxSeed, gcx_curve functions | World owns saved components. Fault switches stay out of delivery. |
| clip | MAX_LENGTH, Kind(Number, Vec2, Vec3, Rotation, Colour, Frame), Value.KIND, pack, unpack | GCX_MAX_LENGTH, GcxKind, gcx_pack, gcx_unpack | Inline four-lane values. K checks unused lanes. |
| clip | Interp(Step,Linear,Cubic), Key(tick,value,interp), step, linear, cubic, Channel(name,kind,keys), Marker(tick,name) | GcxInterp, GcxKey, gcx_key, GcxChannel, GcxMarker | Draft owns key runs, names and markers. |
| clip | Clip.build, flipbook, Draft.channel, marker, root, finish, ClipError, From, Debug, Display, Error | gcx_build, gcx_flipbook, gcx_channel, gcx_marker, gcx_root, gcx_finish, GcxError, gcx_message | Validate before publishing. Discard failed draft. |
| clip | Clip.name, id, length, channels, markers, root, channel, Data encode/decode/shape | GcxClip, gcx_name, gcx_id, gcx_length, gcx_channels, gcx_markers, gcx_root_at, gcx_find, gcx_codec | Immutable clip owns ordered rows and names. |
| curves | sample, blend | gcx_curve_sample, gcx_curve_blend | Borrow indexed keys or up to three weighted values. |
| library | ClipId.of, SpaceId.of, Point(at,clip), Space.line, plane, name | gcx_id, GcxPoint, gcx_line, gcx_plane, gcx_space_name | Library owns point and triangle ranges. |
| library | Library.new, seeded, digest, id, clip, space_id, space, weights, Data encode/decode/shape, Named.NAME | gcx_library, gcx_seeded, gcx_digest, gcx_lookup, gcx_clip, gcx_space_id, gcx_space, gcx_weights, gcx_library_codec | Library owns sorted contents, digest and development seed. |
| play | ONE, Mode(Once,Loop,PingPong), Playing.new, clip, phase, rate, mode, back, done, seek, set_rate, set_mode, step, sample | GCX_ONE, GcxRun, gcx_play, gcx_done, gcx_seek, gcx_rate, gcx_mode, gcx_travel, gcx_ahead | Saved run owns phase, rate, direction and crossing state. |
| play | Crossed(entity,clip,marker), advance, advance_into | GcxCrossed, gcx_advance, gcx_advance_into | World edits runs and poses. Caller retains the ordered event prefix. |
| sample | sample, sample_seeded, Sampled.entries, entries_fixed, get, Cursor(start,rate,mode), new, sample, markers | gcx_sample, gcx_sample_seeded, GcxSample, gcx_entries, gcx_fixed, gcx_get, GcxCursor, gcx_cursor, gcx_markers | Sampler borrows clips. Cursor owns no history. |
| blend | Fading(from,elapsed,ticks,ease), done, weights, sample, fade | GcxFade, gcx_faded, gcx_fade_weights, gcx_fade_sample, gcx_fade | Fade owns previous run until completion. |
| blend | Weights(clips,weights), winner, Blending(space,param), new, fraction, rate, mode, seek, set_rate, set_mode, step, sample | GcxWeights, gcx_winner, GcxBlend, gcx_blend_new, gcx_blend_seek, gcx_blend_rate, gcx_blend_mode, gcx_blend_step, gcx_blend_sample | Saved blend owns fractional clock, residue and direction. |
| frame | Playback(Playing,Fading,Blending), FrameClip(id,length,position,weight), FrameClips.read, at, moving | GcxPlayback, GcxFrame, gcx_read, gcx_frame_at, gcx_moving | Snapshot owns at most three clocks without retaining the library. |
| motion | Spring canonical bytes | gcx_spring_read, gcx_spring_write | The caller retains the 36-byte input or output loan. |
| motion | Spring(value,velocity,target,start,phase,stiffness,damping,mass), new, check, at, at_seeded, retarget | GcxSpring, gcx_spring_new, gcx_check, gcx_at, gcx_at_seeded, gcx_retarget | Inline state. Retarget evaluates before replacing the anchor. |

## Additional implemented entries

| Rust module | Rust surface | K counterpart | Owner and lifetime |
|---|---|---|---|
| lib | list and seeded! | gcx_component, gcx_resource, gcx_seeded | IDs, roles and development guard only. |
| clip | key and curve validation | gcx_frame, gcx_check_key, gcx_cubic_bound | Returns a typed refusal number and bound. |
| curves | indexed sample | gcx_first, gcx_next, gcx_hold, gcx_interpolate | K asks the supplier only for needed keys. |
| interpolation | interpolated! | gcx_interpolate, gcx_power, gcx_eval | No retained allocation. |
| play | Run.after | gcx_after, gcx_distance | Two unsigned words carry the wide distance. |
| blend | Mix and Blending clock | gcx_mix, gcx_span, gcx_place, gcx_fade_weight | The caller commits the returned fraction and remainder. |
| frame | FrameClips.at | gcx_snapshot | Borrow a captured clock without a Library. |
| refusal | typed errors and fragments | gcx_receipt | String and child receipt ranges reference a separate payload. |
| examples | clips_digest and main | gcx_digest, gcx_print_digest | Consume the sample words and render a hexadecimal line. |
| examples | indexed_fixture, run, indexed_frames | gcx_fixture, gcx_indexed_frames, gcx_record_frames, gcx_reading, gcx_complete_reading | Static model bytes, local poses and value-state clock requests. |
