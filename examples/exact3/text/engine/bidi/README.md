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
| sequence::resolve | te_seq_collect, te_seq_mate, te_seq_poll, te_seq_run, te_seq_scatter | One reusable sequence table per resolution. The resolver gathers and scatters in active order. |
| CssLineBreakConfig {white_space, line_break, word_break, overflow_wrap, lang}, Default, From | TeCssLineBreakConfig, te_css_config | Copy policy by value. Caller owns styles and language identities. |
| BreakKind {Soft, Forced, Emergency, End}, CssBreak {byte, kind, after_lookahead, state} | TeBreakEntry tags 0 through 3 and TeBreakState rows | Break owner retains both history rows. |
| css_breaks, tailored | te_css_breaks, te_tailored | Borrow text and word offsets. Caller answers segmentation requests. |
| for_flow | te_for_flow, te_css_project, te_css_restore | Job owns visible byte projection, language runs, hanging places and restored breaks. Shaper owns external word service. |

## Lifetime and boundary

The shared TeParagraph, TeVisualLine and TeCssBreak descriptors describe
the logical results. The owner ABI exposes the corresponding columns
through checked reads. It does not pass records containing Rust pointers.
TeDirectionOwner holds the schedule, rows, stack, visual arrays and cursor.
TeCssOwner holds the source cells and styles, projection map, tokens,
segment spans, word offsets, restart snapshots and output. A single outstanding segmentation generation
matches each reply. Every poll borrows its input anew. The caller must
supply the same immutable paragraph. Dropping the generated session releases
its slot and the job's arenas, including unpublished work.

Rust drives async polling, passes the shaper's provider and version strings
through, lends the UTF-8 exported by K to the grapheme and shaper APIs
and copies published rows to the original typed fields. The adapter is for the stock
API's valid inputs. It unwraps binding failures. Generated bindings limit
slice lengths to i32::MAX. ABI conversion takes extra linear work outside
the K charge count. The adapter uses stock interfaces in the group test
and the parent replacements in the full join.

## Reproduction

Set RUST_TREE to the pinned stock checkout and use the tools and caches
described above. Run `./check.sh` for the full comparison or
`env -u RUST_TREE ./check.sh k` to build both targets and both owners
without any Rust source tree. The parent provides the shared modules
listed in [coverage.csv](coverage.csv). This check compares all three
vendored base files with the newest published snapshot by content.
The parent's isolated engine copy lacks the snapshot directory, so in
that environment it compares the same bytes by SHA-256 from
[oracle/base.json](oracle/base.json).

The full check records fresh vectors, compares the stored bytes, runs
the three K test arms, verifies both targets, runs Wasm and tests 52
targeted faults. Then it stages the native libraries, runs the original
suites and checks owner cancellation. The additional comparison includes
one million seeded inputs per text API, malformed UTF-8 at the byte
boundary, and panic behavior on invalid bases and visual ranges.
A separate fault build skips one native call at a time, replaces each
successful return with an error and perturbs selected successful values.
The driver requires a failing test and a marker from that exact fault.

The command writes `$CARGO_TARGET_DIR/exact-text-bidi/evidence.json`.
The committed [evidence.json](evidence.json) is a snapshot of a full run.
For the separate five-edit sample per implementation file run
`TMPDIR="$CARGO_TARGET_DIR/exact-text-bidi" python3 oracle/sweep.py 5`
after the full check with kmutate on PATH. Narrow it by appending file
stems. Generated code, vectors and workspaces stay in scratch.

Scaffolding excludes the parent harness and generated bindings. There
are 288 Rust recorder lines, 353 Rust adapter lines, 237 owner probe
lines, 200 Rust lines for generated and fault cases, 19 benchmark lines,
354 K replay lines, 650 Python driver lines, 17 JavaScript lines and
11 shell lines.

`./check.sh bench` times 256 mixed-direction paragraphs and visual lines
per process. It alternates optimized Rust and K with a second Rust control,
checks the output checksum and writes `bench.json` beside the scratch
evidence. The last [measurement](bench.json) includes the ABI copies.
See [research.md](research.md) for interpretation.
