# Animation ownership

The lead reserved the sixteen paths in [coverage.csv](coverage.csv).
This is the interface plan. The ledger records the strongest evidence
for each path. The shared records live in [types.lsrk](../types.lsrk).

| Rust surface | K entry and lifetime |
|---|---|
| Animate and From<&FrameClips> | G3Animate names an immutable playback row retained until its last owner and both clock references have gone. |
| ClockPair | g3_clock_pair_new, set and turn replace a G3ClockPair value. States, active, moving, at and phase_key query the bracketing rows. A repeated tick preserves the earlier endpoint. |
| AnimationState and Solids::animated_models | g3_animation_build reserves an animation session, catalogue, owner slots, pose rows, per-view staging and weight storage before attaching the animated producer. Last release retires the generation. |
| AnimationState::assets, node | g3_animation_assets returns the retained model handle. g3_animation_node resolves an owner, samples if needed and returns one matrix without scheduling a device upload. |
| AnimationWork, work, clear_work and socket_retained | g3_animation_work and g3_animation_clear_work read and clear development counters. Socket retention reports the storage still owned by the session. |
| Motion and animated sync | g3_animation_sync assigns slots and clip indices, records refusals and updates playing and dirty lists. g3_animation_frame evaluates each sample key once, then stages world and skinning rows. |
| Palette bytes and upload | g3_palette_encode writes twelve little-endian f32 words per complete matrix. g3_palette_stage merges adjacent writes and returns ranges into retained staging. Only the renderer consumes those bytes. |
| Animated drawing | g3_animation_draw maps the animated pipeline, joint weights, attachments and instance records to renderer commands. Socket owners share node samples but own their own attachment state. |
| lit3d_frames, animation_cpu, palette_stage | The browser frame stream uses the GPU wire provider. The animated scene and palette workload consume the same state transitions and buffers as native tests. |
