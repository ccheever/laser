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
| Alignment::extent, offset, box_offset | root extent, te_alignment_offset, TeInkBank.offset | Reader borrows resolved groups |
| extents, STEPS_PER_CHARGE | te_font_extent, TE_PAINT_STEPS | Pure metrics and 128 transitions per charged poll |
| Ends, PaintJob::find_ends | TeEndCursor, te_end_open/read/trim/tick/finish | Cursor owns trim and charge progress, flow owner supplies cells |
| CachedRunSlices, SimpleLtrSlice {ink_end, base, runs}, check_simple_ltr | TePaintSpan, TeSimpleLtrSlice, te_check_simple_ltr | Candidate owns validated run spans, prepared core retains glyphs |
| simple_ltr_line_range, PaintJob::try_paint_simple_ltr | te_simple_range, te_simple_emit | Candidate stages metrics and glyphs until budget permits publication |
| PaintJob::new, tab_offset, synchronous, poll, test steps, Drop | TePaintJob, te_paint_open, te_paint_step, te_paint_release | K owns progress, trim publication and glyph chains. Rust stores typed slots and shapes |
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

The five portable modules in join.txt operate on one writer per
slice. The host builds TeInkBank separately from the shared files and
ink.lsrk. The same modules are present in the lead's joint build.
The original Rust tests execute both portable entries and native
owner methods. Rust keeps the external prepared and shaper payloads,
typed slot storage and final line buffers. See [NOTES.md](NOTES.md)
for the precise requests to their owners.

| Shared module | Use in paint |
|---|---|
| flow, columns, levels | Store a line window and find cluster positions, source ranges, styles and levels |
| prepared_refs, paint_state | Retain one private projection and consume or cancel the trim |
| breaks, discretionary | Select a soft break and look up a spaced hyphen by end |
| runs, safety | Track visited run ranges, inline boxes and safety words at the clip boundaries |
| shape_wait, placements | Check shape delivery and seal the output ID span |
| alignment_map, piece_map | Resolve box shifts, dense member IDs and distinct descendant fragments |

session.lsrk also exercises the engine-internal four-span design with
a borrowed core and tickets across polls. That isolated exercise
does not stand in for the native integration.

## Fault records

The normal gate checks the hashes of the sampled programs and the
recorded Rust answers. To record an edited file run
`python3 oracle/sweep.py NAME` with TMPDIR set to a scratch directory.
Use the stem alone. The first stage builds the fixed replay for Wasm
and runs it with Node. A surviving variant also faces the native
test runner. The bound is 40 faults and two workers. After adding
a focused test in oracle/guards, `python3 oracle/refute.py NAME`
checks only the survivors of that seed, verifying the original
positions. Both the original and supplemental results are kept.
The historical samples for the unedited end walk and session retain
their original compiler and joined program digests.

The runtime gate records a stock test for each required entry.
It fails that test by skipping the dispatch and separately by
replacing the post-call status with an error. A third control runs
the untouched stock test after K succeeds, bypassing the normal
return marker. It must succeed as Rust and fail the provenance
check. This last substitution operates at the test-result boundary.
It does not reimplement every internal Rust operation at the K ABI.

## Scaffolding size

The Rust fragments under oracle/adapter occupy 1,358 lines. Other
Python, Rust and K sources under oracle occupy 2,502 lines, including
the stage edits, reference probes, replay tests, generated input
drivers and measurements. These physical counts exclude generated
bindings, vectors, manifests and recordings. None count as ported code.
