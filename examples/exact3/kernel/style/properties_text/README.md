# Properties and text

Run `./check.sh` here in the crate environment to rebuild,
compare and write evidence.json. Use `./check.sh build` for
the K-only production library. See [the ABI](NOTES.md) and
[the file ledger](coverage.csv). All entries below use the
`ks_pt_` prefix.

| Rust surface | K entry | Rust work still present |
|---|---|---|
| PropList get, str, bool, contains, set, remove, heading, link | position, update, heading, link | PropValue variants, typed access, conversions and SmolStr storage. List construction, iteration, len, is_empty and clear. |
| control_kind, default_control_size, is_option_node and option_label | control, size, option, label | Typed property reads, Choice and ControlKind carriers, lookup of the requested current metric and final string allocation |
| Range of, sanitize and shown, Progress of and fraction | range, sanitize, progress, fraction | Carriers, numeric field access and raising the requested clamp panic |
| text_maxlength and limit_text | maxlength, limit | Input type default, conversion to platform index and final borrow |
| decorations Range::clamped, Edit::between and boundary, Decorations::resolve | clamp, edit, boundary, resolve | Span, Decorations and Resolved own the names, text and output vector |
| Monospace::measure | measure | Default font, FromStyleRows from_style and from_rows, the TextStyle and Paragraph projection, TextRun and other schema carriers and scratch allocation |
| TextDecorationLine, ScrollSnapType, ScrollSnapAlign and TouchAction | enum, name, flags | Published enums, SnapAlign, ALL slices, static packed spelling storage and test modules |
| FontFeatures and FontVariations parse, check, get, css and from_axes where applicable | font, lookup, font_text, axes | Fixed typed arrays, returned borrows, feature error strings and public carriers |

The raw bindings take ordinary scalar and slice arguments. The
generated comparison shares the bridge and packer used by the
integrated build, while stock answers come from the original
methods. It records positive and negative outcomes per entry.
For numeric and text functions with no parse failure this means
the two sides of a branch, such as a positive displayed value,
a stepped range, an edit, a baseline or a nonempty label.

All non-NaN results compare by bits, including the sign of
zero. Generated arithmetic compares NaNs by class. The reference
uses libm 0.2.16 for round and floor, with a separate count of
differences from native platform operations. The map comparison
uses a second stream with the same seed. At every step it checks
the previous payload, the key order and every live value. These
state transitions do not inflate the grammar entry count.

The adapter uses 35 added lines in the four style source
modules, one module declaration, 59 added in schema source
and 13 in its private build script. The shared bridge takes
185 Rust lines and the packer 52. The example, reference and
generator take 1,083 lines plus a 33-line math observer.
These counts exclude the generated bindings. No adapter or
oracle lines are counted as ported source.

## Interface for the remaining work

The short ABI names in the first table are the existing scalar bindings.
The following additions use the shared declarations in ../types.lsrk and
the provider in ../shared/linked/mono.lsrk. The ABI borrows for one call.

| Rust item | K counterpart and owner |
|---|---|
| PropValue::{Str, Bool, Int, Float}, From<&str>, From<String>, From<bool>, From<i64>, From<f64> | KsPropValue and ks_prop_value_* constructors. The property owner holds string bytes and immutable long text references. |
| PropValue::{kind, as_str, as_bool, as_int, as_float} | ks_prop_value_kind and ks_prop_value_as_* check the tag before the caller borrows or reads the payload. |
| PropList::{new, len, is_empty, iter, clear} | KsPropList and ks_prop_list_* manage the published prefix and retirement. The Rust interface requires references to Rust enum values. |
| ControlKind, Choice, Range, Progress | Schema tag, KsChoice, KsRange and KsProgress. The caller holds choice strings and supplies current metrics. The control call owns default selection and numeric resolution. |
| decorations::{Range, Span, Edit, Decorations, Resolved} | KsDecorationsRange, KsDecorationSpan, KsSpanEdit, KsDecorations and KsResolved. ks_decorations_resolve publishes compacted spans and copied names independently of the app record. |
| FromStyleRows::{from_style, from_rows} for TextStyle and Paragraph | ks_from_style_rows_* builds the request, projects the selected fields into an independent snapshot and resolves line height and alignment after the last callback. Rust transports the closure and result types. |
| Monospace::{default, measure} | KsMonospace, ks_monospace_new and ks_pt_measure. The call owns line state and borrows run and glyph storage. |
| AxisOffer, FontEdges, InlineBox, InlineEdges, Markup, MarkupAtoms, Paragraph, SymbolRequest, TextEdges, TextMetrics, TextRun, TextStyle | Borrowed schema data. Only measurement and projection use these reexports here. The caller retains runs, markup and symbols. |
| FontFeatures, FontVariations, SnapAlign | Schema pair storage and SC_FEATURE_MAX, SC_FEATURE_LIMIT, SC_AXIS_MAX, sc_font_error and sc_along. K owns the live prefix and diagnostics. The public Rust types transport typed values and borrows. |
| style/decoration.rs | Test module registration only. The oracle includes its two-keyword and rejection cases. |

The timing workload for this group is option-label collapse over empty,
single-word, ASCII whitespace, vertical-tab and multilingual inputs.
Compare every output, warm both builds, rotate stock, integrated and
stock control, and report raw paired time and peak process RSS. Use
the median paired percentage only to describe this run.
