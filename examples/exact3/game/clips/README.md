# exact-game-clips in Laser K

## Implemented scope

K evaluates indexed and packed curves, typed key and segment bounds,
six-sweep rotation means, line and plane weights, spring motion, travel,
mixed clocks and frame positions. Packed keys are 14 words each. The
callback interface requests the next key by index. Clocks return their
next state by value. The owner of the sample loan keeps clip bytes alive.
The delivery writer returns an unpublished prefix on insufficient space.

K checks complete drafts and orders markers. It sorts clip and space
directories, checks collisions and validates space membership and geometry.
K requests marker indices, controls seam and turn behavior, and accumulates
root motion. The host invokes the sink and applies changes to the World.
Rust retains draft construction, content storage, codecs, cross-clip views,
registration, queries and error display. Rust supplies the named sample
table. For the separate indexed example, K reads an embedded model,
samples the poses, adds the rotation words and drives the timing requests.
The CLI still needs a host for clock reads and formatted output.

The adapter bypasses curves.rs and the interpolation macro. It replaces
the handwritten Spring methods but keeps generic Data metadata and
typed diagnostic conversion. Only these paths qualify for the integrated
rung. The full command also runs asset-bake and Belfry twice to
detect changes from the untouched reference. A cursor test is required
to reach K interpolation independently of the public curves tests.

## Checks

Set `LASER`, `LASER_LEAN_CHECK`, `LASER_CACHE_DIR` and `CARGO_TARGET_DIR`.
Keep both writable directories outside the checkout. Use the platform's
C compiler and archiver or set `CC` and `AR`. The host supplies any SDK.
Run `./check.sh k` for the native and Wasm builds plus native replay
against the committed [vectors](oracle/vectors.txt), with no Rust tree.

For `./check.sh` also set `RUST_TREE` to the Exact3 root above `game/`
and select its pinned Rust toolchain. Set `K_PIN` to the compiler's full
Git hash. The check records that value, the binary hash, the output of
`rustc --version` and the Rust checkout revision. For a Rust source
archive set `EXACT3_PIN` to the reference's full Git hash.
Cargo runs offline and locked. The check compares regenerated vectors,
runs Lean on both targets, executes optimized native, ASan/UBSan, Pilot
and Wasm, rejects targeted mutations, and runs the original Rust suites
against stock and a separate adapter copy. The gate compares test names, outcomes,
counts and failure diagnostics against an untouched build on this host.
The only permitted stock failures are named in [controls](oracle/controls.py).
A new failure, changed diagnostic, missing test or failed build fails the
gate. The JSON retains both Cargo codes and the comparison result.

The first output line names a fresh directory under `CARGO_TARGET_DIR`.
The full run writes `evidence.json` there. Run `./check.sh bench` for
six alternating timing pairs and `bench.csv`. Review those files before
refreshing the [evidence](evidence.json) and [samples](oracle/bench.csv)
in this directory. Neither command updates the checkout.

The check verifies [sample hashes](oracle/samples.json) against the
compiler, source, vendor and replay inputs. Historical samples retain
their original pins. The evidence distinguishes them from samples with
the current input digest. Sweep only a changed implementation or vector.

For the packed reader run
`kmutate curves.lsrk --root . --max 40 --jobs 2 --timeout 140 --fast 'python3 -B oracle/mutate.py curves' --run 'python3 -B oracle/mutate.py'`.
The fast pass runs the five relevant replay groups. Use
`python3 -B oracle/mutate.py indexed` for the separate indexed join.

The [audit response](AUDIT-RESPONSE.md) maps the findings to their tests.
The original integration counts exclude supplemental tests. A separate
build returns early from one generated binding at a time and requires a
passing test to fail with the injected error. Evidence lists the witness
for each entry.

Computed float answers compare NaNs by class. All other values, including
signed zeros, compare by bits. Wire data keeps every bit of a NaN payload.
The seeded checks compare one million spring prefixes and one million
model admission decisions with the unmodified Rust readers.

The harness and replay contain 2824 lines, the adapter contains
610 lines and the launcher adds 15 lines. Counts use `wc -l` for Rust,
K, Python and JavaScript under `oracle/` and `oracle/adapter/`. They
exclude generated bindings, vectors, TSV files and other build output.

The second join in `indexed.modules` uses the indexed provider's own
frozen dependencies. It is a separate Wasm module. Its K entry
`gcx_indexed_frames` has a status and an output slot. The original
unchecked Rust symbol remains external. The request interface
`gcx_indexed` and `gcx_poses` remains a separate trace comparison.

## Interface plan

The table covers the Rust surface, including planned names. Consult the
[ledger](coverage.csv) for the implemented subset. A planned name alone
does not imply a callable function. Shared core declarations are vendored
unchanged. New numeric rows have one public definition and explicit imports.
The harness expands them once into the ordered native and Wasm joins,
which also contain private vendor types.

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
| clip | Draft.finish and decoded validation | gcx_markers, gcx_draft | Borrow numeric key and channel rows and a UTF-8 pool. Return the first error by channel and index. |
| library | Library.of, id, clip, space_id, space | gcx_directory, gcx_duplicate, gcx_named, gcx_search | K orders both directories and checks the name on a hash match. Rust gathers the payloads in that order. |
| library | Space.check | gcx_admit | K looks up each clip in the same sorted directory before checking lines or triangles. |
| sample | Cursor.sample followed by one named read | gcx_named_sample | The host keeps the contiguous name and key loans alive. |
| play | travel and emit | gcx_walk, gcx_stretch, gcx_emit_begin, gcx_emit_next, gcx_root_delta | K retains both distance words, sends ordered marker requests and sums the root deltas. |
