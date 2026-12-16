# Painting a line

Run `./check.sh` with the environment in the lane brief, or set RUST_TREE,
LASER, LASER_LEAN_CHECK, K_PIN, CARGO_TARGET_DIR and LASER_CACHE_DIR.
The common engine harness works on copies under TMPDIR. The table maps the crate-private API and the intended ownership. [Coverage](coverage.csv) records landed behavior,
including the Rust work that still runs. All items are internal to the crate.

| Rust surface | K counterpart | Owner |
|---|---|---|
| pieces::Leaf and variants | TeLeaf, tag in declaration order | Visual walk lends one leaf and source identity |
| Pieces::default, observe, attachment, sets_baseline | TePaintPieces, te_piece_observe, te_piece_attachment, te_piece_sets | Candidate owns ordered members and box index |
| Pieces::place, fragment, descendant, leaf | te_piece_interval, te_piece_split, te_piece_descendant, te_piece_leaf | Each member owns its intervals, runs and descendant identities |
| Pieces::next, retire | te_pieces_step, release candidate tables | K orders rectangles, Rust passes the retirement list to layout |
| alignment::Extent {above, below} | te_extent and TePaintGroup | Group owns its extent and largest anchored child |
| Attachment, default | TeAttachment | Slot or closed group retains the group ID and relative shift |
| Alignment::new, step, shifted | te_alignment_open, te_alignment_step, TePaintAlignment | Candidate owns opening stack, groups, phase and cursor |
| Alignment::extent, offset, box_offset | root extent, te_alignment_offset, te_alignment_box | Reader borrows resolved groups |
| extents, STEPS_PER_CHARGE | te_font_extent, TE_PAINT_STEPS | Pure metrics and 128 transitions per charged poll |
| Ends, PaintJob::find_ends | TeEndCursor, te_end_open/read/trim/tick/finish | Cursor owns trim and charge progress, flow owner supplies cells |
| CachedRunSlices, SimpleLtrSlice {ink_end, base, runs}, check_simple_ltr | TePaintSpan, TeSimpleLtrSlice, te_check_simple_ltr | Candidate owns validated run spans, prepared core retains glyphs |
| simple_ltr_line_range, PaintJob::try_paint_simple_ltr | te_simple_range, te_simple_emit | Candidate stages metrics and glyphs until budget permits publication |
| PaintJob::new, tab_offset, synchronous, poll, test steps, Drop | TePaintJob, te_paint_open, te_paint_step, te_paint_release | K owns progress, Rust stores typed slots and shapes. Release in K is internal only |
| Prepared::paint | synchronous drive of te_paint_step | Selection borrows prepared inputs and accepts one line |
| paint/tests.rs | unchanged Rust tests through the adapter | Test owner keeps counters and deliberate violations |

Use the lead's join order and the paths in join.txt. Cells are validated
projections, byte and cell offsets are u32, and layout units are i32 at
64 per pixel. A successful result transfers only the published span.
Refused or cancelled jobs must discard private work. The provider owns
the shaper and prepared payloads. No borrow survives suspension.

## Running the checks

* `./check.sh` records from the pinned Rust copy, verifies both K
  targets, runs all three native test arms and executes Wasm. It then
  checks targeted faults, runtime calls, unchanged package tests,
  the dependent and optional release cases. It verifies the committed
  vectors and bounded mutation samples and tests the internal session.
  Read [evidence.json](evidence.json) only when `ok` is true.
* `./check.sh joined` builds all groups in GROUPS.tsv order. It links
  the current combined adapters and adds exact-text-typeset. The report
  is in `$TMPDIR/combined/joined.json` under the checker’s scratch root.
  This check runs independently of the lead's coverage inventory.
* `./check.sh bench` prints the section and full-layout paired samples.
  [Research](research.md) describes the inputs, controls and results.
  `./check.sh record` refreshes scratch vectors and `./check.sh test`
  replays them. Keep the committed byte streams under oracle/vectors
  in sync with recording. Never replace them with K answers.

## Where state lives

The portable join uses five source files in join.txt. The edited
slices have one writer per call. K updates live lengths, ordering,
capacity decisions and pending transitions. The staged Rust code owns
allocation, shaper objects, prepared loans, layout length callbacks,
typed glyphs, line construction and retirement. It also applies tab
and hyphen provider answers and performs the final glyph source clip.
No staged adapter is part of shipping Rust.

The separate session.lsrk in native.txt keeps the shared arena
operations inside one engine invocation. An append-only job ID owns
a core loan, trim cursor, charge balance, pending ticket and four
private spans. Publication seals all four before any reader sees them.
Release cancels pending work and drops the loan exactly once. See
[NOTES.md](NOTES.md) for the caller contract and remaining integration
requests. The Rust suite exercises only the portable path.

The group has 1,152 lines of Rust adapters, 292 lines of Rust probes,
124 lines of Rust benchmarks, 552 lines of K replay and private tests,
622 lines of Python and 26 lines of shell. The Python includes the
staging edits. These counts exclude the lead's harness, generated
bindings and the unchanged Rust bodies in staged builds. None earns
coverage. The lead counts a terminal empty line in each Rust file,
so its total is six higher than the physical line count in the brief.
