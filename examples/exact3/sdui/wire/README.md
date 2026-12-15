# SDUI wire in Laser K

Experimental port at the pins in ../../PORTING.md. The table specifies
the joined K interface. See coverage.csv for implementation status.
All names below have an sw_ prefix in K (SW_ for constants). Type names
denote data representations. Tags and fields follow the Rust declarations
including all variants. WireError codes are one-based in declaration order,
zero means success. Name lookup uses 255 for absence.

| Rust public items | K counterpart and owner |
|---|---|
| lib modules and reexports | Fixed join order supplies one namespace to K consumers. |
| Profile, magic, max_depth, MAGIC_X3RS, MAGIC_X3WD, WIRE_VERSION, MAX_DEPTH_FIRST_PARTY, MAX_DEPTH_SANDBOXED | sandbox bool, magic, max_depth and corresponding constants. K selects the header and limits. |
| WireError, NodeKind, from_tag, is_first_party_only, is_reserved_unrendered | Numeric status and tags, kind_tag, first_only, reserved. No retained state. |
| Frame, WireNode, NodeAttr, NodeAction | Preorder u64 fields, list counts and text/blob spans. K encoder borrows this representation. K decoder owns cursor, charges and publication. |
| compute_skeleton_id, encode_frame, try_encode_frame, decode_x3rs, decode_x3wd, MAX_EVENT_PAYLOAD_BYTES, MAX_SLOT_DELTA_PATCHES | skeleton_id, encode (checked flag), decode (sandbox flag) and constants. Caller retains successful frame and budget across calls. |
| ScalarKind, UnaryOp, BinaryOp, MathFn, NumFmt, from_tag, from_name | Bounded tags, tag, math_name, fmt_name. K owns lookup. |
| canonical_f64, canonical_eq, format_number, format_canonical_json_number | canonical, equal, format, json_number. K owns scratch digits and output length. |
| ScalarValue, kind, eq, as_number, as_bool, to_display | Tagged bits or text span, value_equal, number, truth, display. K owns generated strings. |
| FormulaExpr, InterpPart, CellDef, StaticTable, CalcDef, SeriesDef, AssignOp, SeriesPoint | Indexed preorder fields, value and point arrays owned by K graph. |
| validate_expr, WidgetCellGraph, build, eval, recompute, last_turn_ops | validate, build, eval, recompute and graph counter. K validates definitions and charges evaluation. |
| cell_values, cell_value, calc_value, series_points, series_name | Indexed graph ranges. Caller reads only committed values. |
| WidgetGraphMutableState, cell_values, snapshot_mutable_state, restore_mutable_state, snapshot, migrate_from, set_cell, apply_assignments | K state copies and named snapshots, migrate, set_cell, assign. One K writer stages simultaneous changes and rolls back failed recomputation. |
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
| MathBox, validate_math_ast, encode_math_ast, decode_math_ast, MAX_MATH_DEPTH, MAX_MATH_NODES, MAX_MATH_BYTES | Indexed tree, math_validate, math_encode, math_decode. K owns traversal, bounds and spans. |
| GlyphMetrics, MathTextMeasurer, measure, ProportionalMathMeasurer, PositionedTextRun, MathRule, MathLayout, layout_math | K measure or supplied metrics, layout producing geometry, ordered run and point ranges. The host owns any custom glyph metrics. |
| DiagramLabelRun, encode_diagram_labels, decode_diagram_labels, DGL1_MAGIC, MAX_DIAGRAM_LABEL_RUNS | Label fields, diagram_encode, diagram_decode. K validates dimensions and text. |

The caller supplies input and storage and releases them after consumption.
K assigns indices, checks capacity and determines which prefixes are live.
Discard unpublished output on a trap. The charge on that path is unknown.
Rust in oracle/ is test scaffolding only. The shipping crate remains unchanged.

From this directory run `bash run.sh`, then in a sourced shell run
`cd "$LANE_ROOT/scratch" && python3 "$LANE_ROOT/laser/examples/exact3/sdui/wire/oracle/mutate.py"`.
Cargo.in isolates the unmodified crate and test paths. Cargo.lock comes
from pruning a scratch copy of the workspace lock with offline metadata.
