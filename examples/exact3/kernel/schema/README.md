# Exact schema in Laser K

Experimental interface at Exact3 fa6a2bcc. See coverage.csv for the implementation status of each file. The Rust crate remains the reference. No generated Rust enters the K implementation.

## Vendoring for K callers

See [EXPORTS.md](EXPORTS.md) for the 19 requested interfaces, their dependency files, immutable record layouts and borrowed ranges. [SEAMS.tsv](SEAMS.tsv) lists the requesting rows and their overlapping line counts. Publication does not establish integration in the requesting crates. The linked consumer runs against the four committed sibling files with the Rust environment removed. Regenerate the modules from the implementation with python3 publish.py --write. The gate rejects stale output.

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

Run from the crate directory. Export LASER and LASER_LEAN_CHECK for the pinned binaries, plus writable CARGO_TARGET_DIR and LASER_CACHE_DIR directories. Use Python 3, Bash, clang and an archiver (llvm-ar on macOS). All intermediate files go under the supplied build and cache directories.

~~~sh
./check.sh k-only
~~~

This checks the standalone shared consumer, joins the committed K modules and builds the native64 static library and wasm32 module with Lean. Neither a Rust tree nor an oracle run is needed. The files are in $CARGO_TARGET_DIR/exact-schema-k/native and $CARGO_TARGET_DIR/exact-schema-k/library.wasm.

For the full check and benchmark, set RUST_TREE to the root of the pinned Exact3 tree and RUSTUP_TOOLCHAIN to 1.100.1. Supply K_PIN or LASER_PIN for the compiler revision. The full check uses Node, rustup and the offline, locked Cargo dependencies. The compiler revision for this run is 3214567e49a7c269f30b969994aa3e2fde1541a2.

~~~sh
./check.sh
./check.sh bench
~~~

The gate syntax-checks both generated schema.h headers as C11. The Rust harness locates its libraries through Cargo compiler-artifact messages. The gate checks the SHA-256 of the 24 reference inputs in coverage order. It builds K with the reference environment removed, regenerates both oracle/vectors.tsv and rom.lsrk in scratch, compares them byte for byte with the committed files, then runs the replay, verification, native comparisons, Wasm tests, mutations and integration suites. It replaces evidence.json. The separate benchmark prints paired alert timings and process peak RSS in bytes.

The arithmetic checks compare NaN results by class. They compare other values bit for bit, including the sign of zero. Raw byte and axis-word copies preserve their exact encoding. See oracle/round2.rs and oracle/replay.lsrk for the full six-column metric comparison and SVG length keyword tests. The native oracle also runs larger input sets independently.

## Mutation checks

The full gate runs 74 focused wrong-answer mutations. Each must return false on all three arms. Separate probes require the exact overflow or bounds trap on each arm for the checked hash, lower axis bound and mismatched children. The development sweep uses a faster native probe. It joins the copied implementation with the reader, audit and committed replay predicates, runs the exported tests and checks regeneration against rom.lsrk. From the crate directory with the full environment, run for example

~~~sh
kmutate fonts.lsrk --root "$PWD" --run 'bash oracle/probe.sh' --seed 1 --jobs 3 --max 12 --timeout 45 --out "$CARGO_TARGET_DIR/fonts.tsv"
~~~

The sampled sweep used 2fed80ea8 before the new tests. It included every implementation module in the root, build and vendor/base, excluding generated rom.lsrk. The first file, gradient.lsrk, used the default 40 attempts. The remaining files used a cap of 12 each. See mutation-survivors.tsv for the original lines and outcomes. Ordinals start at one per file. On lines with repeated operators the tool reports no column, so the follow-up checked each possible occurrence in the implementation. See AUDIT-RESPONSE.md for the limits of the sample.

## Generating the K source

The K reader in build/json.lsrk generates the schema image from kernel/tables/schema.json. The two constants SC_ROM and SC_DIGEST are committed in rom.lsrk. To check regeneration from the reference inputs alone, run the following with the full check environment.

~~~sh
bash -c 'source env.sh && python3 build/generate.py && cmp rom.lsrk "$S/rom.lsrk"'
~~~

