# Painting a line

Run `./check.sh` with the environment in the lane brief, or set RUST_TREE,
LASER, LASER_LEAN_CHECK, K_PIN, CARGO_TARGET_DIR and LASER_CACHE_DIR.
The common engine harness works on copies under TMPDIR. The interfaces
below are the target. [Coverage](coverage.csv) records landed behavior,
including the Rust work that still runs. All items are internal to the crate.

| Rust surface | K counterpart | Owner |
|---|---|---|
| pieces::Leaf and variants | TeLeaf, tag in declaration order | Visual walk lends one leaf and source identity |
| Pieces::default, observe, attachment, sets_baseline | TePieces, te_piece_observe, te_piece_attachment, te_piece_sets | Candidate owns ordered members and box index |
| Pieces::place, fragment, descendant, leaf | te_piece_place, te_fragment, te_piece_descendant, te_piece_leaf | Each member owns its intervals, runs and descendant identities |
| Pieces::next, retire | te_pieces_step, release candidate tables | Candidate transfers rectangles in order, layout takes retirement |
| alignment::Extent {above, below} | TeExtent, te_extent | Group owns its extent and largest anchored child |
| Attachment, default | TeAttachment | Slot or closed group retains the group ID and relative shift |
| Alignment::new, step, shifted | te_alignment_open, te_alignment_step, shifted | Candidate owns opening stack, groups, phase and cursor |
| Alignment::extent, offset, box_offset | root extent, te_alignment_offset, te_alignment_box | Reader borrows resolved groups |
| extents, STEPS_PER_CHARGE | te_font_extent, TE_PAINT_STEPS | Pure metrics and 128 transitions per charged poll |
| Ends, PaintJob::find_ends | TeEndCursor, te_end_open/read/trim/tick/finish | Cursor owns trim and charge progress, flow owner supplies cells |
| CachedRunSlices, SimpleLtrSlice {ink_end, base, runs}, check_simple_ltr | TeSimpleLtrSlice, te_check_simple_ltr | Candidate owns validated run spans, prepared core retains glyphs |
| simple_ltr_line_range, PaintJob::try_paint_simple_ltr | te_simple_range, te_simple_emit | Candidate stages metrics and glyphs until budget permits publication |
| PaintJob::new, tab_offset, synchronous, poll, test steps, Drop | TePaintJob, te_paint_open, te_paint_step, te_paint_cancel | Job owns unpublished slots, counters, isolated shapes and output |
| Prepared::paint | synchronous drive of te_paint_step | Selection borrows prepared inputs and accepts one line |
| paint/tests.rs | unchanged Rust tests through the adapter | Test owner keeps counters and deliberate violations |

Use the lead's join order and the paths in join.txt. Cells are validated
projections, byte and cell offsets are u32, and layout units are i32 at
64 per pixel. A successful result transfers only the published span.
Refused or cancelled jobs must discard private work. The provider owns
the shaper and prepared payloads. No borrow survives suspension.

Initial scaffolding has 93 Rust probe lines and 57 Rust adapter lines.
Neither contributes to coverage. The lead's inventory counts a terminal
empty line in each file, so its total is six higher than physical lines.
