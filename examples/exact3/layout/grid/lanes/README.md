# Grid lanes

The Rust module exposes crate-private functions. The grid frame owns one
GdLanesFrame slot per question, including the can_bookmark reply. The API
owns styles, the fragment arena, child questions and publication. No loan
survives a step. Drop the slot on retirement or refusal.

| Rust | K | Ownership and result |
|---|---|---|
| grid_axis_for, child_solver | gd_grid_axis_for, gd_child_solver | Read style tags, return axis or solver |
| resolve_tolerance | gd_resolve_tolerance | API resolves font or length, K selects and clamps |
| resolve_lane_span | gd_resolve_lane_span | Borrow a placement pair, return GdLanePick with explicit and span |
| pick_lane | gd_pick_lane | Borrow running depths and occupancy, return GdLanePick with start and position |
| advance_cursor, has_item_bit, set_item_bit | gd_advance_cursor, gd_has_item_bit, gd_set_item_bit | Caller retains cursor and mask |
| span_extent | gd_span_extent | Borrow endpoint values, return a narrowed unit |
| lanes_item_geometry | gd_lanes_item_geometry | Frame retains geometry until child reply, API supplies resolved margins and limits |
| try_resolve_definite_tracks | gd_try_resolve_definite_tracks | Draft tracks belong to the frame until finalization or decline |
| LanesFrame::new, step, can_bookmark | GdWaterfall, gd_lanes_step, GdLanesFrame.can_bookmark | Frame owns phase, pending item, sorted children, probes, track depths, cursor and publication decision |

The incremental solver consumes the same helpers. Its patch and append
policy belongs to lane_updates. The coverage rows identify which parts
are wired into the Rust caller.

## First native slice

All 65 grid tests passed through the scratch overlay, including the eight
grid lanes cases and the ignored cases. The capture harness instruments
a separate copy. It replays the distinct calls from those eight cases
plus line and arithmetic limits. The test files in the overlay are
byte-identical to the pin.

The [first waterfall sample](../oracle/baselines/sections/ac5aa9e06/waterfall.csv) compares the original Rust
helper with the generated K call, including conversion of the occupancy
callback into a byte slice. Each of 15 alternating pairs runs 262,144
picks over 2, 4, 16 and 32 tracks. The Rust control repeats the original.
The median paired change was +264.47% with order statistics 4 and 12 of
+238.11% and +367.34%. The control moved −4.03%. Median whole-process
peak RSS was 2,490,368 bytes for Rust and 2,506,752 for K. The checksum
agreed. Keep Rust in production. The callback conversion and fixed-size
scratch buffer are candidates for a separate profile. The [current
sample](oracle/waterfall.csv) uses the final module exports.

## Resuming a solve

`GdWaterfall` owns a state, item records, a stable heap keyed by CSS order
and insertion index, an ordered index list, positioned nodes and tracks.
The repeat plan and track finalizer use the existing placement and sizing
adapters. Unpublished data dies with the session. The host keeps API
objects including the geometry of a pending question, typed child lists,
checkpoint records and the fragment arena. Its input buffers live for a
single command. The K owner never retains a pointer into them.

| Command | Meaning |
|---|---|
| 0 | Dispatch one charged phase. The adapter spends one budget unit here. |
| 1, 2 | Supply initial box facts or reply from the repeat plan. |
| 3 | Supply a batch of at most 32 walk results. The final batch triggers ordering. |
| 4, 5, 6 | Answer an intrinsic, ordinary or positioned child before the next charge. |
| 7, 8 | Publish intrinsic totals or a fragment as requested by K. |
| 9 | Attempt the definite path. A decline starts per-item probes. |
| 10, 11 | Redistribute intrinsic contributions and accept final track descriptors. |
| 12 | Read a checkpoint or the final bookmark while the K owner is live. |
| 13, 14 | Refuse on track limit or failed owner operation. Discard the session. |

Bit 8 of a reply carries bookmark eligibility. The adapter uses unsigned
64-bit words for owner slices and preserves the signed bits for lengths
and line numbers. The generated free functions accept signed slices.
The [reproducer](oracle/signed-owner.lsrk) isolates the owner restriction.

`./check.sh` checks six [command sequences](oracle/scenarios.py) through
the same step function on three execution arms and through the native
owner ABI, including slot reuse and access after destruction. The portable
Wasm replay covers the packing and line decisions. The full owner uses
arenas and runs natively. The aggregate test replaces every function in
the Rust lanes module, retaining imports and the separate incremental
module. It checks all eight original test names.

Run `../check.sh joined-bench` for the 1,024 full-layout comparisons,
ordinary solve, one-credit and full-budget timings. For the buffer study,
apply [the candidate change](../oracle/baselines/small-lanes/size64.patch)
in a separate copy of this directory's parent. Each joined benchmark
leaves a `lane_timing` binary in its private build directory. Pass the
original and candidate executables, in that order, to
`python3 oracle/profile.py` from this directory. The
[results](../research.md#separate-buffer-experiment) include the control.
