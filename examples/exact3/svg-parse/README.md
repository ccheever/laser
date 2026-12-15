# exact-svg-parse in Laser K

Experimental interface for Exact3 fa6a2bcc. Join the modules in build order
to share record types. The five Rust modules and lib.rs reexports map to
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

Run from the lane checkout with the pinned compiler and Exact3 tree,
Rust 1.100.1, Python 3, Node, Clang and wasm-ld available.

```bash
source /home/ccheever/k-port/lanes/svg-parse/lane-env.sh
cd "$LANE_ROOT/laser/examples/exact3/svg-parse"
./check.sh
./check.sh bench
```

The first command rebuilds the reference, regenerates test vectors and
runs the checks in [evidence.json](evidence.json). The isolated mutations
take several minutes. Only a runtime test failure counts as a rejection.
The second command prints paired times and allocation counts for one
rectangle. Both leave compiler outputs and the integration tree in
`$LANE_ROOT/scratch`. The lane's Rust source is read-only throughout.

[oracle/reference.sh](oracle/reference.sh) builds the original crate
offline and [oracle/vectors.rs](oracle/vectors.rs) reads the strings in
both test files, expands the repeated URL input, adds the numeric ID probes
and records answers using the original APIs. The result is a reproducible
K test source in scratch. Its digest and that of the complete schema
vector are in the evidence record. [oracle/replay.lsrk](oracle/replay.lsrk)
compares those bytes and lengths. Local tests exercise invalid UTF-8 and
retry after a short loan. [oracle/check.rs](oracle/check.rs) runs larger
native sweeps independently of the three-arm replay.

[oracle/run.sh](oracle/run.sh) specifies the module order. All SVG records
live in [types.lsrk](types.lsrk). The files in vendor/ are unchanged
dependencies from the merge recorded in [vendor/revision](vendor/revision).
The generator uses the JSON subset in [build.lsrk](build.lsrk) for the
pinned schema. It skips unrelated values and expects unescaped ASCII
identifiers. The host reads and writes files and supplies disjoint storage.
The adapter in [oracle/adapter](oracle/adapter) emits Rust type declarations
from K constants, links generated bindings and converts Rust-owned
collections. Rust's original lib.rs exports and tests remain in the scratch
copy. Every parser body there calls K. Rust const evaluation of the
adapter's pack_rgba is unavailable because the generated FFI is runtime
only. No shipping dependency was switched.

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

The eight Rust rows total 1,543 lines. Seven source and build files account
for 1,448 lines and one replayed test file accounts for 95. Scaffolding is
excluded. The oracle has 1,423 lines including inputs, mutations and the
benchmark, plus 415 lines for the adapter including overlay generation.
The top-level check script is another 20 lines. Rust bindings, generated
IDs and generated test data are build outputs.
