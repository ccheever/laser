# SVG style values

Use the [parent environment](../README.md) and run ./check.sh
from this directory. See the [ABI](NOTES.md) for buffer sizing,
the [coverage table](coverage.csv) for the remaining Rust code
and [observations](research.md) for test outcomes. To repeat a
sweep for each file in SOURCES.txt use this command from the
parent, changing the file argument each time.

```
kmutate svg/length.lsrk --root . --run 'python3 -B svg/oracle/run.py'
```

K uses the shared SVG path reader for rendering and motion.
A path with a missing final coordinate retains complete segments
for rendering and is refused in CSS and motion. Each authored
command records its final segment even when an arc expands.
The public adapters copy coordinates into the separate Path,
AuthoredCommand and PathCommand carriers.

K's filter and paint readers issue color requests. The generated
differential completes them with the same Rust color service as
the forwarder. It compares the entire typed result with the
original grammar. The fixed replay checks tags, numbers, local
fragments and color request bounds. Color-dependent serialization
is also compared with the integrated examples.

Use binary32 bits for coordinates and preserve signed zeros.
Compare NaNs by class. The normalized diagonal uses base_sqrtf.
The comparison measures the host square root against libm 0.2.16
and uses libm for expected answers. Arc math shares the shapes
reference and its platform counters.

The adapters use 277 Rust lines in bridge.inc and 164 in
length.inc before constant projection. The 71-line Python overlay
supplies the remaining method replacements. The observer and
constant projection scripts take 11 and 21 lines. The stock
examples, generated comparison, reference helpers and math
counter use 738 Rust lines. These are excluded from coverage.

To stress values constructed outside the CSS grammar, use
`python3 -B extra/run.py` from this directory after a group check
with its CARGO_TARGET_DIR. The additional 147 Rust lines compare
random dash patterns, transform resolutions and filter argument
bits. Every 64th case also checks both string writers, including
nonfinite values.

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
| ATTRIBUTE_LENGTH_DIAGNOSTIC, Length::ZERO, ABSOLUTE_UNITS | KS_SVG_LENGTH_DIAGNOSTIC, ORIGIN, NAMES and ks_svg_scale | Static bytes and scales |
| AttributeLength {list,keywords}, of, accepts | ks_svg_attribute_kind, ks_svg_attribute | Schema selection and borrowed keyword spans |
| Length {Units,Percent}, parse, resolve, dimension, prop | ks_svg_length, ks_svg_resolve, ks_svg_to_dimension, ks_svg_prop | Packed tag and binary32, copied KsDimension |
| Viewport {env,width,height}, diagonal, x, y, d, coord, resolve | ks_svg_diagonal, ks_svg_view modes 0 through 4 | Borrow environment and its comparison owner for a call |
| Path, Seg, parse_d, parse_d_commands, parse_d_whole, parse_points | SvgPath, SvgSeg, ks_svg_read, ks_svg_points | Ordered segments, ends and coordinate pairs |
| parse_d_authored, parse_d_motion | ks_svg_motion | One absolute verb and argument row per command |
| geometry, circle, ellipse, dash_scale | ks_svg_shape_geometry, ks_svg_shape, ks_svg_shape_dash_scale | Borrow props and style dimensions, publish segment rows or a scalar |
| view_box, ViewBox, view_box_transform | ks_svg_view_box, SvgBox, svg_view_box_transform | Four coordinates and optional matrix by value |
| Affine, TransformFn, TransformList, IDENTITY, apply, invert, is_identity, mul, rotate, scale, translate | vendor svg-parse SvgAffine, SvgTransform, svg_parse_transforms, svg_identity and corresponding svg_ operations | Provider owns matrix and transform logic |
| TransformOrigin {x,y}, default, SVG, parse, css, is_finite, centred, resolve, point | ks_transform_origin_default, KS_TRANSFORM_ORIGIN_SVG, ks_svg_origin, ks_svg_origin_css, ks_transform_origin_is_finite, ks_transform_origin_centred, ks_transform_origin_point | Two dimensions by value, borrowed reference box |
| Paint {None,CurrentColor,Color,Url}, PaintFallback {Default,None,CurrentColor,Color}, BLACK, WHITE, default | ks_svg_paint tags, KS_PAINT_BLACK, KS_PAINT_WHITE | Copied local fragment and retained color under snapshot |
| Paint::parse, css, wire, fallback, resolve | ks_svg_paint, ks_svg_paint_css, ks_paint_fallback, ks_paint_resolve | Color service holds registry and appearance |
| PaintOrder, default, parse, css | ks_svg_order, ks_svg_order_css | Three packed bytes |
| MarkerRef, default, parse, css, url | ks_svg_paint marker mode, ks_svg_paint_css, ks_marker_ref_url | Optional local fragment |
| DashArray, default, MAX, parse, css, pattern | ks_svg_dash, KS_DASH_ARRAY_MAX, ks_svg_dash_css, ks_svg_pattern | Published binary32 prefix |
| FilterFn {Url,Blur,Brightness,Contrast,DropShadow,Grayscale,HueRotate,Invert,Opacity,Saturate,Sepia}, FilterList, default, parse, grammar | ks_filter_list_parse, ks_svg_filter | Ordered six-word rows and retained fragment or color, effects owner holds link |
| FilterList::css, wire, is_finite, is_none | ks_filter_list_css, ks_filter_list_wire, ks_filter_list_is_finite, ks_filter_list_is_none | Borrow list and color text until serialization completes |

The SVG timing workload will parse and serialize a mix of valid and
invalid transform origins. Compare outputs before timing, alternate
optimized builds after warmup and record paired medians, Rust controls
and peak RSS. The parent retains the ordered fallback workload.
