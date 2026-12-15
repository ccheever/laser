# Exact schema in Laser K

Experimental interface at Exact3 fa6a2bcc. See coverage.csv for the implementation status of each file. The Rust crate remains the reference. No generated Rust enters the K implementation.

## Interface and ownership

K names below omit the sc_ prefix on functions and SC_ on constants. A type name in the left column includes its public fields and variants. IDs are u32 with the schema's wire values. Enumeration order follows ALL, including props whose IDs differ from row indices. Missing indices use 0xffffffff. Counts and ranges describe prefixes of caller storage. K alone selects, writes and commits those prefixes. The caller supplies capacity, retains the input for the lifetime of any offsets and discards unpublished work on refusal or trap. K temporaries die on return. There is no global mutable state.

| Rust module and items | K counterpart | State owner |
|---|---|---|
| lib, generated::* and all reexports | ordered join of these modules | one K compilation unit |
| SCHEMA_VERSION, SCHEMA_DIGEST | version, digest | immutable table compiled by K |
| NodeType, PropId, StyleId, OpCode and every enums key below, ALL, COUNT, name, from_name, from_wire, bit, from_bit, Default, Debug | vocabulary by family, count, id, name, find, wire, default, pascal | K table, IDs by value |
| PropKind, from_wire, kind, affects_measure, styleable, image_hint | prop kind and flags, hint fields | K row |
| StyleCodec, codec, capability, enum_names, refused_enum_names, enum_from_name, inherited, affects_text, affects_layout, admits_auto, refuses_percent | style fields and enum family lookups | K row |
| keyword_bits, bits, css on keyword enums | keyword, bits, keywords_css | K scanner and output |
| STYLE_MASK_WORDS, StyleMask.words, EMPTY, ALL, LAYOUT, TEXT, INHERITED, RESERVED, rare, cold, ordinary, of, has, set, clear, is_empty, intersects, intersect, union, minus, count, iter | mask constructors, membership, edit, algebra and ordered iteration | K four-word value |
| ARIA_ROLES, SYMBOL_ROLES, symbol, symbol_role, symbol_glyph | table rows, symbol, symbol_role, symbol_glyph | immutable K rows |
| MATERIALS, Material, material, BUTTON_STYLES, ButtonStyle, button_style, ColorRole, COLOR_ROLES | named rows and RGBA fields | immutable K rows |
| generated::TextStyle, TEXT_STYLES, TEXT_STYLE_BODIES, NAMED_LENGTHS, LENGTH_RAMPS | style and ramp rows | immutable K rows |
| MetricKind, MetricValue, Metric, metric::* and METRICS | metric index, kind, length flag, value by column | K rows |
| ScaleCell, ScaleRow, ScaleValue, ScaleSource, SCALE | scale values and provenance by column | K rows |
| Fidelity, CONTROL_HOSTS, ControlRow, CONTROLS, RoleAxis, RoleKeys, ROLE_KEYS | host and role rows, member ranges and tab entry | K rows |
| bars::fact::BarAttrs, from_attrs and all fact bits, LEVEL | from_attrs, same bit positions | borrowed attributes, K flags |
| Tree, Node, facts, children, HeaderShape, site_header, holds_heading, header_shape, header_bar | indexed preorder tree with subtree ends, same queries and ordered lists | caller tree, K projection |
| Bar, of, rel_has, TIME_FORMATS, authored_row_box, authored_subtitle_box | bar, rel_has, time formats and box predicates | values |
| confirmation::is_alert, alert_text | is_alert, alert_text | K title and message writer |
| control::ControlKind, from_parts | control | value |
| detents::Error, detent_word, detent_out_of_order, validate | detent_word, order, validate with offending span | K parser |
| IdHasher, finish, write, write_u32, write_usize, write_u64 | hash_word, hash_bytes, final u64 state | caller value |
| DialogAction, Overflow::computed, Direction::image_edges, TextAlign::physical, Hyphens::shown, WhiteSpace::preserves | action tags, computed, image_edges, physical, shown, preserves | K scalars and text output |
| TextBoxTrim::start/end, OverEdge, UnderEdge, TextBoxEdge::over/under | trim flags, over, under | K scalars |
| TextDecorationLine, ScrollSnapType, ScrollSnapAlign from_css, axes, mandatory, along, SnapAlign, TouchAction::pinch_zoom/pans | CSS words, axes, mandatory, along, pinch_zoom, pans | K scanner and tags |
| FontFeatures, FontVariations, DEFAULT, MAX, MAX_VALUE, from_axes, axes, features, is_empty, parse, check, css, get | feature and variation lists, parse status, count, lookup and CSS writers | K bounded ordered pairs, last value wins |
| gradient::line | line | K four floats |
| metrics::Column, named, value, length_in, number_in, column_index, text_style_weight, text_style_size, ramp, role_of, BUTTON_DEFAULT_SIZE, INSET_CURRENT_RGBA, INSET_DEFAULT_SHADOWED_RGBA | same lookups and constants | K rows and scalars |
| NodeType::can_hold_children, in_text, is_text_leaf, is_measured_leaf, is_replaced, default_object_size, lays_out_children, scrolls_by_default, is_metadata, is_svg_element, is_svg_shape, renders, is_svg_container, svg_tag, PropId::svg_attribute_length_spec | node flags, object size, tag and length spec | K values |
| paint_order::Z_MAX, Own, level0, Potentials, Child, contribution, potentials, decide, rank, Placed, button_policy | paint flags, contributions, decision stream, rank and button_policy | K scan, caller result storage |
| rotation::parse, safe_area::Ignore, parse, bits, from_plan, ScrollEdgeEffect::parse_style/unpack_style | rotation, ignore, scroll edge code and fields | K parsers |
| Icon, EVEN_ODD, parse, of_row, apple_template, apple_asset, form, SymbolPath, SymbolSet, apple_symbol_name, symbol_path, symbol_path_in | icon spans, icon form, apple name and path by set | borrowed input or K ROM, K writer |
| text::AxisOffer, Offer, definite, MAX_CONTENT, is_finite, ControlFont, ControlTextStyles, ButtonFonts, get, button_font, is_valid | offer and font records, selection and validity | K values, caller family bytes |
| INLINE_BOX_TEXT, InlineBox, FontEdges, ascent, TextStyle, ROWS, initial, scaled, Markup, from_prop, Paragraph, initial, trimmed | K records and transforms | K values |
| InlineEdges, is_empty, scaled, TextRun, new, as_ref, MarkupAtoms, TextMetrics, is_valid, TextEdges, SymbolRequest, TextMeasureRequest | K value records and spans into text, run and exclusion storage | caller borrows, K constructors |

