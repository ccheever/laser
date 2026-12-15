# Rigid obstacle sources

The table is the interface plan. See [coverage](coverage.csv) for implemented rows.
Run `./check.sh` or `./check.sh bench` with LASER, LASER_LEAN_CHECK,
LASER_CACHE_DIR, CARGO_TARGET_DIR and RUST_TREE set. Use the game toolchain.
The benchmark compares the same stream of signed cell ranges and counts, in
alternating order, with identical checksums. Report paired elapsed times
and peak process memory. No shipping performance claim.

## Interface and ownership

Packed rows travel as borrowed u64 words. Floats occupy raw low bits.
Coordinates and lengths are fixed width. A Rust field or variant in a row
maps by declaration order unless the row specifies a different layout.
K runs synchronously and keeps no pointer across a return. The caller
owns input resources, storage loans and returned snapshots. Only the
revision may commit a receipt and charge the tick. An ordinary refusal
publishes no changes and restores the charge. A trap discards unpublished
work with charge unknown. Seeded faults deliberately break those rules
in development.

| Rust items, including reexports | K counterpart | Owner |
|---|---|---|
| Part, Window | co_part_cell, co_part_as_cell, SpaceBox3 | collide and spatial supply value types |
| Cells {first,last}, EMPTY, is_empty, count, names_apart, halves, halves_with | rg_cells, rg_empty, rg_merged, rg_admit | caller owns ranges, K owns count including high word, splits, sorted union and admission |
| Charge {Visits,Retained}, Budget {new,used,seeded} | rg_budget, rg_charge | tick owns limits, K accounts cumulative use and rollback |
| Fault, Faults {NONE,of} | rg_fault bit set, bit positions follow all Fault variants | caller supplies debug flags |
| SourceError {Window,Grid,Capacity,Unrepresentable,Provenance,Trajectory,PlanarSection}, Display | status and detail row, rg_error | K selects refusal and details, host presents text |
| Binding {collider,root,on,touches,friction,restitution}, meets | binding row, rg_meets | game owns registration |
| SourceMotion {Fixed,Advance,Jump}, Endpoint {Start,End}, Reach {Path,Ends} | rg_motion tag, start/end poses, result windows | game owns saved poses, K normalizes frames and builds reaches |
| placement, check, relative, approach, approach_with, reach, reach_with | rg_motion operations | K owns temporary corners, roundoff and validation |
| Patch, words | RgPatch, rg_tile_patch, rg_facet, rg_alone | geometry owns ordered plane words |
| Feature {Vertex,Edge,Face}, PartFeature {ordinal,exposed}, FACE, Sided {Solid,Front,OneWay} | rg_feature and RG_FACE, geometry tags | geometry owns names and exposure |
| Across {part,piece,edge,patch,ghost}, Segment {face,ordinal,ends,corners,ghosts,patch}, Approach {bottom,descent,held,slop} | rg_across, rg_segment and approach row | copied results, caller releases |
| PartGeometry, pieces, sided, vertex, feature, patch, across, outline, bounds, supports, supports_with | rg_part operations on a geometry row | K constructs and queries private tile or facet data |
| Change {part,old,new}, moved, Moved {Shape,Faces,Adjacency} | rg_moved | revision publishes ordered differences |
| Heights {read,origin,spacing,min,max,height,set,set_with,version,pending,settle} | rg_height, grid and sample rows, rg_settle | game holds samples, K maintains canonical bits, tally and pending writes |
| TileEdits {of,revision,pending,settle}, TileWatch {observe,observe_with,compared,tallied} | rg_observe, rg_settle | game saves journal, watch holds last layer and counters locally |
| RigidTiles {layer,edits,watch,binding,motion}, RigidHeights {heights,binding,motion}, RigidSource {Receipt,binding,motion,revise} | borrowed source rows, rg_revise | K decides validation, charges, provenance, dirty cells and commit |
| HeightReceipt, TileReceipt, Accepted {owner,planar,cells,list,extent,part}, TileReceipt::cells_with | receipt rows, rg_window, rg_list, rg_extent, rg_tile, rg_cell | step owns accepted snapshot, K decides read requests and delivery order |
| source_digest main and source_digest_wasm::source_digest | rg_digest | script owns input fixtures and K accumulates results |

Rust's Data derivations, callbacks and page handles are integration boundaries.
