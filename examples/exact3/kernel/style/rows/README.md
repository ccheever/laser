# Style rows

This group owns the five files in [coverage.csv](coverage.csv). The public
API in the disposable integration build still uses Rust enums and borrowed
references. K consumes the shared records and owns the row algorithms below.
See [NOTES.md](NOTES.md) for the call protocols and remaining owner requests.

## Running the checks

Source the lane environment and run `./check.sh` here. It uses `LASER`,
`LASER_LEAN_CHECK`, `LASER_CACHE_DIR`, `K_PIN`, `EXACT3_PIN`,
`RUSTUP_TOOLCHAIN`, `CARGO_TARGET_DIR` and the reference in `RUST_TREE`
(defaulting to the lane's Rust copy). Cargo uses release, offline and locked
builds. All generated workspaces, ABI files and mutation trials live under
the target or temporary directory. The regular check disables release LTO.
`./check.sh bench` keeps the workspace release profile. `./check.sh build`
builds the joined K library and portable Wasm without the Rust workspace.

The runner uses the group manifests in the lead's order. It loads the shared
sources once and builds the selected consumer API through shared/vendor.py.
The flat build removes sibling imports after supplying their declarations.
The root storage ledger supplies the twelve assigned paths while the
storage group CSV has only a header. The group run checks the two unmodified
Rust suites using the root overlay and emits [evidence.json](evidence.json).
It makes no claim about unrelated groups.

For focused checks the lead sets KS_JOINED_CHECK in a temporary copy.
The [recorded sweeps](oracle/sweeps.tsv) cover the fourteen production
modules. Rerun a changed module from the style directory with
`python3 -B rows/oracle/shared_cases.py borrow` (or palette, render, nested,
grid_io), `python3 -B rows/oracle/dispatch.py` or
`python3 -B rows/oracle/sweep.py sides.lsrk` for one of the first eight
entries. The runner checks the source, fixture and compiler fingerprints.
The earlier sweeps precede an equivalent explicit f32 zero binding in
calc/value. The [research log](research.md) records that distinction.
The two sets of hand-seeded Wasm faults refresh on a change to the actual
joined replay. The remaining explicit mutations run against focused
three-arm tests. Equivalent changes have [individual reasons](mutation-survivors.tsv).

## Rust interface and ownership

Names in the middle column omit `ks_rows_` unless shown in full.

| Rust interface | K counterpart | Data owner and publication |
|---|---|---|
| sides::FAMILIES, pick, values, elliptical | family, pick, scan | K supplies the constant table, the scanner state and ordered spans. Rust lends the source and publishes borrowed slices. |
| StyleProps::inset_rows, hit_slop and Dimension::directionless | direction, inset, slop, directionless | K selects projected sides, requests direction and clips lengths. Rust calls the requested FnOnce or length resolver. |
| RowValue::is_finite, StyleProps::check_finite | action, scalar, finite, nested, timing, ids, snapshot, pending, request | K traverses a KsPropertySnapshot in bit order, asks for a pending row and checks its active payload. It reports the first failing ID. The host projects coordinates, track events, motion lanes and borrowed child fields. |
| IntrinsicSize::ALL, name, admitted | intrinsic, css | The static list stays in the host. K selects the name and property eligibility. |
| Dimension::is_finite, has_percent, at_basis, lp_is_zero | dim, tree, basis | A borrowed comparison is registered once per call. K checks the selected pairs and preserves the exact zero and percentage rules. |
| Dimension::parse_calc, parse_env, resolve, undefined_segment | parse, resolve, compare, tree, environment, undefined | K selects providers, evaluates trees and computes viewport and inset values. The owners lend a KsEnv, typed segment or comparison. Rust holds the live comparison and invokes typed substitution and localization. |
| LineHeight::resolve, is_finite, is_valid, css | height, line_css | K reads a tag and f32 bits, selects the optional result and writes the spelling. Rust publishes the String. |
| StyleValue::unsets, text_unsets, line_height, int, auto_i32 | choice, unsets, line, integer, auto | K checks kind, bounds, syntax and policy. The metric owner supplies substitutions. Rust returns the typed public error. |
| StyleValue::text, css_text, f32, vec2 | text, float, vec | K chooses a borrow, a spelling, numeric conversion, error or a request to the specialized space grammar. |
| StyleValue::dimension | length, grammar, range | K selects deferred substitution, calc, environment and simple unit grammars, checks spans and percentages and requests sign handling. The calc owner retains comparison entries. |
| StyleValue::color_value, color, keyword_color | choice, color, keyword, fixed | K routes keyword, numeric, extended and legacy color input. The stroke provider resolves its own syntax. |
| takes_text, absolute_length, parse_pixel_length | takes, absolute, ks_style_parse_pixel_length | K checks the codec, CSS number syntax and unit scaling. |
| Color::TRANSPARENT, BLACK, WHITE, rgba, r, g, b, a | KS_ROWS_TRANSPARENT, KS_ROWS_BLACK, KS_ROWS_WHITE, rgba, channel | K supplies constants and packs and extracts the channels. |
| ColorValue::default, From<Color>, moving, moving_linear | fixed, moving, linear | K owns fixed and extended linear packing, clamping, rounding and unpacking. |
| ColorValue::resolve, is_scheme_aware, parse_light_dark, parse_pair and top_level_comma | session, resolve_color, aware, paint, named, pair, comma | K handles appearance, lookup order, role recognition and pair syntax. The current thread owns reports, accent, theme bindings, profile, platform and wide registrations. |
| StyleProps::unpadded, env_resolved, has_undefined_segment, with_initial_segments | padding, box, segments, initial, defaults | K controls the two mask walks, borrow or copy choice and default staging. Rust supplies typed fields, executes the clone and calls the generated setter. |
| MAX_GRID_TRACKS, set_grid_dynamic, decode_grid_rows, encode_grid_rows | KS_ROWS_GRID_LIMIT, grid_input, grid_read, grid_write | K orders fields, checks enum text, validates wire lengths and reports bytes committed. The codec owns the cursor. Grid owns tokens, canonical text and typed tracks and placements. |
| css::number_into, dimension_into, relative_into, text_box_edge | number, css, segment_css, expression, browser, render_kind, relative_basis, relative, output, edge_text, edge | K writes CSS to exclusive buffers and returns the required length or a request. The host lends the appropriate child and appends the successful bytes. Static edge strings are projected from the K table. |
| Vec2, StyleValue, RowValue, ColorValue, LineHeight and Dimension | KsVec2, KsStyleValue, KsRowValue, KsColorValue, KsPackedColor, KsLineHeight and KsDimension | Values are per-call records. The public Rust types still own typed handles across calls. No K view outlives its input. |

The links and reexports keep their provider's ownership. Effects supplies
link_backdrop_filter, link_effects, link_shadows, link_rotate,
link_text_stroke, link_symbol_palette, BackdropFilter, BackdropOp,
inset_color, BoxShadow, BoxShadows, GlyphShadow and TextShadow. Gradients
and shapes supply link_gradients and link_corners. Grid supplies link_grid,
GridFitContent, GridLine, GridPlacement, GridRepeat, GridRepeatCount,
GridTrack, GridTrackComponent, GridTrackMax, GridTrackMin and GridTracks.
Environment supplies link_segments, uses_env, Edge, Env, EnvRefusal,
Rect, Region, SegmentVar and TitleBarVar. Calc supplies Comparison.
Storage supplies ViewportUnit and the text provider supplies FontFeatures
and FontVariations. Motion supplies link_wide_colors, link_animations,
Animations and Transitions.

## Boundaries and counts

The Rust oracle accepts UTF-8. Numeric comparisons preserve both zero
signs and compare arithmetic NaNs by class. CSS small integers canonicalize
negative zero. Line heights retain its shortest spelling. The overlay's
runtime calls for Color::rgba, the four channel readers and
IntrinsicSize::name cannot be used in a Rust const context. Their public
constant values still come from K.

Production contains 1,043 K lines. The adapter has 793 Rust fragment
lines plus 195 Python lines for inserting those fragments and method
bodies. The Rust example, generator, private accessors and reference
helpers total 1,277 lines. The K harness has 734 lines. The remaining
Python harness has 597 lines. These counts exclude the shared harness,
generated bindings, fixtures emitted from vectors and vendored providers.
