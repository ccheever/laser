# Rigid obstacle sources

K computes terrain and tile geometry, contact features, rigid motion,
range traversal, edit journals, budget admission, receipt transitions
and the example digest. See [coverage](coverage.csv), [evidence](evidence.json)
and [the study notes](research.md).

## Reproduce

Run from this directory with the pinned game toolchain selected. Set
`RUST_TREE` to the Exact3 checkout, `CARGO_TARGET_DIR` and `LASER_CACHE_DIR`
to private build directories, and `LASER` and `LASER_LEAN_CHECK` to the
compiler and checker. The lane environment supplies these settings
and the Rust root defaults to `$LANE_ROOT/rust`. The compiler revision
comes from the rollout file `$KPORT/compiler-pin` or the compiler
checkout. For a detached binary set `LASER_COMMIT` to its build revision.
The full audit needs kmutate on PATH, clang, ar, Python 3.9+, Node,
rustc, and the locked Cargo dependencies available offline.

```sh
./check.sh
./check.sh bench
```

Both commands leave the checkout unchanged. Outputs go to
`$CARGO_TARGET_DIR/rigid-check`. The first command checks the regenerated
vectors and trace index byte for byte against the committed files and
writes a new `evidence.json` there after all checks pass. It runs
native64 and wasm32 verification, builds the native library, compares
the instrumented drivers, tests K on three arms, runs the wasm module
in Node, seeds faults, and runs both profiles of the original tests in
a scratch overlay. The second command writes paired count timings and
combined process memory to `bench.txt` in that scratch directory.
[The committed baseline](oracle/bench.txt) records a previous run.
The benchmark reads the child's peak RSS with wait4 and converts
Linux KiB or macOS bytes to bytes. The two commands share a scratch tree,
so run them in sequence.

To build K without a Rust checkout, run `./check.sh build`. It joins
the files in [modules](modules) and emits both the C ABI and a
freestanding wasm32 module. This mode needs no Cargo or rustc. For a shorter
iteration `./check.sh quick` reuses the harvested test vectors and skips
the trace, mutation checks and Cargo test suites. The full command runs
up to 12 automatic mutations per file. Use `./check.sh wide` for the
same checks with the default kmutate sample of up to 40 per file.
Both full variants write evidence. Each mutation runs in a copy with
its own K join, native ABI and replay of the committed vectors and guards.
The runner rejects unexplained survivors and unexpected timeouts.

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
| Charge {Visits,Retained}, Budget {new,used,seeded} | rg_budget, rg_charge, rg_flags | tick owns limits, K accounts cumulative use and rollback |
| Fault, Faults {NONE,of} | rg_seed, rg_flags, rg_fault bit set, bit positions follow all Fault variants | caller supplies debug flags |
| SourceError {Window,Grid,Capacity,Unrepresentable,Provenance,Trajectory,PlanarSection}, Display | status and detail row, rg_error | K selects refusal and details, host presents text |
| Binding {collider,root,on,touches,friction,restitution}, meets | binding row, rg_meets | game owns registration |
| SourceMotion {Fixed,Advance,Jump}, Endpoint {Start,End}, Reach {Path,Ends} | rg_motion tag, start/end poses, result windows | game owns saved poses, K normalizes frames and builds reaches |
| placement, check, relative, approach, approach_with, reach, reach_with | rg_motion operations | K owns temporary corners, roundoff and validation |
| Patch, words | RgPatch, rg_tile_patch, rg_facet, rg_alone | geometry owns ordered plane words |
| Feature {Vertex,Edge,Face}, PartFeature {ordinal,exposed}, FACE, Sided {Solid,Front,OneWay} | rg_feature and RG_FACE, geometry tags | geometry owns names and exposure |
| Across {part,piece,edge,patch,ghost}, Segment {face,ordinal,ends,corners,ghosts,patch}, Approach {bottom,descent,held,slop} | rg_across, rg_segment and approach row | copied results, caller releases |
| PartGeometry, pieces, sided, vertex, feature, patch, across, outline, bounds, supports, supports_with | rg_part operations on a geometry row | K constructs and queries private tile or facet data |
| Change {part,old,new}, moved, Moved {Shape,Faces,Adjacency} | rg_moved | revision publishes ordered differences |
| Heights {read,origin,spacing,min,max,height,set,set_with,version,pending,settle} | rg_sample, rg_height, grid and sample rows, rg_version, rg_settle | game holds samples, K maintains canonical bits, tally and pending writes |
| TileEdits {of,revision,pending,settle}, TileWatch {observe,observe_with,compared,tallied} | rg_chunk, rg_observe, rg_version, rg_settle | game saves journal, watch holds last layer and counters locally |
| RigidTiles {layer,edits,watch,binding,motion}, RigidHeights {heights,binding,motion}, RigidSource {Receipt,binding,motion,revise} | borrowed source rows, rg_revise, rg_accept, rg_prove, rg_dirty, rg_changed, rg_finish | K decides validation, charges, provenance, dirty cells and commit |
| HeightReceipt, TileReceipt, Accepted {owner,planar,cells,list,extent,part}, TileReceipt::cells_with | receipt rows, rg_window, rg_list, rg_extent, rg_tile, rg_cell | step owns accepted snapshot, K decides read requests and delivery order |
| source_digest main and source_digest_wasm::source_digest | rg_digest_line, rg_digest | script owns input fixtures and K accumulates results |

