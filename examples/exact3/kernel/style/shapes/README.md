# Corners, shapes and clips

Run `./check.sh` with the environment in [PORTING.md](../../../PORTING.md).
Use `./check.sh build` for K alone and `./check.sh bench` for paired
timing and peak RSS. The parent joins [SOURCES.txt](SOURCES.txt) in order.
[NOTES.md](NOTES.md) specifies the table layouts and failure codes.
The table below gives the target interface. [Coverage](coverage.csv)
records what has actually passed.

| Rust item | K counterpart | State and lifetime |
|---|---|---|
| Corner, Superellipse, AppleContinuous | KsCorner packed by ks_corner_code | One binary32 payload or the continuous tag |
| CornerShape, .0, Default | Four ordered corner words, ks_corner_shape_default | Inline in the snapshot |
| link, CornerShape::parse | ks_corner_link, ks_corner_shape_parse | Application holds the one-way link bit, native starts linked |
| KEYWORDS | ks_corner_keywords | K holds spelling, code and attribution |
| APPLE_EXTENT, APPLE_ON_THE_WEB | ks_corner_apple_extent, ks_corner_apple_on_the_web | K constants |
| CornerShape::check, css | ks_corner_shape_check, ks_corner_shape_css | Parser stages four words, caller retains successful value and CSS |
| CornerShape::is_round, is_apple_continuous | ks_corner_shape_is_round, ks_corner_shape_is_apple_continuous | Borrowed words |
| outline, inner_outline, apple_radius_limit | ks_corner_outline, ks_corner_inner_outline, ks_corner_apple_radius_limit | K owns sampling, transforms and ordered segment publication, caller takes the path |
| ShapeLength (Px, Percent), ShapeRadius (Length, Closest, Farthest) | ks_shape_length, packed KsShapeLength and KsShapeRadius | Values inline in the shape |
| BasicShape (None, Circle, Ellipse, Inset, Polygon), CssShape::parse, css | ks_css_shape_parse, ks_css_shape_css | K owns geometry, polygon pairs, rule and position bit |
| ShapeOutside, Default, parse, css | ks_shape_outside_parse, ks_shape_outside_css | Self-contained shape prefix, default none |
| ShapeOutside::shape, is_none | ks_shape_outside_shape, ks_shape_outside_is_none | KsBasicShape view borrows the same prefix |
| ClipPath, Default, parse, grammar | ks_clip_path_parse, ks_clip_path_grammar | K admits the linked grammar, builds KsClipPath and publishes URL, rows or shape, default none |
| ClipPath::rule, url, commands | ks_clip_path_rule, ks_clip_path_url, ks_clip_path_commands | Borrow only the live payload of this clip |
| ClipPath::css | ks_clip_path_css | K writes into exclusive output, caller retries short buffers |

The Rust adapter supplies ABI buffers, typed projections and the public
Rust trait surface. A snapshot holds its storage through the last read.
Temporary buffers die on return. A failed parse publishes no value.
The reference example redirects the platform math methods in the original
corner and SVG path bodies to libm 0.2.16 and logs platform calls separately.
The original sources and manifests are restored before the Cargo tests.
The inherited examples and math probe contain 583 Rust lines and the
adapters contain 269. Neither contributes to coverage.

The benchmark workload is ordered corner, shape and clip parsing,
canonical serialization and release with both valid and invalid inputs.
Compare complete answers before timing. Rotate release Rust, the K overlay
and a second Rust control after warmup. Report raw pairs, peak process RSS
and the median paired change as a baseline only.
