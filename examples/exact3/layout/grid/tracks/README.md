# Grid track sizing

This group owns `layout/grid/src/tracks.rs`. Join the layout API and unit
snapshot, grid shared records and the files listed in SOURCES in that
order. Use `./check.sh build` for K alone, `./check.sh` to regenerate the
evidence and `./check.sh bench` for raw optimized sample pairs. See
[the grid plan](../PLAN.md) and [the port contract](../../../PORTING.md)
for environment and integration.

## Interface and ownership

| Rust item | K counterpart | State and publication |
|---|---|---|
| ONE_FR | GD_ONE_FR | 2^43 raw units per fraction |
| add_fr_weight, share, unit | gd_add_fr_weight, gd_share, gd_unit | Pure values. GdWide carries both limbs of i128. |
| FrRemainder, Default, expand | GdFrRemainder, gd_fr_remainder_default, gd_fr_remainder_expand | One binary32 carry per axis expansion, spent only at or above the base |
| Breadth with Fixed, Auto, MinContent, MaxContent, Fit, Flex | GdBreadth, tags 0 through 5 | Value with raw size or two weight limbs |
| counting_breadth | gd_counting_breadth | Borrows LaGridTrackSize and calculation data. Returns raw size or first diagnostic. |
| Track, new, collapsed, weight, limit | GdTrack, gd_track_new, gd_track_collapsed, gd_track_weight, gd_track_limit | Sizing owns the track arena. Publish min, max, base, optional limit, start, collapsed, fr_frozen and growing_limit_group together with cyclic flag on success. |
| Contribution, Default | GdContribution, gd_contribution_default | Caller owns optional baseline edge and distances, specified_size, cap_automatic_minimum, minimum, authored_minimum, explicit_minimum, min_content, max_content and optional fixed_max. |
| IntrinsicStage with Minimum, MinContent, MaxAuto, MaxContent, MinLimit, MaxLimit | u32 tags 0 through 5 | Sizing owns current stage. Tag 6 ends the sequence. |
| IntrinsicStage::next, grows_base, value | gd_intrinsic_stage_next, gd_intrinsic_stage_grows_base, gd_intrinsic_stage_value | Pure selection |
| IntrinsicStage::single_track_limit, apply_single_track_base, apply | gd_intrinsic_stage_single_track_limit, gd_intrinsic_stage_apply_single_track_base, gd_intrinsic_stage_apply | Return an optional proposal or edit one track. First limit records the span group. |
| PlannedTracks, Default, ensure_len, is_empty | GdPlannedTracks, gd_planned_tracks_default, gd_planned_tracks_ensure_len, gd_planned_tracks_is_empty | Axis lends one arena. K owns values, generation stamps and dirty stack. |
| PlannedTracks::or_insert, max_insert, pop | gd_planned_tracks_or_insert, gd_planned_tracks_max_insert, gd_planned_tracks_pop | First or maximum proposal per track. Reverse insertion order. Drain advances generation. |
| Spread, new, step | GdSpread, gd_spread_new, gd_spread_step | One draft per span. K owns entries, phase, cursor, weights, residual space and proposals. Sizing supplies step credit and commits after the group. |

Dropping the axis retires the arenas. No loan survives a call. A trap
discards unpublished state and its charge is unknown. Rust retains the
surrounding solver, test driver and ABI transport in the overlay.
