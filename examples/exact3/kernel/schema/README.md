# Exact schema in Laser K

Experimental interface at Exact3 fa6a2bcc. See coverage.csv for the implementation status of each file. The Rust crate remains the reference. No generated Rust enters the K implementation.

## Interface and ownership

K names below omit the sc_ prefix on functions and SC_ on constants. A type name in the left column includes its public fields and variants. IDs are u32 with the schema's wire values. Enumeration order follows ALL, including props whose IDs differ from row indices. Missing indices use 0xffffffff. Counts and ranges describe prefixes of caller storage. K alone selects, writes and commits those prefixes. The caller supplies capacity, retains the input for the lifetime of any offsets and discards unpublished work on refusal or trap. K temporaries die on return. There is no global mutable state.

| Rust module and items | K counterpart | State owner |
|---|---|---|
| lib, generated::* and all reexports | ordered join of these modules | one K compilation unit |
| SCHEMA_VERSION, SCHEMA_DIGEST | version, digest | immutable table compiled by K |
| NodeType, PropId, StyleId, OpCode and every enums key below, ALL, COUNT, name, from_name, from_wire, bit, from_bit, Default, Debug | count, id, name, find, wire, default, pascal, pack, packed_find | K table, IDs by value |
| PropKind, from_wire, kind, affects_measure, styleable, image_hint | wire, prop, hint | K row |
| StyleCodec, codec, capability, enum_names, refused_enum_names, enum_from_name, inherited, affects_text, affects_layout, admits_auto, refuses_percent | style, style_name, enum_from_name, descriptor | K row |
| keyword_bits, bits, css on keyword enums | keyword, bits, keywords_css | K scanner and output |
| STYLE_MASK_WORDS, StyleMask.words, EMPTY, ALL, LAYOUT, TEXT, INHERITED, RESERVED, rare, cold, ordinary, of, has, set, clear, is_empty, intersects, intersect, union, minus, count, iter | mask, has, set, algebra, next | K four-word value |
| ARIA_ROLES, SYMBOL_ROLES, symbol, symbol_role, symbol_glyph | table, symbol operations 7 through 11 | immutable K rows |
| MATERIALS, Material, material, BUTTON_STYLES, ButtonStyle, button_style, ColorRole, COLOR_ROLES | table_count, table_find, table, table_number, rgba | immutable K rows |
| generated::TextStyle, TEXT_STYLES, TEXT_STYLE_BODIES, NAMED_LENGTHS, LENGTH_RAMPS | table, table_number, text_style_weight | immutable K rows |
| MetricKind, MetricValue, Metric, metric::* and METRICS | table_find, metric_kind, metric, value | K rows |
| ScaleCell, ScaleRow, ScaleValue, ScaleSource, SCALE | scale, scale_text, table | K rows |
| Fidelity, CONTROL_HOSTS, ControlRow, CONTROLS, RoleAxis, RoleKeys, ROLE_KEYS | control_field, control_host, fidelity, role_keys, role_text | K rows |
| bars::fact::BarAttrs, from_attrs and all fact bits, LEVEL | facts, same bit positions | borrowed attributes, K flags |
| Tree, Node, facts, children, HeaderShape, site_header, holds_heading, header_shape, header_bar | tree_flags, header on preorder indices and exclusive subtree ends | caller tree, K projection |
| Bar, of, rel_has, TIME_FORMATS, authored_row_box, authored_subtitle_box | bar, rel_has, time_format, row_box | values |
| confirmation::is_alert, alert_text | is_alert, alert_text | K title and message writer |
| control::ControlKind, from_parts | control | value |
| detents::Error, detent_word, detent_out_of_order, validate | detent_word, order, detents with offending span | K parser |
| IdHasher, finish, write, write_u32, write_usize, write_u64 | hash_word, hash_bytes, final u64 state | caller value |
| DialogAction, Overflow::computed, Direction::image_edges, TextAlign::physical, Hyphens::shown, WhiteSpace::preserves | action tags, computed, image_edges, physical, shown, preserves | K scalars and text output |
| TextBoxTrim::start/end, OverEdge, UnderEdge, TextBoxEdge::over/under | trim flags, over, under | K scalars |
| TextDecorationLine, ScrollSnapType, ScrollSnapAlign from_css, axes, mandatory, along, SnapAlign, TouchAction::pinch_zoom/pans | css, axes, mandatory, along, pinch, pans | K scanner and tags |
| FontFeatures, FontVariations, DEFAULT, MAX, MAX_VALUE, from_axes, axes, features, is_empty, parse, check, css, get | from_axes, font_parse, font_error, font_get, font_css, FEATURE_MAX, AXIS_MAX, FEATURE_LIMIT | K bounded ordered pairs, last value wins |
| gradient::line | line | K four floats |
| metrics::Column, named, value, length_in, number_in, column_index, text_style_weight, text_style_size, ramp, role_of, BUTTON_DEFAULT_SIZE, INSET_CURRENT_RGBA, INSET_DEFAULT_SHADOWED_RGBA | same lookups, BUTTON_WIDTH, BUTTON_HEIGHT and RGBA constants | K rows and scalars |
| NodeType::can_hold_children, in_text, is_text_leaf, is_measured_leaf, is_replaced, default_object_size, lays_out_children, scrolls_by_default, is_metadata, is_svg_element, is_svg_shape, renders, is_svg_container, svg_tag, PropId::svg_attribute_length_spec | node, object_size, svg_tag, length_spec, length_keyword | K values |
| paint_order::Z_MAX, Own, level0, Potentials, Child, contribution, potentials, decide, rank, Placed, button_policy | Z_MAX, level0, contribution, potentials, decide, rank, ScPlaced, button_policy | K scan, caller result storage |
| rotation::parse, safe_area::Ignore, parse, bits, from_plan, ScrollEdgeEffect::parse_style/unpack_style | rotation, ignore, ignore_bits, scroll_edge, unpack | K parsers |
| Icon, EVEN_ODD, parse, of_row, apple_template, apple_asset, form, SymbolPath, SymbolSet, apple_symbol_name, symbol_path, symbol_path_in | icon, icon_rule, icon_form, symbol operations 0 through 6 | borrowed input or K ROM, K writer |
| text::AxisOffer, Offer, definite, MAX_CONTENT, is_finite, ControlFont, ControlTextStyles, ButtonFonts, get, button_font, is_valid | ScOffer, ScAxis, definite, max_content, offer_valid, ScControlFont, ScControls, ScButtonFonts, button_get, button_font, buttons_valid, controls_valid | K values, caller family bytes |
| INLINE_BOX_TEXT, InlineBox, FontEdges, ascent, TextStyle, ROWS, initial, scaled, Markup, from_prop, Paragraph, initial, trimmed | INLINE_BOX_TEXT, ScInline, ScFontEdges, ascent, ScStyle, ROWS, initial, scaled, markup, ScParagraph, paragraph, trimmed | K values |
| InlineEdges, is_empty, scaled, TextRun, new, as_ref, MarkupAtoms, TextMetrics, is_valid, TextEdges, SymbolRequest, TextMeasureRequest | ScInlineEdges, inline_empty, scaled_edges, ScRun, run, run_ref, ScAtoms, ScTextMetrics, metrics_valid, ScEdges, ScSymbolRequest, ScMeasure | caller borrows, K constructors |

