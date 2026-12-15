# Contract lowering of assets

This group follows [the shared interface](../PLAN.md). The table fixes names and
ownership for the port. [Coverage](coverage.csv) records the delivered subset.
Run `./check.sh` with the environment in [PORTING](../../../PORTING.md) and
`RUST_TREE` set to the Exact3 checkout. Run `./check.sh bench` for repeated
optimized sfnt reads on identical in-memory faces, comparing the bit patterns
and reporting elapsed times per batch and process peak resident memory.

| Rust | K | Owner |
|---|---|---|
| font_axes::Axes { wght, wdth }, read | ClAxes, cl_font_axes_read | K scans the directory and publishes optional f32 pairs as bits into caller storage |
| sounds::Wav { frames, rate, channels }, parse, Lowerer::declare_sounds | ClWav, cl_sounds_parse, cl_declare_sounds | Job owns source set, bytes, digest and plan rows. K stops at the first refusal |
| fonts::Lowerer::declare_fonts | cl_declare_fonts | Job owns generic and declared stacks, automatic file observations and merged faces |
| fonts::font_use, font_uses, Lowerer::font_use | cl_font_use, cl_font_uses | Borrowed token and family tables, caller owns resulting uses |
| Lowerer::family_stacks, literal_arms, literal_family_arms, replace_family | cl_family_stacks, cl_literal_arms, cl_literal_family_arms, cl_replace_family | Job owns expression copies, member rows and stack cache |
| Lowerer::declare_color_profiles | cl_declare_color_profiles | K resolves descriptors, job publishes scope, plan rows and ordered errors |
| images::hint, check_tag, check_value | cl_images_hint, cl_images_check_tag, cl_images_check_value | Read-only hint schema, caller owns input expressions and first diagnostic |
| bundled::check, image_svg_paths | cl_bundled_check, cl_image_svg_paths | Job owns inlined node traversal, observed paths and separate errors and warnings |
| icon_svg::Svg { view_box, path, even_odd, not_template, fix }, read | ClSvg, cl_icon_svg_read | K owns inherited paint stack, path collection and distinct ordered reasons and fixes |
| icons::confined::read and icons::read_confined, Unread { Missing, Leaves, Failed } | cl_icons_read_confined, ClUnread | Job owns pending request, checked descriptor and accumulated bytes until success or cleanup. Host executes requested operations |
| icons::Home { root, package }, written_in, Home::of, svg, leaves, read | ClHome, cl_icons_written_in, cl_icons_home_of, cl_icons_home_svg, cl_icons_home_leaves, cl_icons_home_read | Home borrows package and app IDs. Job owns observed paths even on refusal |
| icons::Resolved { name, sf, view_box, path, svg }, form, TEMPLATE | ClResolved, cl_icons_form, CL_ICONS_TEMPLATE | Job owns resolved names, K serializes the host form |
| icons::Target { name, from }, described, targets, shipped_targets, draws, shipped, non_apple_targets, without | ClTarget, cl_icons_described, cl_icons_targets, cl_icons_shipped_targets, cl_icons_draws, cl_icons_shipped, cl_icons_non_apple_targets, cl_icons_without | Job owns sorted unique target names and ordered origins |
| icons::declare, clear, mark_refused, is_refused, named, role_or_accessory, used, computed, kept | cl_icons_declare, cl_icons_clear, cl_icons_mark_refused, cl_icons_is_refused, cl_icons_named, cl_icons_role_or_accessory, cl_icons_used, cl_icons_computed, cl_icons_kept | Lowering context owns resolved, refused and retained sets and computed flag |

The caller supplies disjoint storage and releases scratch on every return.
Only a reported prefix is public. Capacity failures discard provisional writes.
No pointer crosses a suspension. Test-only Rust observers stay with their tests.
