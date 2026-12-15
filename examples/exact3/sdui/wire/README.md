# SDUI wire in Laser K

Experimental port at the pins recorded in evidence.json. The table specifies
the joined K interface. See coverage.csv for implementation status.
All names below have an sw_ prefix in K (SW_ for constants). Type names
denote data representations. Tags and fields follow the Rust declarations
including all variants. WireError codes are one-based in declaration order,
zero means success. Name lookup uses 255 for absence.

| Rust public items | K counterpart and owner |
|---|---|
| lib modules and reexports | Fixed join order supplies one namespace to K consumers. |
| Profile, magic, max_depth, MAGIC_X3RS, MAGIC_X3WD, WIRE_VERSION, MAX_DEPTH_FIRST_PARTY, MAX_DEPTH_SANDBOXED | sandbox bool, magic, max_depth and literal version 1. K selects the header and limits. |
| WireError, NodeKind, from_tag, is_first_party_only, is_reserved_unrendered | Numeric status and tags, kind_tag, first_only, reserved. No retained state. |
| Frame, WireNode, NodeAttr, NodeAction | Preorder u64 fields, list counts and text/blob spans. K encoder borrows this representation. K decoder owns cursor, charges and publication. |
| compute_skeleton_id, encode_frame, try_encode_frame, decode_x3rs, decode_x3wd, MAX_EVENT_PAYLOAD_BYTES, MAX_SLOT_DELTA_PATCHES | skeleton_id, encode (checked flag), decode (sandbox flag) and constants. Caller retains successful frame and budget across calls. |
| ScalarKind, UnaryOp, BinaryOp, MathFn, NumFmt, from_tag, from_name | Bounded tags, tag, math_name, fmt_name. K owns lookup. |
| canonical_f64, canonical_eq, format_number, format_canonical_json_number | canonical, equal, format, json_number. K owns scratch digits and output length. |
| ScalarValue, kind, eq, as_number, as_bool, to_display | Tagged bits or text span, value_equal, number, truth, display. K owns generated strings. |
| FormulaExpr, InterpPart, CellDef, StaticTable, CalcDef, SeriesDef, AssignOp, SeriesPoint | Indexed preorder fields, value and point arrays owned by K graph. |
| validate_expr, WidgetCellGraph, build, eval, recompute, last_turn_ops | check_expr, build, eval, recompute and graph counter via turn. K validates definitions and charges evaluation. |
| cell_values, cell_value, calc_value, series_points, series_name | Indexed graph ranges. Caller reads only committed values. |
| WidgetGraphMutableState, cell_values, snapshot_mutable_state, restore_mutable_state, snapshot, migrate_from, set_cell, apply_assignments | snapshot, saved, migrate, turn operation 19, assign. One K writer stages simultaneous changes and rolls back failed recomputation. |
| MAX_CELLS, MAX_CALCS, MAX_STRING_BYTES, MAX_EXPR_DEPTH, MAX_TABLES, MAX_TABLE_ROWS_TOTAL, MAX_SERIES, MAX_SERIES_POINTS_PER, MAX_SERIES_POINTS_TOTAL, MAX_COUNT_NODES, MAX_INTERP_BYTES, MAX_ASSIGNMENTS_PER_EVENT, MAX_EVAL_OPS_PER_TURN | Same constants or bounds enforced by K graph and codec. |
| StylePreset, is_empty, validate, pack, unpack, with_surface, with_tone, with_emphasis, with_padding, with_gap, with_align | Six byte fields, empty, pack, unpack and indexed field update. K checks before packing. |
| surface_from_name, tone_from_name, emphasis_from_name, spacing_from_name, align_from_name, SURFACE_NAMES, TONE_NAMES, EMPHASIS_NAMES, SPACING_NAMES, ALIGN_NAMES, STYLE_FIELD_NAMES | style_name by table, constant UTF-8 lists owned by K. |
| StylePresetTable, new, is_empty, len, intern, get_word, entries, encode, decode, SPT1_MAGIC, MAX_STYLE_PRESETS | Zero length and word storage, intern, get_word, style_encode, style_decode. K owns entries and one-based rule allocation. |
| SANDBOXED_RENDERED_KINDS, CANONICAL_WIDGET_NODE_KIND_NAMES, FIRST_PARTY_EXTRA_KINDS, WIRE_CONTAINER_KINDS, WIRE_CONTAINER_NAMES, RESERVED_UNRENDERED_TAGS, RESERVED_UNRENDERED_KIND_NAMES, CANONICAL_NUM_FMTS, CANONICAL_NUM_FMT_NAMES, NUM_FMT_ALIASES, CANONICAL_CHART_MARKS | K constant name lists and tag mappings. |
| node_kind_from_rendered_name, is_reserved_unrendered_kind_name, is_wire_container, is_wire_container_name, chart_mark_from_name | rendered, reserved_name, container, container_name, chart. |
| encode_widget_event_json, encode_length_prefixed_event, decode_length_prefixed_event | event_json, event_encode, event_decode. K owns escaping, lengths, duplicate and UTF-8 checks. |
| encode_stream_frame, encode_stream, StreamDecoder, PushStreamDecoder, PushChunkOutput | stream_frame repeated into a destination, stream state and per-call output ranges. K owns buffered payload and counters. |
| new, with_max_stream_bytes, with_max_frame_bytes, frames_decoded, saw_done, keepalives_received, push, finish, reset | stream_new, limit setters, counter fields, push, finish, reset. K latches errors and preserves persistent totals through reset. |
| MAX_STREAM_FRAMES, MAX_FIRST_PARTY_FRAME_BYTES, MAX_SANDBOXED_FRAME_BYTES, MAX_FIRST_PARTY_STREAM_BYTES, MAX_SANDBOXED_STREAM_BYTES, KEEPALIVE_PING | Profile caps and zero header in K. |
| MathBox, validate_math_ast, encode_math_ast, decode_math_ast, MAX_MATH_DEPTH, MAX_MATH_NODES, MAX_MATH_BYTES | Indexed tree, math_codec modes 2, 1, 0. K owns traversal, bounds and spans. |
| GlyphMetrics, MathTextMeasurer, measure, ProportionalMathMeasurer, PositionedTextRun, MathRule, MathLayout, layout_math | K measure or supplied metrics, layout and layout_in producing geometry, ordered run and point ranges. The host owns any custom glyph metrics. |
| DiagramLabelRun, encode_diagram_labels, decode_diagram_labels, DGL1_MAGIC, MAX_DIAGRAM_LABEL_RUNS | Label fields, math_codec with diagram set. K validates dimensions and text. |