The generated enum families are AlignContent, AlignItems, AlignSelf, AnimationTrigger, Appearance, BackfaceVisibility, BackgroundAttachment, BackgroundClip, BorderStyle, BoxSizing, BreakBetween, BreakInside, ClipRule, ColorInterpolationFilters, ColorScheme, ColumnFill, ColumnRuleStyle, ContentTransition, ContentVisibility, ControlCornerStyle, ControlSize, Cursor, Direction, Display, DominantBaseline, DynamicRangeLimit, FieldSizing, FillRule, FlexDirection, FlexWrap, FontOpticalSizing, FontSmoothing, FontStyle, FontVariantLigatures, FontVariantNumeric, GridAutoFlow, HoverEffect, Hyphens, ImageRendering, InterpolateSize, Isolation, JustifyContent, JustifyItems, MaskType, MixBlendMode, ObjectFit, OutlineStyle, Overflow, OverflowWrap, OverscrollBehavior, PointerEvents, PositionArea, PositionType, PressHaptic, Resize, SafeArea, SafeAreaEdges, ScrollBehavior, ScrollEdgeEffect, ScrollSnapAlign, ScrollSnapStop, ScrollSnapType, ScrollbarWidth, SmartInvert, StrokeLinecap, StrokeLinejoin, SymbolEffect, SymbolRendering, TextAlign, TextAnchor, TextBoxEdge, TextBoxTrim, TextDecorationLine, TextFit, TextOverflow, TextTransform, TextWrapStyle, TimelineAxis, TintAdjustment, TouchAction, TransformBox, UserSelect, VectorEffect, VerticalAlign, Visibility, WhiteSpace, WrapFlow.

## Reproduce

Run these commands in this crate directory on the provisioned macOS lane. The scripts source the lane environment themselves. They use the pinned Laser and Lean executables, Cargo with the reference workspace toolchain, Python 3, Node, Apple clang and llvm-ar. All intermediate products go in the lane scratch directory.

