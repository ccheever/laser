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
| Corner, Superellipse, AppleContinuous | KsCorner returned by ks_corner_at | One binary32 payload or the continuous tag |
| CornerShape, .0, Default | KsCornerShape, ks_corner_view, ks_corner_shape_default | Inline in the snapshot |
| link, CornerShape::parse | ks_corner_register, ks_corner_dispatch | KsGrammar shared with clips, native starts linked |
| KEYWORDS | KsCornerKeyword, ks_corner_keywords | K supplies spelling, code and attribution to the constant generator |
| APPLE_EXTENT, APPLE_ON_THE_WEB | ks_corner_apple_extent, ks_corner_apple_on_the_web | K constants |
| CornerShape::check, css | ks_corner_shape_check, ks_corner_shape_css | Parser stages four words, caller retains successful value and CSS |
| CornerShape::is_round, is_apple_continuous | ks_corner_shape_is_round, ks_corner_shape_is_apple_continuous | Borrowed words |
| outline, inner_outline, apple_radius_limit | ks_corner_outline, ks_corner_inner_outline, ks_corner_apple_radius_limit | K owns sampling, transforms and ordered segment publication, caller takes the path |
| ShapeLength (Px, Percent), ShapeRadius (Length, Closest, Farthest) | ks_shape_length_at and ks_shape_radius_at return KsShapeLength and KsShapeRadius | Values inline in the shape |
| BasicShape (None, Circle, Ellipse, Inset, Polygon), CssShape::parse, css | ks_css_shape_parse, ks_css_shape_css | K owns geometry, polygon pairs, rule and position bit |
| ShapeOutside, Default, parse, css | ks_shape_outside_parse, ks_shape_outside_css | Self-contained shape prefix, default none |
| ShapeOutside::shape, is_none | ks_shape_outside_shape, ks_shape_outside_is_none | KsBasicShape view borrows the same prefix |
| ClipPath, Default, parse, grammar | ks_clip_register, ks_clip_dispatch, ks_clip_path_grammar | K selects the linked grammar, builds KsClipPath and publishes URL, rows or shape, default none |
| ClipPath::rule, url, commands | ks_clip_path_rule, ks_clip_path_url, ks_clip_path_commands, ks_clip_word_span, ks_clip_command_at | Borrow only the live payload of this clip |
| ClipPath::css | ks_clip_path_css | K writes into exclusive output, caller retries short buffers |

The Rust adapter supplies ABI buffers, typed projections and the public
Rust trait surface. A snapshot holds its storage through the last read.
Temporary buffers die on return. A failed parse publishes no value.
The reference example redirects the platform math methods in the original
corner and SVG path bodies to libm 0.2.16 and logs platform calls separately.
The original sources and manifests are restored before the Cargo tests.
The example, generator, math and zero probes contain 826 Rust lines. The
benchmark has 53 lines and the constant generator 23. The
[adapter](oracle/adapter) has 377 Rust lines.
The group uses 730 Python lines for the overlay and check drivers.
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
The regular check runs them on all four builds.
[Boundary tests](oracle/guards.lsrk) also run on all four builds. The
sweep driver tries each ambiguous operator position on surviving lines
and records the rejecting test separately from the original sweep.
The current record carries the unchanged outline sweep and its eight
manual controls with their original input hashes. Changing only
clip_tests.lsrk invalidates the clip sweep and manual controls.
Review the results in `$CARGO_TARGET_DIR/ks-shapes/mutation` and copy
`sweep.json` and `sweeps.tsv` into `oracle/` when refreshing the record.
Each invocation of `./check.sh` verifies the input and result hashes. See
[the raw results](oracle/sweeps.tsv) and [equivalences](mutation-survivors.tsv).
The check type-checks all landed groups together. It also imports the
lead-generated entry_parsers and effect_link API in a separate native
and Wasm test. See [the handoff](NOTES.md) for the temporary storage
ledger omission in that disposable build. Cargo runs the original
suites against the shapes overlay. Separate controls skip each K call
and perturb each successful result in disposable bindings, including
the calls used to generate Rust constants.
The parent check also consumes the group through its joined runner.

The replay compares computed NaNs by class. Every other floating-point
result is compared bit for bit, including both signs of zero.
The optimized [zero probe](oracle/zero.rs) compares min and max on
all four zero pairs with the target-specific K behavior. The generated
differential also checks the original Rust radius limit on those pairs.

The integrated Rust types expose their original signatures. The retained
representations are K rows. Only callers borrowing Rust enums or command
slices need the lazy typed projections. K generates the corner constants for
Rust at compile time. Rust synchronizes a single KsGrammar with a mutex
and forwards the existing effects link event in the disposable overlay.
K registers the two grammars and selects the parser on native and Wasm.
OnceLock holds borrowed projections and static error messages. Storage crossing the ABI must fit u32 slice extents.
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