## State and storage boundary

* K uses a six-word grid, two words per range and a 44-word geometry
  result. An absent part has a zero-length row. Only the constructors
  populate geometry. `types.lsrk` holds the private shared records.
  `revision.lsrk` documents both the 17-word input and the tentative
  14-word result. These are internal, trusted ABI layouts. The adapter
  constructs the loans and translates Rust tags, coordinates and errors.
* The game owns source storage. K requests each initial sample, decides
  whether to publish or append, names the keys to fetch, computes journal
  offsets, watch counters and the tally, then selects the prefix to drain.
  The adapter retains the Rust dependency handles for Layer, PagedMap
  and Shared and the Rust Data derives. Those dependencies provide
  page allocation, snapshots, change enumeration and the save codec.
* K sets workspace sizes and active lengths through the protocol and
  owns fixed scratch, in-place heapsort, deduplication, merge cursors and
  the 9, 14 or debug 64 candidate keys per write. Rust supplies the
  backing Vec allocations for variable-length ABI rows and callback
  buffers and releases them on return. The adapter loops over the
  requests and copies the chosen rows to typed slots. Only a successful
  finish publishes the receipt before calling the change observer.
  On refusal the caller drops the provisional rows. A budget includes
  visits and retained bytes, independent of scratch allocation.
* The host projects plain saved fields, performs callback I/O and
  writes the native example text. Wasm returns the digest through the
  generated result slot. The ports use no Rust data extraction to build
  the K library. The fixed example fixtures are K code.

## Harness scope

[stage.py](oracle/adapter/stage.py) retains the pinned Rust declarations,
traits and test modules and replaces the rigid implementations in a
scratch workspace. No example, crate test or dependent test body is
edited for integration. Separate recording drivers redirect selected calls
to tracing traits and compare the records byte for byte. The committed
[case index](oracle/cases.json) gives vector count, event count and SHA-256
per integration case. Raw traces remain under
`$CARGO_TARGET_DIR/rigid-check/trace`. Each text vector starts with the
operation and two lengths in words, followed by input and expected output.
[replay.lsrk](oracle/replay.lsrk) consumes those words little endian.
[guards.lsrk](oracle/guards.lsrk) checks private protocol boundaries.

[refusals.rs](oracle/refusals.rs) runs six more tests against both libraries.
The cases combine malformed saves, overflow and competing errors.
The K boundary uses status values, including a separate code for
unrepresentable packed lengths. The adapter translates invalid states
back into the corresponding Rust panic. The implementation checks the
packed row count before converting a slice length or multiplying by its stride.

The full check compares each source row to the physical line count in the
selected Rust tree. [runtime.py](oracle/runtime.py) builds an additional
native replay and marks each local K function as it runs. It fails if any
function is missed. These entry marks are confined to a scratch copy of
the emitted C. The three-arm suite and Cargo use unmodified builds.

The implementation is 1,857 lines of K plus 1,766 vendored lines.
Scaffolding excluded from the port totals comprises 1,098 Rust adapter
lines and 48 staging lines, plus 2,449 lines of oracle drivers, checks,
replay and benchmark code directly under oracle/. Generated bindings,
captured data, shell entry point and documentation are separate.