~~~sh
source /Users/ccheever/k-port/lanes/kernel-schema/lane-env.sh
./check.sh
./check.sh bench
~~~

The first command after setup regenerates the Rust answers with offline locked Cargo dependencies, compares them byte for byte with oracle/vectors.tsv, builds the K libraries and runs the checks. It replaces evidence.json, including the compiler pin, Exact3 pin, host, Lean counts, test counts, differential groups, mutation refusals and integrated results. The Rust archive has no Git metadata, so the gate also checks the SHA-256 of the 24 inputs concatenated in coverage order. The separate bench command runs the seeded alert workload. See research.md for the single lane run.

## Generating the K source

1. Run build/generate.py with env.sh sourced. It compiles the K JSON reader in build/json.lsrk and calls sc_compile on kernel/tables/schema.json. K writes a tagged byte image. Offset zero means absent, offset one starts the root, and array or object directories contain little-endian child offsets. Field order and literal UTF-8 survive indexing.
2. The build driver quotes those bytes as the K constant SC_ROM. The K audit module validates the schema including the Markdown bindings in kernel/tables/scale-measured.md. It sorts keys, strips prose and the two excluded metadata fields, appends the production sections of the 12 pinned codec inputs in build.rs order and hashes the canonical stream. The driver appends SC_DIGEST to scratch/rom.lsrk. File transport, quoting, allocation of build buffers and compiler invocation are Python work. Parsing, validation, lookup, projections and SHA-256 are K work.
3. Join the files named in modules in order, substituting scratch/rom.lsrk for rom. This is the runtime. Common records live in types.lsrk. join.py also appends the replay helpers and grouped test functions for this experiment. The family-name list it writes for the Rust oracle has no role in generating K. Shared base files are unchanged at vendor/base/SNAPSHOT.
4. K reads the same rows directly, including role membership, style flags, enum families, alias resolution and the per-column fallback rules. Type and method names on the Rust side become family bytes and functions on portable wire values. Use table_find with the metrics table in place of generated metric constants. No generated Rust or Rust schema library is required by the K runtime.

## Calling conventions

- Table names match JSON keys. Indices start at zero. Pass SC_NONE as the column of a string-only row. Empty text has length zero. Output lengths are bytes. A missing string or a short destination returns SC_NONE. rgba uses 2^32 to distinguish refusal from opaque white. Numeric table fields use NaN for absence. Scale columns are iOS, Mac, neutral, Material, terminal. The source tag follows the Rust variant order. The terminal uses cells, Full has no numeric payload, and all other cells are pixels.
- Metric columns follow Column. The low byte of metric selects number, text, em or rem. Bits 8 through 9 give the kind, bit 10 marks a length and the high half counts CSS bytes. Style returns its codec in the low byte and five flags in declaration order. Mask values are four u64 words. The mask constructor modes and bit conventions are beside the functions.
- Text inputs are UTF-8 slices. Record spans borrow validated backing storage, with exclusive ends. The caller owns that storage and the output buffers. K manages all cursors and fixed scratch space. A tag list consists of pairs of u32 words, with the tag big-endian and an axis value carried by its binary32 bits. Zero pairs represent normal. A successful font parse returns the pair count. Status 17 through 22 select errors and 23 signals invalid input or storage. Pass only the committed prefix to the getter and writer.
- The header tree uses preorder facts and exclusive subtree ends. header needs 10 + 3 × node count words. It returns 1 for a result, 0 for no shape and 2 for invalid tree or capacity. Discard all output on refusal. The output slots, fact presence flags and other packed layouts are documented at their K functions. A trap discards the unpublished call and leaves its charge unknown.

## Scope and scaffolding

Coverage applies to the pinned input and the K interface above. The build is specialized to the pin, including the 13 body sizes, fixed IDs, codec list and existing JSON number spellings. It is not a general serde_json replacement. The reader bounds nesting at 64 and the driver supplies 8192 child references. Invalid inputs report rule numbers or refusal values instead of reproducing Rust panic strings. The host still reads and writes files and invokes tools. The portable library has no host callbacks.

The adapter presents the Rust surface used by the original embedded tests and exact-scene-images. It borrows declarations, translates representations and forwards to the K static library. The dependent uses the K-backed IdHasher. Other clients may require more adapter methods. The original Rust bodies are linked only by the oracle. Embedded tests live in source files, so there is no separate test-file row.

Scaffolding under oracle/ comprises 829 lines of harness code including replay, integration driver excluded, 214 adapter lines (169 Rust and 45 Python), 946 recorded predicate lines and 30 mutation definitions. None counts toward the 5,876 assigned Rust lines. Compiler-generated bindings remain in scratch.
