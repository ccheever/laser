# Contract lowering · graphics

The interfaces below belong to the graphics group of [the lowering plan](../PLAN.md).
The six paths in coverage.csv track implementation and evidence separately.
All Rust entries are crate-private. The Rust caller owns the syntax generation,
the job and the published Plan. A synchronous K call borrows UTF-8 bytes and
indices into that generation and stages output in disjoint caller storage.
The caller discards unpublished output on capacity failure and retries with
fresh space. No borrowed pointers survive return.

| Rust item | K entry | State and publication |
|---|---|---|
| svg::FE | CL_GRAPHICS_FE | K immutable tag order |
| svg::is_element, in_svg | cl_svg_is_element, cl_svg_in_svg | K membership, caller supplies enclosing depth and parent |
| svg::is_length_prop, svg_only_prop | cl_svg_is_length_prop, cl_svg_only_prop | K property tables and tag target |
| svg::refused_tag | cl_svg_refused_tag | K selects refusal text |
| Lowerer::declare_keyframes | cl_svg_declare_keyframes | K builds CSS and errors, builder publishes successful names and properties |
| Lowerer::check_svg, svg::check_svg_with, check_svg_content | cl_svg, cl_svg_with, cl_svg_content | K selects first placement, length or motion error in visit order |
| Lowerer::compose_animation | cl_svg_compose_animation | K stages replacement and retained rows |
| svg::coerce_lengths, check_authored_names | cl_svg_coerce_lengths, cl_svg_check_authored_names | K selects internal spellings, conversions and first conflict |
| svg::animation_reason | cl_svg_animation_reason | K motion refusal selection |
| svg::plain_svg, constant_children | cl_svg_plain, cl_svg_constant_children | K owns walk, eligible branches and limit ordering, caller owns fold memo |
| svg::hoist::hoist_conditional_svg and re-export | cl_svg_hoist | K stages the distributed tree and counts arms, caller materializes syntax using original row IDs |
| symbols::role_by_apple_name | cl_symbols_apple | K static role directory |
| symbols::roles, constant, literals | cl_symbols, cl_symbols_constant, cl_symbols_literals | K walks expressions, emits replacements and icon use, assets retains used names |
| symbols::image_source, aliases, check | cl_symbols_image_source, cl_symbols_aliases, cl_symbols_check | K orders alias and platform warnings separately and selects first invalid role |
| symbols::ink::symbol_ink and re-export | cl_symbols_ink | K selects ordered currentcolor and guarded replacement expressions with original spans |
| symbols::tint::symbol, tinted, tints and re-export | cl_symbols_symbol, cl_symbols_tinted, cl_symbols_tint | K classifies sources and owns native-face, place and warning state |

Run `bash check.sh` with LASER, LASER_LEAN_CHECK, RUST_TREE, CARGO_TARGET_DIR
and LASER_CACHE_DIR set. The intended benchmark is repeated SVG element
classification over the same ordered tag corpus, with alternating paired
wall times and process peak RSS. No shipping performance claim.
The initial oracle contains 32 Rust lines plus the Python replay driver. No adapter in this checkpoint.

## Conditional projection

`cl_svg_plain`, `cl_svg_constant_children` and `cl_svg_hoist` share
a preorder of six u32 words per node (kind, exclusive end, else start,
tag start, tag length, when tag). An element is 1, a when 2, other
nodes 0. The caller lends a complete tree, tag bytes and owner tags.
K visits only eligible conditions and requests one missing decision
by occurrence. The caller supplies dynamic, yes, no, visits, depth or
bytes (1–6) and retains that reply for the walk. A request never
consumes a second charge for a known occurrence. Results use a count
of following words, then node/limit pairs for folding, or prefix
instructions for hoisting. A branch (1, node) has two subtrees. A leaf
(0, count, nodes…) wraps a nonempty list in the source SVG. A zero
count omits the wrapper. Discard scratch on any incomplete result.
