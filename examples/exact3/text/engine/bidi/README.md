# Directional analysis and CSS line breaks

Run `./check.sh` from this directory with LASER, LASER_LEAN_CHECK,
LASER_CACHE_DIR, CARGO_TARGET_DIR, K_PIN and RUST_TREE set as in
[PORTING.md](../../../PORTING.md). Run `./check.sh bench` for the paired
baseline. The stock tests and vector recorders run in disposable copies.
The table describes the target interface. See [coverage.csv](coverage.csv)
for implemented portions and remaining host work.

| Rust surface | K counterpart | State and lifetime |
| --- | --- | --- |
| controls | te_controls | Two packed control strings by value. Rust supplies static str views. |
| Checkpoint {byte, base, strong, level, resolved}, compatible | TeCheckpoint, te_checkpoint_compatible | Owned snapshot, independent of source lifetime. Byte does not enter equality for restart. |
| Paragraph {base, original, classes, levels, checkpoints} | TeParagraph and aligned TeLevelRow and TeCheckpoint tables | Resolution owns unpublished rows until completion. The result owner retains published rows. |
| resolve, resume, resolve_steps | te_resolve, te_resume, te_bidi_poll | Borrow immutable UTF-8 across polls. Session owns first-strong links, explicit stack, active indices, runs and output. |
| Paragraph.level, compact | te_bidi_level, te_bidi_compact | Read or retire result columns. Absent levels use 255. |
| Paragraph.line, line_with_base, VisualLine {levels, order} | te_visual_step, TeVisualLine | Visual job stages reset levels and absolute indices, publishes both on completion. |
| VisualOrder.new, with_paint_positions, with_trailing_places, with_kept_spaces, step | te_visual_begin, te_visual_index, te_visual_step | One job owns paint policy, cursor, seek cache and scratch. |
| sequence::resolve | te_seq_visit, te_seq_run | One reusable sequence table per resolution. The resolver gathers and scatters in active order. |
| CssLineBreakConfig {white_space, line_break, word_break, overflow_wrap, lang}, Default, From | TeCssLineBreakConfig, te_css_config | Copy policy by value. Caller owns styles and language identities. |
| BreakKind {Soft, Forced, Emergency, End}, CssBreak {byte, kind, after_lookahead, state} | TeBreakKind tags 0 through 3 and TeCssBreak | Break owner retains both history rows. |
| css_breaks, tailored | te_css_breaks, te_tailored | Borrow text and word offsets. Caller answers segmentation requests. |
| for_flow | te_for_flow, te_css_project, te_css_restore | Job owns visible byte projection, language runs, hanging places and restored breaks. Shaper owns external word service. |

Dropping a pending owner discards private rows. Layout retains its release
handle. Typed Rust containers presented to existing callers are ABI copies.
Scaffolding at handoff comprised 108 Rust recorder lines, 118 Rust adapter
lines and 95 staging lines. Generated bindings stay in scratch.

The benchmark workload is repeated mixed-direction paragraph resolution
and visual ordering. Compare paired optimized process times and peak RSS
with identical input and result checks, alternating launch order. Record
raw samples without treating time as an acceptance gate.
