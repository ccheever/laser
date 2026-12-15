# Grid geometry

These two modules expose crate-private operations. The frame owns all
returned geometry and any slots it references. Style, calc, tree and
constraint inputs are synchronous loans. No fragment holds, publication
rights or budget credits pass into these helpers. K owns local drafts,
the traversal limits, rounding, saturation and diagnostic order. Only
a successful constructor publishes its fields. A failed operation
discards its draft and a trap discards the call with unknown charge.

## Interface map

| Rust item | K counterpart | State |
|---|---|---|
| as_self | gd_as_self | AlignItems to AlignSelf value |
| resolve_alignment | gd_resolve_alignment | GdAlignment by value |
| ContentAlign, From JustifyContent, From AlignContent | GD_CONTENT_* tags, gd_justify_content, gd_align_content | Start through Stretch in plan order |
| sides, logical_sides, logical_edges | gd_sides, gd_logical_sides, gd_logical_edges | LaLayoutSides and a TRBL permutation for any Copy payload |
| logical_size, physical_size, physical_offset | gd_logical_size, gd_physical_size, gd_physical_offset | Axis pair, LaLayoutSize and LaLayoutPoint |
| union, border_box | gd_union, gd_border_box | LaLayoutRect by value |
| BoxGeometry, new | GdBoxGeometry, gd_box_geometry_new | Frame owns writing, padding, border, start, edges, basis, definite_block, ratio_minimum, limits, available, env, align and private ratio, ignore_own_size and ratio_edges |
| clamp, transfer, set_ratio_size | gd_box_geometry_clamp, gd_box_geometry_transfer, gd_box_geometry_set_ratio_size | Only set_ratio_size edits basis and ratio_minimum |
| cyclic_baseline, item_alignment | gd_geo_cyclic, gd_cyclic_baseline, gd_geo_align, gd_pick_alignment, gd_item_alignment | Boolean and GdAlignment |
| ItemGeometry, new | GdItemGeometry, gd_item_geometry_new | Frame owns align, safe, margin, constraint space, origin, size, fit_inline |
| ratio_block_size, baseline, offset | gd_item_geometry_ratio_block_size, gd_item_geometry_baseline, gd_item_geometry_offset | Optional size, optional baseline with last flag and i64 origin adjustment |
| box_edges, resolve_fit_inline_width | gd_box_edges, gd_resolve_fit_inline_width | Resolved units or first diagnostic |
| apply_container_inline_keywords, clamp_stretch | gd_apply_container_inline_keywords, gd_clamp_stretch | LaMinMaxSizes and a fallible border size |
| row_dependent_ratio, non_scrolling_overflow | gd_ratio_depends, gd_non_scrolling, gd_row_dependent_ratio, gd_non_scrolling_overflow | Boolean |
| natural_grid_item, natural_box, min_h_unbounded, row_track_independent | gd_natural_grid_item, gd_natural_walk, gd_natural_decide, gd_min_h_unbounded, gd_row_check, gd_row_track_independent | K owns depth, remaining child count and track traversal. Tree retains every node. |

## Runtime boundary

The seven files in [SOURCES](SOURCES) follow the shared grid join order.
The file live.lsrk connects style projections and API calculation tables
to the same routines used by the grid groups. A geometry frame borrows
the style and tree. Its K drafts hold candidate values until success.
In the Rust test overlay, the adapter stores the published return values
in the original Rust field layout. Private helpers run inside the public
operations. See [coverage.csv](coverage.csv) and [NOTES.md](NOTES.md).

The host supplies tree facts and API replies for requested nodes.
K selects each child, reserves all siblings against 64 credits, and
checks the 12-level limit. In the streaming adapter each new node extends
the prefix of visits. K reconstructs the bounded stack from that prefix.
The direct K interface can also walk a contiguous tree projection once.
Packing the input uses temporary Rust vectors. The K solver borrows their
slices for one call and never retains a pointer across a return.

The runtime takes projected fields for item alignment, overflow and
ratio dependency. Replay also feeds the valid cases to the three K
convenience functions taking whole LaBoxStyle records. These extra
entry points have rung 2 evidence. The projected forms run in the
native overlay. Rust tests retain ownership of their API fixtures.

An empty reply represents a panic. This includes invalid axes, missing
calculation IDs and signed offset overflow with debug assertions.
K preserves the order of fallible lookups, including skipped operands
of MinLength. Counts entering the ABI are checked for u32 fit. An
oversized axis uses an invalid sentinel so K can still return an
earlier padding error. The adapter restores the panic class. Its
private assertion message differs from a Rust index panic.

The direct Rust harvest runs optimized with overflow checks off. Its
point results also enter operation 10 with the debug flag clear. This
covers wrapping both coordinate flips before narrowing to i32. The
Cargo capture supplies the checked cases with the flag set. See
[AUDIT-RESPONSE.md](AUDIT-RESPONSE.md) for the ratio-clamp and
coordinate regression cases.

## Reproduction

Use the environment in the grid plan with LASER, LASER_LEAN_CHECK,
LASER_CACHE_DIR, CARGO_TARGET_DIR, RUST_TREE, EXACT3_PIN, K_PIN and
RUSTUP_TOOLCHAIN=1.100.1. Run from this group with Python 3, Node
and Cargo available. Outputs below are relative to
`$CARGO_TARGET_DIR/geometry-results`. No check rewrites a tracked
file. The [committed evidence](evidence.json) and benchmark summaries
are reviewed snapshots of those outputs.

* `./check.sh` rebuilds the native library, verifies the private helper
  probes and runs the full capture, replay, mutation and integration
  checks. It writes `evidence.json` in the output directory. The top
  level retains the lead's helper results. The full harness has its
  own commands and counts under `full`. The final test substitutes the
  correct Rust answers for each native operation in turn and requires
  the missing native call to be detected.
* `./check.sh build` stages the ABI for the grid lead without a Rust
  source dependency and builds Wasm. `./check.sh bench` saves paired samples
  in `oracle/` for alignment and a solve with both modules replaced.
* `./check.sh walk-bench` compares the natural-height item decision on
  eight trees, using both default hints and forced unproven hints. The
  second case includes the transfer of each requested node.
* `./check.sh refresh` writes candidate vectors in `oracle/full/vectors.bin.gz`
  under the output directory. Ordinary runs compare their decompressed bytes with a fresh
  Rust capture. `bash oracle/full/sample.sh` runs the supplemental
  kmutate sample separately. It checks 40 faults per production file
  against both vector sets and compares any survivors to the reasons
  in [mutation-survivors.tsv](mutation-survivors.tsv).

The existing helper harvest includes the original 449 style vectors.
It retains a private Rust probe for the exact remaining child credit.
The full harness removes both modules in its integration copy and runs
the original grid and block tests. It captures the same interfaces in
a different scratch copy using the original implementations.

## Accounting

The brief lists 1,094 lines. The pinned files and the grid inventory
count 1,092 lines, 992 for geometry.rs and 100 for style.rs. Both rows
are complete at rung 3. No Rust test files were assigned to this group.

There are 1,139 lines of group production K. The Rust adapters contain
1,295 lines across the two adapter directories, including capture-only
branches. The remaining harness has 3,400 lines of K, Rust, Python,
JavaScript and shell, including check.sh and the benchmark. These are
newline counts excluding vectors, mutation data and generated bindings.
The harness and adapters contribute no ported lines.
