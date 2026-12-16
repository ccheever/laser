# Properties and text

Run `./check.sh` here in the pinned crate environment. It builds a
focused library from the production join, compares stock and integrated
Rust in private offline workspaces and writes [evidence.json](evidence.json).
The native and Wasm builds use the same declaration set. The test binary
also contains the recorded vectors and boundary probes.

- `./check.sh build` needs no Rust source. It verifies and builds both targets.
- `./check.sh imports` runs the sibling-module part of the gate alone. It records the results in [imports.json](imports.json).
- `./check.sh bench` records raw paired release timings and peak RSS for
  position fallback parsing and option labels in [baseline.json](baseline.json).
- `./check.sh combined` invokes the parent gate with the group selected.
  It also checks the other writers' ledgers. The parent invokes our
  focused K replay through `KS_JOINED_CHECK=1` in its disposable checkout.
- `python3 -B oracle/sweep.py props run` exercises one file with kmutate.
  Use the stem of any module in [SOURCES.txt](SOURCES.txt). Inputs and
  results stay under CARGO_TARGET_DIR. `python3 -B oracle/sweep.py record`
  collects a full set after checking original digests and survivor reasons.

See the [ledger](coverage.csv), [loan and publication rules](NOTES.md),
[findings](research.md) and [lead's shared interfaces](../EXPORTS.md).
The lead owns shared declarations, provider selection and the crate gate.
The result here applies only to the ten assigned paths.

## Public interface and ownership

| Rust surface | K counterpart | Owner and boundary |
|---|---|---|
| PropValue Str, Bool, Int, Float and From for &str, String, bool, i64, f64 | KsPropValue, KsText, ks_pt_read_value, ks_pt_shared_capacity, ks_pt_string | K validates tags, preserves integer and float bits, selects inline storage through 23 bytes and writes UTF-8. Rust constructs the public SmolStr and owns its actual shared lifetime. |
| PropValue kind, as_str, as_bool, as_int, as_float | ks_prop_value_kind, ks_prop_value_as_str, ks_prop_value_as_bool, ks_prop_value_as_int, ks_prop_value_as_float | K checks the typed read. Rust lends the actual string. ks_pt_retain and ks_pt_release exercise the K text owner separately. |
| PropList new, len, is_empty, clear, iter | KsPropList, KsPropEntry, ks_prop_list_new, ks_pt_prefix, ks_prop_list_len, ks_prop_list_is_empty, ks_prop_list_clear, ks_prop_list_iter, ks_pt_entry | K controls the live prefix and iteration order. Const construction and payload storage remain Rust. |
| PropList get, str, bool, contains, set, remove, heading, link | ks_pt_position, ks_pt_pool_write, ks_pt_update, ks_pt_heading, ks_pt_link and the typed reads | K selects every key and value slot, reuses holes and transfers displaced handles. The host lends Vec storage and converts between slots and typed references. |
| ControlKind, control_kind, default_control_size, is_option_node | ks_control_control_kind, ks_control_default_control_size, ks_control_default_size, ks_control_metric_lookup, ks_control_is_option_node | K classifies nodes and reads the schema metrics through box_controls. The host supplies the active column and property loans. |
| Choice and option_label | KsChoice, ks_control_choice_copy, ks_control_option_label | K preflights and copies both strings, preserving view and disabled. K collapses HTML whitespace. Rust provides public String storage. |
| control Range of, sanitize, shown and Progress of, fraction | KsRange, KsProgress, ks_range_of, ks_pt_sanitize, ks_progress_of, ks_pt_fraction | K selects numeric defaults, clamps and rounds. Rust raises the invalid-bounds panic K requests. |
| text_maxlength, limit_text | ks_control_text_maxlength, ks_control_limit_text, KsSpan | K counts UTF-16 units. The host supplies the platform limit and lends the exact returned UTF-8 range. |
| decorations Range clamped, Edit between, boundary | KsDecorationsRange, KsSpanEdit, ks_pt_clamp, ks_pt_edit, ks_pt_boundary | K compares scalar prefixes and suffixes, then moves UTF-16 boundaries. |
| Span, Decorations resolve, Resolved | KsDecorationSpan, KsDecorations, KsResolved, ks_decorations_reconcile, ks_decorations_resolve, ks_pt_copy_text | K selects survivors, order, original name indices and provisional state. The app owns the original record. The result receives independent names through caller-supplied output storage. |
| FromStyleRows from_style and from_rows for TextStyle and Paragraph | KsTextRows, KsParagraphRows, KsPropertySnapshot, KsRowValue, KsLineHeight, ks_from_style_rows_request, ks_from_style_rows_take, ks_from_style_rows_finish | K creates snapshots, calls ks_mono_from_style_rows and ks_style_props_row_projection through the shared selector, copies inherited font lists and calls ks_mono_resolve_rows. Rust invokes the consumer's FnOnce closure and converts schema values. |
| Monospace default and measure | KsMonospace, ks_monospace_new, ks_pt_default_font, ks_pt_run_offsets, ks_monospace_run, ks_pt_measure | K owns checked run offsets, whitespace, word splitting, wrapping, clamping, inline boxes, trimming and metrics. Rust supplies run loans and scratch. |
| AxisOffer, FontEdges, InlineBox, InlineEdges, Markup, MarkupAtoms, Paragraph, SymbolRequest, TextEdges, TextMetrics, TextRun, TextStyle | Borrowed schema data in the text and paragraph projections, KsSpan run table, sc_ascent and sc_trimmed | These schema reexports retain their public types. The caller holds backing text, markup and symbols. |
| FontFeatures and FontVariations | ks_pt_font, ks_pt_font_error, ks_pt_font_view, ks_pt_lookup, ks_pt_font_text, ks_pt_axes | The shared schema provider owns parsing, diagnostics, fixed pair limits, lookup, serialization and axis construction. The host lends the typed prefix and static diagnostic string. |
| SnapAlign and tests of ScrollSnapType, ScrollSnapAlign, TextDecorationLine and TouchAction | ks_pt_enum, ks_pt_name, ks_pt_flags, sc_axes, sc_mandatory, sc_along, sc_pans, sc_pinch | K selects spellings, axes and flags. Rust retains the typed enum, ALL slices and test registration. The five-line decoration module only imports tests. |

## Evidence boundaries

The fixed example captures Rust results, including the inherited row
request, masks and resulting image. The generated comparison uses a
seeded grammar and an independent map stream. At every update it compares
the displaced value, live order and payloads. Numeric results compare by
bits except generated NaNs, which compare by class. A rustc -O probe and
four real line measurements exercise mixed signed zeros. Reference math
uses libm 0.2.16 and records differences from the platform separately.

The binding audit runs the example once with tracing and once per binding
with its K call skipped. It requires a different result or failed process
for each. Unit-suite traces are separate. The fault harness runs isolated
renamed variants in batches, retaining an unmodified positive control.
Each batch must return a complete three-arm report with exactly the
expected failing tests. The sampled sweeps have a separate digest ledger.
A changed dependency can make an old sample historical even when its
target file has not changed.

## Scaffolding

The disposable overlay adds 333 Rust lines across style, schema and the
private build script, including the inlined choice, field, projection and
value forwards. The bridge and packer add 227 and 53 lines. The stock
example, reference helpers, grammar, math observer, label benchmark and
signed-zero probe use 876, 144, 420, 33, 26 and 9 Rust lines respectively.
The fixed example also uses the 40-line field packer. The Python overlay
installer takes 172 lines. Generated bindings, test harnesses and adapters
carry no source coverage.
