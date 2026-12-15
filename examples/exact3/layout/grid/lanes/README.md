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

The [waterfall sample](oracle/waterfall.csv) compares the original Rust
helper with the generated K call, including conversion of the occupancy
callback into a byte slice. Each of 15 alternating pairs runs 262,144
picks over 2, 4, 16 and 32 tracks. The Rust control repeats the original.
The median paired change was +264.47% with order statistics 4 and 12 of
+238.11% and +367.34%. The control moved −4.03%. Median whole-process
peak RSS was 2,490,368 bytes for Rust and 2,506,752 for K. The checksum
agreed. Keep Rust in production. The callback conversion and fixed-size
scratch buffer are candidates for a separate profile.
