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
