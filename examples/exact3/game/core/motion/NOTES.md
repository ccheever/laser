# Motion

Sampling calls use Rust's exact argument names and order, replacing only
the prefix with gc_sampling_. Use GC_SAMPLING_TEXT for the WGSL suffix.
The math generator and mix tokens live in vendor/math, namespaced on
expansion to keep the root join independent of other math users.

## Frames and looks

The keeper loans are distinct Slice[u64] stores for the published root,
pending batch and (only for the replay fault) prior batch. All extents
are u32 word counts. Start with gc_motion_header() words for root and
batch. Call gc_motion_init once. Use gc_motion_size and gc_motion_copy
when the surrounding frame root is shared, with fresh staging.

1. gc_motion_begin returns 2 for a full reread, 1 for changes only, 0
   for a short header. Begin again to cancel an incomplete read.
2. gc_motion_stage takes source 0 for each existing row on a full read,
   then 1 for changed rows and 2 for removals. For entities pass index,
   generation and empty key. For instances pass both scope words and the
   canonical key. Pass look id, optional-end presence and its tick.
   Zero succeeds. One rejects misuse. A larger value requests a new word
   extent for the batch. Preserve its prefix and retry that row.
3. gc_motion_seal returns the required root extent. Zero refuses.
   Finish reservation before publishing looks. gc_motion_publish takes
   the new serial and refuses short storage without installing any row.
   Retain the previous batch for the replay fault only if gc_motion_replay
   requests it. gc_motion_retain specifies which tails can be released.
4. gc_sim_looks_until returns a cursor or zero. Read a tick via
   gc_motion_end. Walk gc_motion_next while gc_motion_running. Cursors
   expire at publication. gc_sim_tracks_moving returns 0 asleep, 1 moving
   or 2 to request overlay values via gc_motion_view_until followed by
   gc_motion_overlay_moving. Pass selector GC_KEEP_DEADLINES for a keeper.

No shared types change is needed. The frame driver selects late staging
only for the ReadAfterPublication fault (6), as in present/publish.rs.

## Checked arithmetic

For native calls with arbitrary words use gc_sampling_accept_past before
gc_sampling_exact_track_past and gc_sampling_accept_fraction before
gc_sampling_exact_track_fraction. False signals a checked subtraction
underflow. The guards accept the early returns of the Rust shader even
when a later subtraction would have failed. A known started track and a
16-bit start phase respectively already satisfy these conditions.
For deadline tables the ABI refuses any slice length above u32::MAX.
Storage and key counts are checked before narrowing on both sides.

Each loan allows at most 4,294,967,295 words of eight bytes each.
A row-aligned extent can use at most 4,294,967,280 words. Native Rust
can describe larger allocations with usize. This portable layout shares
the u32 limit across backends, with lower physical limits on wasm32.
Stage returns 1 for an unrepresentable new extent. Seal returns 0.
Neither publishes the pending changes. Empty or short roots give
false for replay and running, zero for end and unchanged capacity for
retain. The header and links are opaque. Pass only buffers initialized
and maintained through these operations.