The caller supplies input and storage and releases them after consumption.
K assigns indices, checks capacity and determines which prefixes are live.
Discard unpublished output on a trap. The charge on that path is unknown.
Rust in oracle/ is test scaffolding only. The shipping crate remains unchanged.

## Run

Run `./check.sh` from any checkout with `LASER`, `LASER_LEAN_CHECK`,
`LASER_CACHE_DIR`, `CARGO_TARGET_DIR` and `RUST_TREE` set. Use absolute
directories and tool paths. `RUST_TREE` contains the reference workspace,
including `sdui/wire`. Use the reference toolchain (Rust 1.100.1), cached
Cargo dependencies, a C compiler, Python 3 and Node. Both scratch
workspaces run locked and offline. Set `K_PIN` (or `LASER_PIN`) and
`EXACT3_PIN` to the revisions in use. The report records these and the
output of `rustc --version`. Build logs and scratch sources go under
`$CARGO_TARGET_DIR/sdui-wire`.

`./check.sh k-only` runs the full three-arm replay and Lean verification
without Cargo, a Rust source tree or vector generation. Join the paths
listed in `order` for production. The replay appends `oracle/replay.lsrk`,
`oracle/private.lsrk` and `oracle/committed.lsrk`. The latter contains
the committed Rust observations encoded as K byte strings.

1. Rebuild the Rust recorder and byte-compare its observations to
   decompressed `oracle/vectors.gz`. The scratch harvest redirects calls
   in a copy of every original case to recording delegates.
2. Regenerate K inputs in scratch and compare them byte for byte with
   committed K. Run all three arms. Require a named test failure for
   each of the 21 three-arm mutations, including N2, and the 28 audit
   mutations (Lean-checked native development build). A build failure
   does not count as a refusal in either set.
3. Verify and build the production module with Lean. Run the original
   Rust tests and additional native comparisons. Build the replay module
   for Wasm32 and invoke the exported groups from Node.
4. Build the separate integration workspace. Run the original wire tests
   by source path and the unchanged host tests over the adapter.
   `evidence.json` records commands, pins, counts, and the final outcome.
   See AUDIT-RESPONSE.md for the separate kmutate sweep.

