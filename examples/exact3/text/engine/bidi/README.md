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
| resolve, resume, resolve_steps | te_resolve, te_resume, te_bidi_scan, te_bidi_page, te_bidi_poll | Borrow immutable UTF-8 across polls. Session owns first-strong links, explicit stack, active indices, runs and output. |
| Paragraph.level, compact | te_bidi_level, te_bidi_compact | Read or retire result columns. Absent levels use 255. |
| Paragraph.line, line_with_base, VisualLine {levels, order} | TeDirectionOwner.line_begin, te_visual_step, copy_line | K stages reset levels and line-relative indices. The ABI restores the absolute origin on publication. |
| VisualOrder.new, with_paint_positions, with_trailing_places, with_kept_spaces, step | te_visual_begin, te_visual_index, te_visual_step | One job owns paint policy, cursor, seek cache and scratch. |
| sequence::resolve | te_seq_collect, te_seq_mate, te_seq_poll, te_seq_run, te_seq_scatter | One reusable sequence table per resolution. The resolver gathers and scatters in active order. |
| CssLineBreakConfig {white_space, line_break, word_break, overflow_wrap, lang}, Default, From | TeCssLineBreakConfig, te_css_config | Copy policy by value. Caller owns styles and language identities. |
| BreakKind {Soft, Forced, Emergency, End}, CssBreak {byte, kind, after_lookahead, state} | TeBreakEntry tags 0 through 3 and TeBreakState rows | Break owner retains both history rows. |
| css_breaks, tailored | te_css_breaks, te_tailored, te_stream_read | Borrow text and word offsets. Caller answers segmentation requests. |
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
and copies published rows to the original typed fields. The generated ABI caps each loan at i32::MAX.
The adapter uses 1 MiB direction loans, 64 KiB CSS loans and 256-row
direction reads. ASCII direction loans align to work blocks. Other text
loans end at scalar boundaries. Short CSS inputs use the materialized
path through 16 bytes. The stream has separate token and grapheme cursors
so an unbounded run of marks can be read ahead of the current break.
Direct CSS calculates word membership and both histories in K.

Absolute visual coordinates can cross 2^32. A mixed-direction paragraph,
a visual line, or a projected Flow that needs more than i32::MAX rows
in one native arena remains outside the tested capacity. A provider
word table has the same arena limit. Flow cell starts and source offsets
follow the shared u32 representation. See [BLOCKERS.md](BLOCKERS.md).

## Scaffolding

Excluding parent files and generated bindings, this directory contains
427 lines of Rust adapter code and 1045 other Rust harness lines.
The checks use 612 K test lines, 1067 Python lines,
37 JavaScript lines and 11 shell lines.
These counts are excluded from coverage.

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

The full check compares fresh and committed Rust recordings, runs K on
the three test arms and Wasm, and verifies both targets. It also compares
the original and staged suites, checks cancellation and allocation
refusal, compares a million generated inputs per entry, and tests invalid
UTF-8. A 4 GiB probe streams repeated loans into one compact ASCII job.
The separate negative build skips calls, substitutes refusals and changes
successful returns one entry at a time. A missing marker or a passing
caller test fails that stage. A second pass substitutes a recorded return for each corrupted
binding. Two more substitutions compute the answer directly in Rust. The optional full Unicode fixtures require EXACT_UCD_DIR.

The command writes $CARGO_TARGET_DIR/exact-text-bidi/evidence.json.
The committed evidence.json is a snapshot. For fixed-vector replay alone
run ./check.sh test. The full run verifies mutation-provenance.json against
the compiler and file contents. To refresh a changed file, for example
visual.lsrk, set TMPDIR to an existing scratch directory, then run
`python3 oracle/sweep.py 40 visual` with kmutate on PATH. The fast stage
uses only that file's vectors and the boundary tests. If a mutant passes
Wasm it gets the native and Pilot replay. Session files use generated
owner libraries with dev and optimized builds. The initial outcomes stay
in mutation-sample.tsv. The follow-ups run through guard_faults.py,
owner_guards.rs and termination.mjs. The optional
`python3 oracle/owner_recheck.py direction css scarce` replays only the
owner survivors against the extra tests after a full build. The normal
check runs only the unchanged allocation control and the new tests.

`./check.sh bench` times 256 mixed-direction paragraphs and visual lines
per process. It alternates optimized Rust and K with a second Rust control,
checks the output checksum and writes `bench.json` beside the scratch
evidence. The last [measurement](bench.json) includes the ABI copies.
See [research.md](research.md) for interpretation.
