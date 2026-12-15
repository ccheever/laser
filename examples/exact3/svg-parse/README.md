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

Use the Exact3 checkout at fa6a2bcc with its Rust toolchain, Laser at
dc92ac9b and its matching Lean checker, Python 3, Bash, Clang and Cargo's
offline dependencies. Supply absolute paths for `LASER`, `LASER_LEAN_CHECK`,
`LASER_CACHE_DIR`, `RUST_TREE` and `CARGO_TARGET_DIR`. The optional
`LASER_PIN` identifies the compiler revision and defaults to the revision
above. The runner compares checksums of the two executables before and
after the checks. Run these commands from this directory or invoke the
scripts by path from another working directory.

```bash
./check.sh
./check.sh bench
bash oracle/reference.sh arcs
```

The check writes [evidence.json](evidence.json). On Linux x86-64 it exits
1 because the audit arcs differ. See [AUDIT-RESPONSE.md](AUDIT-RESPONSE.md)
for the failing comparisons. The benchmark times a single rectangle.
The last command needs only the Rust tree, Cargo and its output directory.
Compare its output with [the Linux words](oracle/linux-x86_64.txt).
To replay the three audit arcs alone on all three K test arms, use
`bash oracle/reference.sh replay-arcs`. This diagnostic exits 1 on Linux
with 0/3 passed. The full check measures the same inputs directly over
the native ABI and also reports command ends and raw row differences.

Build the runtime library without any Rust sources or schema input using
[the join script](join.sh). The following example uses a fresh directory.

```bash
mkdir -p "$LASER_CACHE_DIR/svg-standalone"
out="$LASER_CACHE_DIR/svg-standalone"
./join.sh >"$out/svg.lsrk"
"$LASER" build "$out/svg.lsrk" --release --lean --target=native64 \
    --emit-abi "$out" --static-lib "$out/libsvg.a"
```

Check outputs, including the integration copy, go under
`$CARGO_TARGET_DIR/svg-parse`. The full check requires Node and wasm-ld
for linking and running Wasm. On a host lacking wasm-ld, native builds,
generation, differential tests, both Lean verifications, mutations and
integration still run. The evidence records the unavailable link and
omits Wasm execution counts. The benchmark needs only native tools.

[oracle/reference.sh](oracle/reference.sh) builds the original crate
offline. [oracle/vectors.rs](oracle/vectors.rs) reads the strings in
both test files, expands the repeated URL input, adds numeric ID probes
and records answers using the original APIs. [oracle/replay.lsrk](oracle/replay.lsrk)
compares those bytes and lengths. Local tests exercise invalid UTF-8 and
retry after a short loan. [oracle/check.rs](oracle/check.rs) runs larger
native sweeps independently of the three-arm replay. Only a runtime test
failure counts as a mutation rejection. [oracle/adapter_check.rs](oracle/adapter_check.rs)
compares caller-built geometry, viewport mappings and one million arcs
through the adapter. [oracle/arcs.rs](oracle/arcs.rs) reports each audit
arc separately, including the original command ends and segment bits.

All SVG records live in [types.lsrk](types.lsrk). The files in vendor/
are unchanged dependencies from [the recorded revision](vendor/revision).
As in num, the join selects only the UTF-8 decoder and validator in
base snapshot 002. Use `./join.sh schema` for the K schema generator.
[generated.lsrk](generated.lsrk) contains the K generator's output.
During verification, native and available Wasm runs must regenerate it
byte for byte. The generator targets the JSON subset in the pinned schema.
It skips unrelated values and expects unescaped ASCII identifiers.
The host supplies files and disjoint storage. [The adapter](oracle/adapter)
emits Rust declarations from the K wire constants and obtains IDENTITY,
SCALED_ARC_LIMIT and MAX from K. The original lib.rs exports and tests
stay in the integration copy. Rust const evaluation of pack_rgba is
unavailable through the runtime FFI. Shipping Rust remains unchanged.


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

The eight files total 1,535 newline characters at the Rust pin. Rung 3
covers six complete files (804 lines) and one replayed test (94 lines).
The 637 lines of path.rs remain partial at rung 1. The oracle has 1,805
lines including data, mutations and the benchmark. The adapter adds 418.
The top-level check and join scripts have 29 and 14 lines. These counts
exclude generated bindings and generated test data. The committed K IDs
are part of the K build.