1. sc_compile indexes the JSON into tagged bytes. Zero means absent. The root starts at one. Array and object directories contain little-endian child offsets. Field order and literal UTF-8 survive indexing.
2. sc_source in build/emit.lsrk writes a provisional K module with a zero digest. The K audit validates the indexed schema and the Markdown bindings in kernel/tables/scale-measured.md. K sorts keys, omits prose and excluded metadata, appends the production portions of the 12 pinned codec inputs in build.rs order, and hashes the canonical byte stream. These Rust sources are digest inputs during regeneration.
3. sc_source escapes the image and writes the final K module with the computed decimal digest. Python supplies files, buffers and compiler calls. The source emitter test checks escaping, exact capacity and every shorter capacity for a mixed byte sample.
4. join.py concatenates the local files named in modules, including the committed rom.lsrk. With --replay it appends the K harness and grouped test predicates. The Rust oracle alone uses the family list from oracle/record.sh. The number and text files come from shared snapshot 002. The three tests removed upstream remain in oracle/base_tests.lsrk, with the renamed is_signed label.
5. K reads the indexed rows directly. Wire values and family bytes take the place of generated Rust types. Use table_find on metrics in place of generated metric indices. The runtime resolves roles, style flags, enum families, aliases and column fallbacks without a host callback.

## Calling conventions

- Table names match JSON keys. Indices start at zero. Pass SC_NONE as the column of a string-only row. Empty text has length zero. Output lengths are bytes. For byte writers such as sc_output and sc_symbol, SC_NONE (0xffffffff) means absent or invalid and SC_SHORT (0xfffffffe) means insufficient space. Discard a short prefix and retry with more space. The symbol adapter doubles capacity on SC_SHORT. The packed alert result instead uses u64::MAX - 1 for refusal and an all-ones half for an absent field. rgba uses 2^32 to distinguish refusal from opaque white. Numeric table fields use NaN for absence. Scale columns are iOS, Mac, neutral, Material, terminal. The source tag follows the Rust variant order. The terminal uses cells, Full has no numeric payload, and all other cells are pixels.
- Metric columns follow Column. The low byte of metric selects number, text, em or rem. Bits 8 through 9 give the kind, bit 10 marks a length and the high half counts CSS bytes. Style returns its codec in the low byte and five flags in declaration order. Mask values are four u64 words. The mask constructor modes and bit conventions are beside the functions.
- Text inputs are UTF-8 slices. Record spans borrow validated backing storage, with exclusive ends. The caller owns that storage and the output buffers. K manages all cursors and fixed scratch space. A tag list consists of pairs of u32 words, with the tag big-endian and an axis value carried by its binary32 bits. Zero pairs represent normal. A successful font parse returns the pair count. Status 17 through 22 select errors and 23 signals invalid input or storage. Pass only the committed prefix to the getter and writer.
- The header tree uses preorder facts and exclusive subtree ends. header needs 10 + 3 × node count words. It returns 1 for a result, 0 for no shape and 2 for invalid tree or capacity. Discard all output on refusal. The output slots, fact presence flags and other packed layouts are documented at their K functions. A trap discards the unpublished call and leaves its charge unknown.

## Scope and scaffolding

Coverage applies to the pinned input and the K interface above. The build is specialized to the pin, including the 13 body sizes, fixed IDs, codec list and existing JSON number spellings. It is not a general serde_json replacement. The reader bounds nesting at 64 and the driver supplies 8192 child references. Invalid inputs report rule numbers or refusal values instead of reproducing Rust panic strings. The host still reads and writes files and invokes tools. The portable library has no host callbacks.

## Integration coverage

The adapter compiles the five original embedded test modules and the real exact-scene-images tests. It borrows enum declarations and the LIST_ROW_INSET constant from the generated Rust interface. K supplies the runtime decisions. Rust translates ABI values, exposes the committed pair prefix, recovers borrowed slices and owns the returned Rust allocations. The dependent calls the K-backed IdHasher. It exercises no other schema module.

Only confirmation and font_features are claimed at rung 3. K computes alert classification and text, feature parsing, error text, lookup and CSS. Other adapter calls cover parts of enum, node, metric, symbol and font variation handling. Those files remain at rung 2 because the integrated surface omits methods. See AUDIT-RESPONSE.md for the division of evidence. No separate test file occurs in the assigned source list.

Scaffolding under oracle/ includes 1,762 lines of harness code, 219 lines of adapter code (174 Rust and 45 Python), 3,878 recorded predicates and 74 ordinary mutation definitions. The three trap probes are separate. Generated ABI bindings live in scratch. None of this scaffolding counts toward the 5,876 assigned Rust lines.
