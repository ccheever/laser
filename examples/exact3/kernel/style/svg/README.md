# SVG style values

The six files in [coverage.csv](coverage.csv) comprise the SVG assignment.
See [NOTES.md](NOTES.md) for the call protocol, [research.md](research.md)
for experiments and [evidence.json](evidence.json) for the verified revision
and test counts. Coverage here applies to the SVG group only.

## Reproduction

Use the [parent environment](../README.md) with the pinned tools, offline
Cargo dependencies and a writable build directory. Run these commands
from the SVG directory.

| Command | Result |
|---|---|
| `./check.sh` | Join production style sources, verify both targets, harvest the oracle, replay vectors, check mutations and run the stock and SVG overlay suites. Write evidence.json. |
| `./check.sh build` | Generate the native archive and Wasm under `$CARGO_TARGET_DIR/svg-run` without reading a Rust tree. |
| `./check.sh bench` | Alternate optimized programs and write raw timing and RSS samples to baseline.json. |
| `python3 -B extra/run.py` | After the main check, compare a million typed inputs each for patterns, origins and filter arguments. |
| `./check.sh combined` | Invoke the parent group check, including the shared waiting ledger. See NOTES.md for the current upstream failure. |

The default check reruns the positive replay. It verifies hashes of the K
program, fixture, scripts, vendors, compiler and executable before using
the [101 seeded refusals](oracle/faults.json). A mismatch reruns those
negative tests. From the style directory use
`python3 -B svg/oracle/published.py` to refresh the sweep of the
shared client. The earlier four sweeps use `svg/oracle/sweep.py`.
The check labels a sweep historical if its inputs have changed. The
older [first passes](oracle/sweeps.tsv) and
[equivalence notes](mutation-survivors.tsv) remain available. For a
single file run the following command from style, changing the filename.

```
kmutate svg/length.lsrk --root . --max 40 --jobs 2 --run 'python3 -B svg/oracle/run.py'
```

## Algorithms

K uses the shared SVG path reader for rendering and motion.
A path with a missing final coordinate retains complete segments
for rendering and is refused in CSS and motion. Each authored
command records its final segment even when an arc expands.
The public adapters copy coordinates into the separate Path,
AuthoredCommand and PathCommand carriers.

The shared K paint service reads authored theme rows, color
references, reports and fallbacks. K selects the filter grammar
from the web link state. The generated comparison checks both
the public picker and the internal grammar against Rust. The fixed replay checks tags, numbers, local
fragments and color request bounds. Color-dependent serialization
is also compared with the integrated examples.

Use binary32 bits for coordinates and preserve signed zeros.
Compare NaNs by class. The normalized diagonal uses base_sqrtf.
The comparison measures the host square root against libm 0.2.16
and uses libm for expected answers. Arc math shares the shapes
reference and its platform counters.

## Scaffolding

No scaffolding counts toward coverage. These are physical lines before
constant projection, excluding data files and parent helpers.

| Files | Lines |
|---|---:|
| oracle/bridge.inc and length.inc | 550 |
| oracle/adapter, including transform and view box provider adapters | 550 |
| oracle/examples.rs, grammar.rs, math.rs, reference.inc, published.inc and bench.inc | 1,280 |
| oracle/replay.lsrk, percent.lsrk and live.lsrk | 819 |
| oracle Python drivers, including the overlay | 940 |
| extra/run.py and extra/svg_typed.rs | 165 |
| check.sh | 28 |

The overlay removes the six modules' old private algorithms. It preserves
the Rust-facing declarations and tests. The shared provider adapter
projects affine and view box types in the scratch svg-parse crate.
The scratch calc module uses the owner's K adapter for authored
fallbacks. The Rust host lends registry contents, field values,
local insets, raw comparison nodes and link flags. Style and
property lookup, resolution, color syntax, appearance, text and
effect selection run in K. The provider adapters for color
registry entries come from colors and roles. No external CSS
parser performs SVG URL escaping in the overlay.

## Interface and ownership

The public names in the [style map](../README.md) group these entry points.
The table distinguishes the K implementation names from the public Rust
surface, including aliases exported from svg/mod. See coverage.csv for
what is live in the overlay. Each packed value belongs to the calling
snapshot. A parser owns unpublished scratch and never retains input loans.
The caller supplies output capacity, retries short writes and releases
the committed buffer. Rust ABI mirrors own their final Vec, Box or String.

