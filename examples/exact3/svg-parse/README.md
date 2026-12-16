# exact-svg-parse in Laser K

See [EXPORTS.md](EXPORTS.md) for the stable K imports used by style,
the files to vendor and the retention contract. The shared modules
build directly from a sibling K consumer without Rust or a join step.

Experimental interface for Exact3 fa6a2bcc. The standalone build joins
the modules in build order to share record types. The five Rust modules and lib.rs reexports map to
the same K definitions. K owns parsing, numeric conversion, geometry,
generation, errors and publication. Inputs are borrowed UTF-8 bytes for
one call. The caller owns input lifetime and lends bounded storage for
variable outputs. K allocates rows in that storage, maintains the only
write cursor and returns the published length. Discard scratch beyond that
length. On capacity failure retry from the beginning with more storage.
No outstanding loans, jobs, credits or mutable globals survive the call.

| Rust public item | K counterpart | State and result owner |
|---|---|---|
| build.rs generation | svg_generate | K reads the schema and writes K source. Host transports files. |
| ids::NodeType, PropId, StyleId and every variant | SVG_NODE_*, SVG_PROP_*, SVG_STYLE_* | K generated wire constants with the Rust variant spellings |
| NodeType::from_wire, PropId::from_wire, StyleId::from_bit | svg_node, svg_prop, svg_style | K checked u32 IDs, invalid sentinel 0xffffffff |
| NodeType::is_svg_element, svg_tag | svg_element, svg_tag | K predicate and tag writer |
| COLOR_ROLES | SVG_ROLES | K generated immutable list |
| color::pack_rgba, parse_hex, parse_srgb, top_level_comma | svg_pack_rgba, svg_parse_hex, svg_parse_srgb, svg_top_level_comma | K packed channels, optional values and byte index |
| ParsedColor::{Fixed, LightDark, Unsupported}, parse_color_value | SvgPaint, svg_parse_color_value | K tag and two u32 values, unsupported reason by tag |
| SvgPaint::{None, CurrentColor, Color, Url}, SvgPaint::parse | SvgPaint, svg_parse_paint | K paint tag, colour payload or URL byte range in borrowed input |
| transform::Affine, IDENTITY, mul, invert, apply, translate, scale, rotate, is_identity | SvgAffine, svg_identity, svg_mul, svg_invert, svg_apply, svg_translate, svg_scale, svg_rotate, svg_is_identity | K six f32 coefficients, optional inverse and point values |
| transform::parse_length | svg_parse_length | K optional f32 |
| TransformFn::{Matrix, Translate, Scale, Rotate, Skew}, matrix | SvgTransform, svg_function_matrix | K tagged arguments and matrix |
| TransformList, MAX, parse, matrix, is_finite, css | K row sequence, SVG_MAX, svg_parse_transforms, svg_matrix, svg_is_finite, svg_css | K owns order, limit, composition, formatting and write counts |
| view_box::ViewBox {x,y,width,height}, parse_view_box, view_box_transform | SvgBox, svg_parse_view_box, svg_view_box_transform | K optional box and affine |
| path::SCALED_ARC_LIMIT | SVG_SCALED_ARC_LIMIT | K f64 constant |
| Seg::{Move, Line, Cubic, Close}, Path | SvgSeg and sequence of segment rows | K staged command, finite checks and prefix commit |
| AuthoredCommand {verb,args}, parse_d_commands, parse_d, parse_d_whole, parse_d_authored | svg_parse_d returns segment and command counts and whole status, writes verbs, seven absolute f32 arguments widened on read, and exclusive segment ends | K single parse, prefix for d and commands, whole and nonempty required for whole and authored |
| parse_points, Path::polyline | svg_parse_points, svg_polyline | K point pairs and segment rows |
| Path::length, bounds, transformed | svg_length, svg_bounds, svg_transformed | K subdivision stack, extrema and mapped segments |

Rust in oracle/ is test scaffolding only. Shipping code stays unchanged.

## Reproduce

Supply the Exact3 tree in `RUST_TREE`, its commit in `EXACT3_PIN`, the
compiler and matching checker in `LASER` and `LASER_LEAN_CHECK`, and the
compiler commit in `K_PIN`. Set `CARGO_TARGET_DIR` and `LASER_CACHE_DIR`
to scratch directories outside the input trees. The pinned Rust toolchain
must be active for Cargo and rustc. The check uses Bash, Python 3, Clang,
an offline Cargo registry, and Node with wasm-ld when available. On macOS
it uses llvm-ar and Apple's native linker for compatibility with SDK stubs.
The actual Rust version, host and pins are in [evidence.json](evidence.json).

```bash
./check.sh
./check.sh bench
bash oracle/reference.sh replay-arcs
```

The first command harvests, verifies, runs mutations, and integrates.
Any failed comparison with the pinned math reference fails the check.
The benchmark times 20,000 calls to parse a rectangle. The last command
isolates the four reported arcs. All scripts locate inputs relative to
their own directories. Output other than the evidence record goes under
`$CARGO_TARGET_DIR/svg-parse`. Without wasm-ld the check still verifies
both targets with Lean and runs native tests, mutations and integration.
The evidence marks Wasm execution as unavailable.

To build without any Rust source, use the committed K inputs alone.
The native archive requires an ar that accepts the deterministic flag.

```bash
out="$LASER_CACHE_DIR/svg-standalone"
mkdir -p "$out"
./join.sh >"$out/svg.lsrk"
"$LASER" build "$out/svg.lsrk" --release --lean --target=native64 --emit-abi "$out"
./join.sh schema >"$out/schema.lsrk"
"$LASER" build "$out/schema.lsrk" --release --lean --target=native64 --emit-abi "$out"
```

