# Rows, shorthands and CSS projection

Run `./check.sh` here with the environment in the crate README.
Use `./check.sh build` to omit the Rust workspace. The [interface
notes](NOTES.md) give payload and cursor layouts. The [ledger](coverage.csv)
separates the partial rows from the shorthand implementation and
test input replay. The `ks_rows_` prefix is omitted below.

| Rust item | K functions | What crosses the boundary |
|---|---|---|
| sides::FAMILIES, pick, values, elliptical | family, pick, scan | The build projects the constant table from K. Rust borrows the original string, collects references to K spans and publishes the Vec. |
| StyleProps::inset_rows and hit_slop, Dimension::directionless | direction, inset, slop, directionless | Rust projects eight fields, calls the FnOnce direction or resolves a length on request and projects references. |
| RowValue::is_finite and generated StyleProps::check_finite | action, finite, ids, snapshot and request | K dispatches all 37 tags, owns scalar and dash checks, requests nested predicates and selects the first failing ID. Rust projects references and invokes the selected child method. |
| IntrinsicSize::ALL, name and admitted | intrinsic, css | K decides row admission and writes CSS names. Public static names and list remain Rust. |
| Dimension::is_finite, has_percent, at_basis and lp_is_zero | dim and basis | Rust resolves environment and comparison payloads. K computes the final percentage and point arithmetic and tests exact zero bits. |
| Dimension::parse_calc, parse_env, resolve and undefined_segment | calc and environment groups | Typed tree, fallback and resolution orchestration remain Rust. |
| LineHeight::resolve, is_finite, is_valid and css | height and css | Rust supplies numeric tag and bits, wraps Option and appends returned bytes. |
| StyleValue::unsets, text_unsets, line_height, int and auto_i32 | unsets, line, integer and auto | Metric substitution, numeric tag projection and typed public errors remain Rust. |
| takes_text, absolute_length and parse_pixel_length | takes, absolute and storage ks_style_parse_pixel_length | Rust supplies the codec and owns outer Dimension construction. |
| StyleValue::f32, text, css_text, dimension, color, keyword_color, color_value and vec2 | Scalar components above, lengths, effects, colors and calc | Rust owns outer dispatch, borrowing, conversion errors and type-specific callbacks. |
| Color::TRANSPARENT, BLACK, WHITE, rgba and r, g, b, a, ColorValue::default, from, resolve, is_scheme_aware, moving, moving_linear, parse_light_dark, parse_pair and top_level_comma | colors and roles cover component operations | Rust owns constant packing and projection, typed variants, handles, pair dispatch and lookup. |
| Vec2, RowValue, StyleValue and MAX_GRID_TRACKS | Scalar lanes or owner-specific payloads | The public enums, records and constant remain Rust. |
| set_grid_dynamic, decode_grid_rows and encode_grid_rows | grid and wire groups | Rust owns the typed link requests. |
| StyleProps::unpadded, env_resolved, has_undefined_segment and with_initial_segments | dim and environment group for component reads | Rust owns the borrowed or cloned StyleProps and iterates replacement rows. |
| css::number_into, dimension_into, relative_into and text_box_edge | number, css, relative and edge | Rust supplies the String, static text references, relative bases and callback payloads for segments, comparisons, font math and capped sizes. |

The four Rust adapter fragments have 295 lines before insertion.
They use 67 for CSS, 109 for finite checks, 36 for line heights
and 83 for sides. The 80-line Python overlay also replaces method
bodies and inserts the generated traversal and constant projection.
The examples, private access, reference and generator contain
971 Rust lines. None of this scaffolding counts toward K size.

Numeric result comparisons equate NaNs by class. Every other
floating-point result compares bits, including both signs of
zero. The CSS writer deliberately canonicalizes negative zero
in small integers. LineHeight instead uses the shortest f32
spelling even for negative zero. Text entry points take UTF-8.
Invalid bytes are counted at the Rust string boundary.

## Interface for the remaining calls

The following names describe the implementation plan. The ledger records
which calls have evidence. The Rust API retains its public reexports.
The shared records in types.lsrk and the owner's tables carry the data.

| Rust interface | K counterpart and owner |
|---|---|
| IntrinsicSize, Dimension, LineHeight, Color, Vec2 | KsDimension, KsLineHeight, packed RGBA and KsVec2. The caller owns these values. The comparison pool retains comparison trees. |
| StyleValue, RowValue and ColorValue | KsStyleValue, KsRowValue and KsPackedColor. The property snapshot borrows typed payloads. The session owns registry entries. |
| Color::rgba, r, g, b, a and color constants | ks_rows_rgba and ks_rows_channel, with constant values supplied by K. |
| ColorValue::moving, moving_linear, resolve, is_scheme_aware, default and From | ks_rows_moving, ks_rows_linear, ks_rows_resolve_color, ks_rows_aware and ks_color_pack. A lookup borrows the session for one request. |
| ColorValue::parse_pair, parse_light_dark and top_level_comma | ks_rows_pair, ks_rows_paint and ks_rows_comma. The parser borrows the input through the last callback. |
| StyleValue::text, css_text, vec2, f32, color, color_value and keyword_color | ks_rows_text, ks_rows_vec, ks_rows_float, ks_rows_color and ks_rows_keyword. K decides admission and returns a value or a request for the typed parser. |
| StyleValue::dimension and Dimension::parse_env, parse_calc, resolve, undefined_segment | ks_rows_length, ks_rows_resolve and ks_rows_undefined. The environment and calc groups own lookup, parsing and interned handles. |
| StyleProps::unpadded, env_resolved, has_undefined_segment and with_initial_segments | ks_rows_padding, ks_rows_initial and the property snapshot traversal. Storage owns the resulting copy. |
| set_grid_dynamic, decode_grid_rows, encode_grid_rows and MAX_GRID_TRACKS | Forward to grid and wire. Grid retains tracks, wire owns the cursor. |
| link_backdrop_filter, link_effects, link_shadows, link_rotate, link_text_stroke, link_symbol_palette | Effects owns the link switches and payloads. |
| link_gradients, link_corners, link_grid, link_segments, link_wide_colors and link_animations | Gradients, shapes, grid, environment, motion color and motion animation own their grammar and switches. |
| BackdropFilter, BackdropOp, inset_color, shadows, Grid types, Comparison, Env types, uses_env, ViewportUnit, FontFeatures, FontVariations, Animations and Transitions | Reexports of the effects, grid, calc, environment, storage, text and motion providers. No duplicate state in rows. |
