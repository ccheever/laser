# Corners, shapes and clips

Run `./check.sh` with the environment in [PORTING.md](../../../PORTING.md).
Set `RUST_TREE` to the pinned Rust checkout for comparison. When it
is absent, the check accepts the shared `EXACT3_BASE` environment setting.
The runner reads the commit from `laser --version` and compares it with
`K_PIN` or `LASER_PIN`. A source archive needs no Git metadata.
Use `./check.sh build` for K alone and `./check.sh bench` for paired
timing and peak RSS. The parent joins [SOURCES.txt](SOURCES.txt) in order.
[NOTES.md](NOTES.md) specifies the table layouts and failure codes.
The table below gives the public interface. [Coverage](coverage.csv)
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
The example, generator, math and zero probes contain 811 Rust lines and
the benchmark 53. The [adapter](oracle/adapter) has 367 Rust lines.
The group uses 573 Python lines for the overlay and check drivers.
These counts exclude the lead's shared harness and generated bindings.
None contributes to coverage.

The runner writes `evidence.json` or `build.json` in
`$CARGO_TARGET_DIR/ks-shapes`. It prints the output path on exit.
Benchmarks write `shapes-bench/ks-shapes/baseline.json` under the same
target directory. Verification leaves tracked files untouched. Use
an absolute scratch directory outside the exported source tree.

Run `./check.sh sweep` to recreate the recorded mutation checks when the
shared K replay or its inputs change. The quick stage checks the
recorded vectors before running the full three-arm replay on survivors.
The clip sweep adds the [rule and URL tests](oracle/clip_tests.lsrk).
The regular check runs them on all four builds. An isolated change to
that file only invalidates the clip sweep and manual controls.
Review the results in `$CARGO_TARGET_DIR/ks-shapes/mutation` and copy
`sweep.json` and `sweeps.tsv` into `oracle/` when refreshing the record.
Each invocation of `./check.sh` verifies the input and result hashes. See
[the raw results](oracle/sweeps.tsv) and [equivalences](mutation-survivors.tsv).
The isolated check builds all landed groups together for name and type
checking. It runs the original suites against only the shapes overlay.
The parent check also consumes the group through its joined runner.

The replay compares computed NaNs by class. Every other floating-point
result is compared bit for bit, including both signs of zero.
The optimized [zero probe](oracle/zero.rs) compares min and max on
all four zero pairs with the target-specific K behavior. The generated
differential also checks the original Rust radius limit on those pairs.

The integrated Rust types expose their original signatures. The retained
representations are K rows. Only callers borrowing Rust enums or command
slices need the lazy typed projections. The corner constants stay available
at Rust compile time. Their spelling, origin and numeric values are compared
with K. The existing effects owner supplies the link decision when routing
a clip. A Wasm caller supplies the session's current link bit to K.
The Rust adapter uses OnceLock for the session switch and the lifetime
of static errors. Storage crossing the ABI must fit u32 slice extents.
The path provider needs nine scratch words per authored command and seven
per emitted segment. Capacity doubles up to the u32 maximum. A further
growth request returns zero and the adapter refuses the path. Lengths
are checked before allocating CSS output or entering K. Inputs beyond
the shared slice contract require a paged interface. No multi-gigabyte
paths were allocated in the checks.

The benchmark workload is ordered corner, shape and clip parsing,
canonical serialization and release with both valid and invalid inputs.
Compare complete answers before timing. Rotate release Rust, the K overlay
and a second Rust control after warmup. Report raw pairs, peak process RSS
and the median paired change as a baseline only.
