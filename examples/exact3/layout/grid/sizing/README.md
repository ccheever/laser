# Grid axis sizing

The frame owns an independent axis per pass. It supplies resolved tracks,
coverage deltas, child contributions and configuration. It charges before
each step and discards the whole draft on cancellation or trap. An ordinary
length refusal returns its diagnostic without publishing a track. The
frame can retry with a fresh axis. No loan survives a call.

| Rust in sizing.rs | K | Owner |
|---|---|---|
| Progress | GdProgress | Caller receives Refused, Continue, Collect(index) or Done by value |
| ContributionNeed | GD_SZ_NONE, GD_SZ_MIN_ONLY, GD_SZ_FULL | Caller receives tag 0, 1 or 2 |
| AxisSizing, new | GdAxisSizing, gd_axis_sizing_new | Axis owns its cursor, prefixes, groups, baseline buckets, flex searches and positions |
| tracks, gap, inner | GdAxisSizing.tracks, count, gap, inner | Axis owns track rows, gap and computed result |
| ratio_minimum, fit_range, cyclic_percentages | ratio_minimum, has_fit, fit_start, fit_end, cyclic_percentages | Frame sets options before initialization. Axis accumulates cycles |
| intrinsic_or_flexible | gd_axis_sizing_intrinsic_or_flexible | Read two prefix endpoints |
| contribution_need | gd_axis_sizing_contribution_need | Read two prefix endpoints |
| contribution | gd_axis_sizing_contribution | Axis copies and groups one input |
| needs_definite_pass | gd_axis_sizing_needs_definite_pass | Frame decides whether to restart |
| area | gd_axis_sizing_area | Borrow positioned tracks, return GdArea |
| track_span | gd_axis_sizing_track_span | Return optional pair of i64 edges |
| positioned_edge | gd_axis_sizing_positioned_edge | Return optional saturated unit |
| step | gd_axis_sizing_step | Advance one phase operation. Track provider owns length resolution, spread and planned increases |
| finalize_simple_tracks | gd_finalize_simple_tracks | Edit the caller's non-collapsed tracks synchronously, return inner size |

Run `./check.sh` with the environment in PORTING.md. The differential
reference is the pinned grid crate. Integration replaces sizing.rs in
a disposable copy and keeps the original grid and block tests.