The generated enum families are AlignContent, AlignItems, AlignSelf, AnimationTrigger, Appearance, BackfaceVisibility, BackgroundAttachment, BackgroundClip, BorderStyle, BoxSizing, BreakBetween, BreakInside, ClipRule, ColorInterpolationFilters, ColorScheme, ColumnFill, ColumnRuleStyle, ContentTransition, ContentVisibility, ControlCornerStyle, ControlSize, Cursor, Direction, Display, DominantBaseline, DynamicRangeLimit, FieldSizing, FillRule, FlexDirection, FlexWrap, FontOpticalSizing, FontSmoothing, FontStyle, FontVariantLigatures, FontVariantNumeric, GridAutoFlow, HoverEffect, Hyphens, ImageRendering, InterpolateSize, Isolation, JustifyContent, JustifyItems, MaskType, MixBlendMode, ObjectFit, OutlineStyle, Overflow, OverflowWrap, OverscrollBehavior, PointerEvents, PositionArea, PositionType, PressHaptic, Resize, SafeArea, SafeAreaEdges, ScrollBehavior, ScrollEdgeEffect, ScrollSnapAlign, ScrollSnapStop, ScrollSnapType, ScrollbarWidth, SmartInvert, StrokeLinecap, StrokeLinejoin, SymbolEffect, SymbolRendering, TextAlign, TextAnchor, TextBoxEdge, TextBoxTrim, TextDecorationLine, TextFit, TextOverflow, TextTransform, TextWrapStyle, TimelineAxis, TintAdjustment, TouchAction, TransformBox, UserSelect, VectorEffect, VerticalAlign, Visibility, WhiteSpace, WrapFlow.