| Rust surface | K counterpart | State and lifetime |
|---|---|---|
| length, path, shape, transform, filter | SVG modules listed in SOURCES.txt | Single combined style library |
| ATTRIBUTE_LENGTH_DIAGNOSTIC, Length::ZERO, ABSOLUTE_UNITS | KS_SVG_LENGTH_DIAGNOSTIC, KS_SVG_LENGTH_ORIGIN, KS_SVG_LENGTH_NAMES and ks_svg_unit | Static bytes and scales |
| AttributeLength {list,keywords}, of, accepts | ks_svg_attribute_kind, ks_svg_attribute_snapshot, ks_svg_attribute | Schema selection and borrowed keyword spans |
| Length {Units,Percent}, parse, resolve, dimension, prop | ks_svg_length, ks_svg_resolve, ks_svg_to_dimension, ks_svg_prop | Packed tag and binary32, copied KsDimension |
| Viewport {env,width,height}, diagonal, x, y, d, coord, resolve | ks_svg_diagonal, ks_svg_viewport modes 0 through 4 | Borrow environment and its comparison owner for a call |
| Path, Seg, parse_d, parse_d_commands, parse_d_whole, parse_points | SvgPath, SvgSeg, ks_svg_read, ks_svg_points | Ordered segments, ends and coordinate pairs |
| parse_d_authored, parse_d_motion | ks_svg_motion | One absolute verb and argument row per command |
| geometry, circle, ellipse, dash_scale | ks_svg_shape_input, ks_svg_shape_radius, ks_svg_style_input, ks_svg_prop_text, ks_svg_shape_geometry, ks_svg_vertex, ks_svg_shape, ks_svg_path_scale | Borrow props and style dimensions, publish segment rows or a scalar |
| view_box, ViewBox, view_box_transform | ks_svg_view_box, SvgBox, svg_view_box_transform | Four coordinates and optional matrix by value |
| Affine, TransformFn, TransformList, IDENTITY, apply, invert, is_identity, mul, rotate, scale, translate | vendor svg-parse SvgAffine, SvgTransform, svg_parse_transforms, svg_identity and corresponding svg_ operations | Provider owns matrix and transform logic |
| TransformFn::matrix and TransformList::MAX, parse, matrix, is_finite, css | svg_function_matrix, SVG_MAX, svg_parse_transforms, svg_matrix, svg_is_finite, svg_css | Seven words per authored operation |
| TransformOrigin {x,y}, default, SVG, parse, css, is_finite, centred, resolve, point | ks_transform_origin_default, KS_TRANSFORM_ORIGIN_SVG, ks_svg_origin, ks_svg_origin_css, ks_svg_origin_snapshot, ks_transform_origin_centred, ks_transform_origin_point | Two dimensions by value, borrowed reference box |
| Paint {None,CurrentColor,Color,Url}, PaintFallback {Default,None,CurrentColor,Color}, BLACK, WHITE, default | KsPaint, KsPaintFallback, ks_svg_paint_snapshot, KS_PAINT_BLACK, KS_PAINT_WHITE | Copied local fragment and retained color under snapshot |
| Paint::parse, css, wire, fallback, resolve | ks_svg_paint, ks_svg_authored, ks_svg_color, ks_svg_color_text, ks_svg_paint_css, ks_paint_fallback, ks_paint_resolve, ks_svg_appearance | Color service holds registry and appearance |
| PaintOrder, default, parse, css | ks_paint_order_default, ks_svg_order, ks_svg_order_snapshot, ks_svg_order_css | Three packed bytes |
| MarkerRef, default, parse, css, url | ks_svg_paint marker mode, ks_svg_marker_snapshot, ks_svg_paint_css, ks_marker_ref_url | Optional local fragment |
| DashArray, default, MAX, parse, css, pattern | ks_svg_dash, ks_svg_dash_snapshot, KS_DASH_ARRAY_MAX, ks_svg_dash_css, ks_svg_pattern | Published binary32 prefix |
| FilterFn {Url,Blur,Brightness,Contrast,DropShadow,Grayscale,HueRotate,Invert,Opacity,Saturate,Sepia}, FilterList, default, parse, grammar | ks_svg_effect_list, ks_svg_filter_row, ks_filter_list_parse, ks_svg_filter | Ordered six-word rows and retained fragment or color, effects owner holds link |
| FilterList::css, wire, is_finite, is_none | ks_filter_list_css, ks_filter_list_wire, ks_filter_list_is_finite, ks_filter_list_is_none | Borrow list and color text until serialization completes |

Both workloads compare the seven answers and the checksum in every
sample. See [baseline.json](baseline.json) for the measured runs.
