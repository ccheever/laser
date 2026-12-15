# exact-game-clips in Laser K

The table specifies the intended interface and ownership. Record fields travel with their record. See [coverage](coverage.csv) for implemented subsets. Unported operations and storage remain with the Rust reference. The frozen core declarations are copied verbatim in vendor/game/core.

Run `./check.sh` for evidence or `./check.sh bench` for paired timings from a sourced lane environment. Scaffolding initially contains zero lines.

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
| motion | Spring(value,velocity,target,start,phase,stiffness,damping,mass), new, check, at, at_seeded, retarget | GcxSpring, gcx_spring_new, gcx_check, gcx_at, gcx_at_seeded, gcx_retarget | Inline state. Retarget evaluates before replacing the anchor. |