`./check.sh bench` runs the separate skeleton ID workload and writes
`bench.json`. Its three pairs share input, process and allocator. The
reported memory high-water mark covers that process as a whole.

## Wasm stack

Use an **8 MiB stack** for the joined Wasm replay. Pass the linker options
as separate arguments, `--wasm-ld-arg -z --wasm-ld-arg stack-size=8388608`.
The default can trap in graph and stream tests or silently corrupt math
results. Replay uses a 1 MiB stream buffer and a separate 1 MiB zero
chunk, in addition to the production decoder's depth array, graph stacks
and layout scratch. The check exports and calls every local test in Node.

## Storage and failure

`order` is the production join list. The K files share the records
in `types.lsrk`. The vendored base and engine files in that list use
their own prefixes. A build excludes the replay driver and vectors.
Caller-owned backing storage makes the same interface usable from
native and Wasm. K owns cursor movement, live lengths and publication.
The caller reuses or frees the buffers when the last reader is done.

- A typed tape holds a tag, length, scalar, or span in each u64. A span
  has a u32 byte offset in the low word and a u32 length in the high
  word. Enum tags and fields are in the order written in
  `oracle/adapter/tape.rs`. Lists start with counts. Expressions use
  preorder. Pass the exact typed input prefix to the encoder. Input
  tapes represent constructed values, so their structure and span
  provenance are trusted. Checked encoding borrows the tape exclusively
  while traversing interpolation lists and restores their tags and counts
  before validation. Replay checks every input word after checked encoding,
  including rejected frames. Untrusted network bytes go to the decoders.
- `sw_decode` charges a mutable budget, also on a failed parse, and
  returns a word count and status. Keep the source bytes with successful
  tapes. `sw_encode` returns the byte count on success. A checked frame
  needs 18 stack slots. Raw fixture encoding can use one per field plus
  18. Stream mode 0 is finite first party, 1 finite sandboxed, 2 push.
  Keep the partial payload storage with its stream. Each output frame
  has a byte count and word count before its fields. Spans are relative
  to that frame. `sw_needs_storage` allows ping-only input without buffers.
- `sw_turn` operations 17 through 22 build, assign, set, migrate, evaluate
  and recompute respectively. Keep the definition tape and two committed
  prefixes. Word zero stores the operation count. Each cell and calculation
  takes a tag and payload. Each series has a count followed by x/y pairs.
  Allow 680 words and separate live string and work buffers. A new turn
  stages changes privately. On failure retain the previous state. Use
  a snapshot for standalone evaluation, which returns a single value.
  Named snapshots borrow names from definitions and strings from live
  storage. Mutable snapshots copy both prefixes for independent restore.
- `sw_layout` handles bounded trees. `sw_layout_in` also handles larger
  standalone trees using caller storage. Allow 12 slots per tape word
  plus 12 in each of the link, geometry and output arrays. A request
  pass yields text spans and font sizes in callback order. Supply triples
  of width, ascent and descent bits in that order, or pass no metrics
  for the built-in proportional measurer. The result starts with width,
  height, baseline and the run and rule counts. Runs precede rules.
  When a measurer returns NaN, the affected layout result is NaN with
  a platform-dependent sign and payload. We compare NaN results by class
  (both must be NaN). All other results must match bit for bit, including
  signed zeros and infinities. The recorder preserves input metric bits.

## Scope of the Rust bridge

The integration package links K without any original wire implementation.
Its scratch build extracts type and constant declarations, and converts
between typed tapes and Rust enums. It materializes owned vectors for
Rust callers, including borrowed graph accessors. The adapter passes the
private budget counters through accessors added to a scratch copy of
engine-wire. The reference tree is unchanged. The adapter uses std and
runtime calls even for the Rust preset methods declared const. It tests
runtime consumers and does not provide a const-evaluation or no_std build.

Rust constants in the integration fixture come from the reference
declarations. K has its own committed name tables, tag maps and bounds.
The name replay calls K for the canonical spellings and all 256 byte tags.

There are 3,318 harness lines including check.sh and Cargo.in, and 1,478
adapter lines including setup.py and the shared tape writer counted once.
These counts exclude locks, binary vectors, the 120 generated K vector
lines and generated bindings. None of this scaffolding contributes to
the source coverage totals.
