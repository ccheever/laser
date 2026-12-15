# exact-game-foresight in Laser K

The interface below is the implementation plan. [Coverage](coverage.csv) records what actually runs.
Run `./check.sh` from this directory in the lane. Use `./check.sh bench` for paired release samples.
The pinned Rust tree remains the oracle. Exported operations exchange fixed width scalars and borrowed slices.
K returns ordinary refusal before publication. A trap discards unpublished outputs with unknown charge.
The caller releases returned values. No retained pointer crosses the call boundary.
Re-exports use their defining row. Record fields and enum alternatives keep their Rust names in declaration order.
Constructors and methods use the owner prefix. Simple accessors project the corresponding field.

| Rust module and item | K target | State and publication |
|---|---|---|
| carry · `CarryEnvelope` | `fs_carry_envelope` | Window owns ordered checkpoint leases, envelope owns canonical bytes |
| carry · `CarryEnvelope::pack` | `fs_carry_envelope_pack` | Window owns ordered checkpoint leases, envelope owns canonical bytes |
| carry · `CarryEnvelope::unpack` | `fs_carry_envelope_unpack` | Window owns ordered checkpoint leases, envelope owns canonical bytes |
| carry · `ScrubWindow` | `fs_scrub_window` | Window owns ordered checkpoint leases, envelope owns canonical bytes |
| carry · `ScrubWindow::new` | `fs_scrub_window_new` | Window owns ordered checkpoint leases, envelope owns canonical bytes |
| carry · `ScrubWindow::capture` | `fs_scrub_window_capture` | Window owns ordered checkpoint leases, envelope owns canonical bytes |
| carry · `ScrubWindow::len` | `fs_scrub_window_len` | Window owns ordered checkpoint leases, envelope owns canonical bytes |
| carry · `ScrubWindow::is_empty` | `fs_scrub_window_is_empty` | Window owns ordered checkpoint leases, envelope owns canonical bytes |
| carry · `ScrubWindow::at_or_before` | `fs_scrub_window_at_or_before` | Window owns ordered checkpoint leases, envelope owns canonical bytes |
| carry · `ScrubWindow::land_with_carry` | `fs_scrub_window_land_with_carry` | Window owns ordered checkpoint leases, envelope owns canonical bytes |
| hitstop · `HitstopPoseTracker` | `fs_hitstop_pose_tracker` | Presentation tracker owns frozen pose and countdown |
| hitstop · `HitstopPoseTracker::new` | `fs_hitstop_pose_tracker_new` | Presentation tracker owns frozen pose and countdown |
| hitstop · `HitstopPoseTracker::trigger` | `fs_hitstop_pose_tracker_trigger` | Presentation tracker owns frozen pose and countdown |
| hitstop · `HitstopPoseTracker::is_active` | `fs_hitstop_pose_tracker_is_active` | Presentation tracker owns frozen pose and countdown |
| hitstop · `HitstopPoseTracker::sample_frame` | `fs_hitstop_pose_tracker_sample_frame` | Presentation tracker owns frozen pose and countdown |
| lib · `carry` | `fs_carry` | Rollout owns fork credit, ordered inputs, traces and divergence state |
| lib · `hitstop` | `fs_hitstop` | Rollout owns fork credit, ordered inputs, traces and divergence state |
| lib · `moment` | `fs_moment` | Rollout owns fork credit, ordered inputs, traces and divergence state |
| lib · `ForesightBudget` | `fs_foresight_budget` | Rollout owns fork credit, ordered inputs, traces and divergence state |
| lib · `BranchInput` | `fs_branch_input` | Rollout owns fork credit, ordered inputs, traces and divergence state |
| lib · `BranchTrace` | `fs_branch_trace` | Rollout owns fork credit, ordered inputs, traces and divergence state |
| lib · `PrecognitionReport` | `fs_precognition_report` | Rollout owns fork credit, ordered inputs, traces and divergence state |
| lib · `rollout_branches` | `fs_rollout_branches` | Rollout owns fork credit, ordered inputs, traces and divergence state |
| lib · `rollout_branches_parallel` | `fs_rollout_branches_parallel` | Rollout owns fork credit, ordered inputs, traces and divergence state |
| lib · `RetroactiveDiff` | `fs_retroactive_diff` | Rollout owns fork credit, ordered inputs, traces and divergence state |
| lib · `retroactive_rerun` | `fs_retroactive_rerun` | Rollout owns fork credit, ordered inputs, traces and divergence state |
| lib · `EntityDivergence` | `fs_entity_divergence` | Rollout owns fork credit, ordered inputs, traces and divergence state |
| lib · `butterfly_divergence` | `fs_butterfly_divergence` | Rollout owns fork credit, ordered inputs, traces and divergence state |
| moment · `CHUNK_TYPE` | `fs_chunk_type` | Codec owns framing, byte counts and acceptance, caller retains published bytes |
| moment · `MAX_MOMENT_BYTES` | `fs_max_moment_bytes` | Codec owns framing, byte counts and acceptance, caller retains published bytes |
| moment · `PlayableMoment` | `fs_playable_moment` | Codec owns framing, byte counts and acceptance, caller retains published bytes |
| moment · `MomentRefusal` | `fs_moment_refusal` | Codec owns framing, byte counts and acceptance, caller retains published bytes |
| moment · `encode_playable_png` | `fs_encode_playable_png` | Codec owns framing, byte counts and acceptance, caller retains published bytes |
| moment · `inject_moment_into_png` | `fs_inject_moment_into_png` | Codec owns framing, byte counts and acceptance, caller retains published bytes |
| moment · `decode_playable_png` | `fs_decode_playable_png` | Codec owns framing, byte counts and acceptance, caller retains published bytes |
| Default for ForesightBudget, HitstopPoseTracker | fs_budget_default, fs_hitstop_new | Fresh value per caller |