[The join](join.sh) includes the base 002 UTF-8 decoder and validator,
the num and color parsers, and six unchanged files from base/libm at
[the vendor revision](vendor/revision). [generated.lsrk](generated.lsrk)
holds the schema IDs. Native and available Wasm runs regenerate those
bytes. The reader accepts the pinned schema's unescaped ASCII identifiers
and skips unrelated values. The host provides files and disjoint storage.

## Reference and comparisons

[reference.py](oracle/reference.py) copies the pinned SVG sources into
scratch. It changes only the eight platform math calls listed there.
[The second Cargo package](oracle/Cargo.toml) links libm 0.2.16. Both
builds use the original schema output and Exact3 dependencies. The
unmodified crate also runs its own tests. It supplies the platform
observations in [math.rs](oracle/math.rs) and
[adapter_check.rs](oracle/adapter_check.rs). Platform counts and maximum
ULP distances are reported separately. The arc distance covers cases
with equal segment counts, using ordered binary32 words across zero.

[vectors.rs](oracle/vectors.rs) harvests the two Rust test sources and
adds boundaries and deterministic cases. [replay.lsrk](oracle/replay.lsrk)
checks output words, failure, progress and order. NaN results compare by
class. All other values compare bit for bit, including signed zeros.

Rust floating-point `min` and `max` allow either operand when both
compare equal. Opposite signed zeros compare equal, so the optimized
instructions chosen for the target can change the sign of the result.
[The join](join.sh) selects one shared color constant using
`SVG_TARGET` or, by default, `clang -dumpmachine`.

- [platform_x86_64.lsrk](vendor/color/platform_x86_64.lsrk) sets
  `COLOR_RIGHT_TIE` to true. The pinned x86-64 Rust build selects
  the second operand for both extrema, as x86 MIN and MAX do.
- [platform.lsrk](vendor/color/platform.lsrk) sets it to false on
  other targets. This matches the arm64 numeric minimum and maximum
  instructions used by macOS Rust, which give −0 for min and +0 for
  max in either order.

The rule affects `bounds()` and tied viewport scales. Native and Wasm
use the same joined source, so a Wasm module keeps the build profile
wherever it runs. `check.sh` identifies the file in that source and
records its path as `signed_zero_profile` in [evidence.json](evidence.json).
For example, a move to (+0,+0) followed by a line to (−0,−0) gives
a negative-zero origin on both hosts. Reversing them gives +0 on
x86-64 and −0 on arm64. For a 24-square box with viewport (−0,+0),
meet uses +0 on x86-64 and −0 on arm64. Every build replays the
same profile as its host oracle.

The compressed vectors freeze the arm64 run for Rust-free mutation
testing. Run from this directory with a Wasm linker and Node.

```bash
kmutate path.lsrk --root "$PWD" --run 'bash oracle/mutation-check.sh'
kmutate build.lsrk --root "$PWD" --run 'bash oracle/mutation-check.sh schema'
```

The normal gate checks the regenerated host vectors on all three
native arms and the linked Wasm module. The isolated runtime mutations
use Lean-checked development Wasm when available. The schema mutations
and native fallback use laser test. A compile error cannot earn a
mutation rejection. [Mutation notes](mutation-survivors.tsv) explain
equivalent edits. The larger native sweeps also check 1,000,000 arcs,
caller-built geometry, and the two extreme rotations.
[The native parser check](oracle/check.rs) uses seed `0x53564733`
for one million rounds. Each round compares a path, point list, length,
transform list, view box and mapping, hex string and paint with Rust.
The paint comparison also checks color, sRGB and top-level comma parsing.
The generator mixes valid inputs with truncated numbers, controls and
invalid suffixes. K tests cover invalid UTF-8 outside Rust's `&str` domain.

The [adapter](oracle/adapter) emits Rust declarations for the K wire
constants and obtains IDENTITY, SCALED_ARC_LIMIT and MAX from K.
Function bodies call K at runtime. Rust const evaluation of pack_rgba is
unavailable across the FFI. The integration tree retains the original
lib.rs exports and tests. Shipping Rust stays in place.

## Storage

All rows are u32 words. Floating entries hold f32 bits. Indices and counts
are u32. Use round-to-nearest-even, gradual underflow and no contraction.
The default Laser builds use `-ffp-contract=off`. Publish nothing after
a trap. Its exact charge is unknown.

- Path segments use seven words. Tags 1 through 4 mean Move, Line, Cubic
  and Close. The next four words hold the two control points, the last
  two the endpoint. Each command uses nine words for the uppercase verb,
  seven arguments and the exclusive end. The whole flag includes the
  nonempty requirement. On full, counts still describe complete commands.
- Points use x and y. Transform rows use a tag from 1 through 5 in Rust
  declaration order followed by six arguments padded with zeros. Writers
  return a row count, 0xfffffffe for short row storage or 0xffffffff for
  rejection. The CSS and tag byte writers return 0xffffffff on refusal.
  Pass initialized rows of the corresponding type to geometry readers.
- Hex and sRGB use bit 32 for success. Paint tags 0 through 9 mean invalid,
  fixed, light-dark, role, platform, profiled, wide-gamut, none,
  currentColor and URL. The two payloads carry colours or a half-open URL
  range in the original input. The caller must copy the ID to retain it.

## Accounting

Seven implementation files cover 1,441 Rust lines and one replayed
test file covers 94, all at rung 3. The counts use newline characters.
The oracle has 2,835 lines including the package manifest, test data,
scripts and seeds, excluding compressed vectors and generated bindings.
The adapter adds 418 lines. The top-level check and join scripts add
28 and 20. None of this scaffolding counts as ported Rust.
