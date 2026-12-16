# Directional analysis and CSS line breaks

Run `./check.sh` from this directory with LASER, LASER_LEAN_CHECK,
LASER_CACHE_DIR, CARGO_TARGET_DIR, K_PIN and RUST_TREE set as in
[PORTING.md](../../../PORTING.md). Run `./check.sh bench` for the paired
baseline. The stock tests and vector recorders run in disposable copies.
[Coverage](coverage.csv) maps all three files to the implementations.
The parent supplies the pinned base, Unicode tables, shared records,
core and flow code. Use the same checkout for those sources.

| Rust surface | K counterpart | State and lifetime |
| --- | --- | --- |
| controls | te_controls | Two packed control strings by value. Rust supplies static str views. |
| Checkpoint {byte, base, strong, level, resolved}, compatible | TeCheckpoint, te_checkpoint_compatible | Owned snapshot, independent of source lifetime. Byte does not enter equality for restart. |
| Paragraph {base, original, classes, levels, checkpoints} | TeDirectionOwner, aligned TeLevelRow and TeCheckpoint tables | Resolution owns unpublished rows until completion. The result owner retains published rows. |
| resolve, resume, resolve_steps | te_resolve, te_resume, te_bidi_poll | Borrow immutable UTF-8 across polls. Session owns first-strong links, explicit stack, active indices, runs and output. |
| Paragraph.level, compact | te_bidi_level, te_bidi_compact | Read or retire result columns. Absent levels use 255. |
| Paragraph.line, line_with_base, VisualLine {levels, order} | TeDirectionOwner.line_begin, te_visual_step, copy_line | Visual job stages reset levels and absolute indices, publishes both on completion. |
| VisualOrder.new, with_paint_positions, with_trailing_places, with_kept_spaces, step | te_visual_begin, te_visual_index, te_visual_step | One job owns paint policy, cursor, seek cache and scratch. |
| sequence::resolve | te_seq_visit, te_seq_run | One reusable sequence table per resolution. The resolver gathers and scatters in active order. |
| CssLineBreakConfig {white_space, line_break, word_break, overflow_wrap, lang}, Default, From | TeCssLineBreakConfig, te_css_config | Copy policy by value. Caller owns styles and language identities. |
| BreakKind {Soft, Forced, Emergency, End}, CssBreak {byte, kind, after_lookahead, state} | TeBreakEntry tags 0 through 3 and TeBreakState rows | Break owner retains both history rows. |
| css_breaks, tailored | te_css_breaks, te_tailored | Borrow text and word offsets. Caller answers segmentation requests. |
| for_flow | te_for_flow, te_css_project, te_css_restore | Job owns visible byte projection, language runs, hanging places and restored breaks. Shaper owns external word service. |

## Lifetime and boundary

The shared TeParagraph, TeVisualLine and TeCssBreak descriptors describe
the logical results. The owner ABI exposes the corresponding columns
through checked reads. It does not pass records containing Rust pointers.
TeDirectionOwner holds the schedule, rows, stack, visual arrays and cursor.
TeCssOwner holds the source cells, projection map, tokens, word offsets,
restart snapshots and output. A single outstanding segmentation generation
matches each reply. Every poll borrows its input anew. The caller must
supply the same immutable paragraph. Dropping the generated session releases
its slot and the job's arenas, including unpublished work.

Rust drives async polling, passes the shaper's provider and version strings
through, mirrors visible cells for the grapheme and shaper APIs and copies
published rows to the original typed fields. The adapter is for the stock
API's valid inputs. It unwraps binding failures. Generated bindings limit
slice lengths to i32::MAX. ABI conversion takes extra linear work outside
the K charge count. The adapter uses stock interfaces in the group test
and the parent replacements in the full join.

## Reproduction

With the lane environment sourced, run `./check.sh`. Outside the lane,
set RUST_TREE to the stock checkout and use the pinned tools and caches
described above. The command records fresh vectors, compares the stored
bytes, runs three K test arms, verifies both targets, runs Wasm, tests
52 faults, stages native bindings and runs the original suites. It writes
[evidence.json](evidence.json). For the additional five-edit sample per
file run `TMPDIR="$LANE_ROOT/scratch/bidi" python3 oracle/sweep.py 5`
after a full check. Outside the lane use `$CARGO_TARGET_DIR/exact-text-bidi`
as TMPDIR. The sample needs kmutate on PATH.

Scaffolding totals exclude the parent harness and generated bindings.
There are 288 Rust recorder lines, 342 Rust adapter lines, 185 native
owner probe lines, 19 benchmark lines, 341 K replay lines, 457 Python
driver lines, 17 JavaScript lines and 14 shell lines. Generated bindings
stay in scratch.

`./check.sh bench` times 256 mixed-direction paragraphs and visual lines
per process. It alternates optimized Rust and K with a second Rust control,
checks the output checksum and records elapsed time and process peak RSS in
[bench.json](bench.json). See [research.md](research.md) for interpretation.
