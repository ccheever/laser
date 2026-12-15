# exact-plan-kernel-helpers

Experimental port at Exact3 fa6a2bcc. The interface below reserves the names
for the whole crate. Read coverage.csv for what is implemented and tested.
Rust modules map to like-named K files. K function names in the table omit
the kh_ prefix. Constants use KH_. Plain Rust fields and enum alternatives
travel in declaration order unless a wire ordinal is specified.

| Rust module and public surface | K counterpart | State and publication |
| --- | --- | --- |
| lib · bound_prop, wakelock_bound, panel_sites | bound_prop, wakelock_bound, panel_sites | Immutable plan loan. K walks binding and parent ranges and publishes ordered node IDs. |
| activation · REPLAYED, WOKEN, WAITS | REPLAYED, WOKEN, WAITS | K ROM event and source names |
| activation · wake, runtime_kept, offers_tools | wake, runtime_kept, offers_tools | K reads plan resources, media, code and tool descriptions. Caller takes optional query list or flags. |
| bridge · RuntimeFonts, intern, names, interned, truncate | KhFonts, intern, names, interned, truncate | Session owns name bytes and IDs. Refusal keeps previous internings. Truncation retires both indices. |
| bridge · RuntimeFamilyMember (name, quoted), runtime_family_members | member spans, runtime_family_members | K validates entire list before publishing borrowed names. |
| bridge · BridgeError (UnknownProp, UnknownStyle, PropKind, Unset, Style, StyleKind, FontStack) | KhError tag plus offending row and payload | K returns diagnostics alongside result. Caller retains input. |
| bridge · icon_of, icon_source, atom_face_paint, prop_value | icon_of, icon_source, atom_face_paint, prop_value | K reads strings and icons and publishes borrowed spans or wire text, ordered refusals and typed prop result. |
| bridge · unsets, set_style, set_plan_style, set_binding_style, set_runtime_font_style | unsets, set_style, set_plan_style, set_binding_style, set_runtime_font_style | Exclusive patch loan. K validates then sets or clears row and authored bit. |
| bridge · window_with, pinned, tuples, set_tuple, tuple | window_with, pinned, tuples, set_tuple, tuple | K temporary digits and per-session tuple. Return previous tuple on replace. |
| bridge · edit_token, theme_table, theme_table_at, set_role_overrides, role_overrides, role_colour | edit_token, theme_table, theme_table_at, set_role_overrides, role_overrides, role_colour | Session owns edited strings, cached tuple tables and installed role lifetime. Reboot forgets that plan's edits. |
| bridge · names_font_token, family_binding, inherited_varying, plan_stack | names_font_token, family_binding, inherited_varying, plan_stack | Borrowed token and family rows. Only the session interns new names. |
| bridge · KeyframesTable, KeyframesLink, keyframes, resolve | KhKeyframes, optional link tag, keyframes, resolve | Per-plan rules own lazy parse successes and failures. Animation list is exclusively borrowed. |
| decorations · StyleTable, decode, get, names | style_table, style_get, style_names | K orders named rows and refuses the entire candidate on error. |
| decorations · decode, encode, from_value, ATOM_FACE_FIELDS, atom_faces, face_color | decode, encode, from_value, ATOM_FACE_FIELDS, atom_faces, face_color | K owns offset conversion, object validation and JSON writer. Caller takes complete strings or an error. |
| design · Token (name, value, slices), Edit (structure, base, design, tokens, scrub), Scrub (id, rev, run), older | length-prefixed token and edit records, older | Caller lends snapshots. K compares run and revision, including retired runs. |
| design · structure, shape, tokens, digest | structure, shape, tokens, digest | K builds byte sequence and SHA-256. Caller takes ordered copies or lowercase hex. |
| design · batch, notice, snapshot, Edit::json, Edit::parse | batch, notice, snapshot, edit_json, edit_parse | K assembles only compatible edits and owns JSON conversion. Scrub mark is optional. |
| head · ViewId, HeadNode, Children (Slice, Owned), ids, owned, iter | u32, node and ordered children loans | View owner answers node, parent and host block requests, retaining storage across the walk. |
| head · Head (title, description, image, canonical, robots, status, edited), fields, inactive_of, head_of, tab_panels | field slots, fields, inactive_of, head_of, tab_panels | K owns traversal, selection, depth and ties. Caller takes selected fields or ordered IDs. |
| uses · Capability (all 37 variants), ALL, name, from_name | u32 ordinal, ALL, name, from_name | K immutable bit-order names |
| uses · Uses, NONE, with, has, with_grants, beyond, is_empty, iter, Display::fmt | u64, NONE, with_cap, has, with_grants, beyond, is_empty, next, display | Caller owns value. K parses grants and writes names in bit order. |
| uses · Units, uses, uses_units, svg_islands, svg_filters, runs_sounds, uses_midi, uses_picture_in_picture, keeps_midi, chooses_locale | borrowed unit ranges, uses, uses_units, svg_islands, svg_filters, runs_sounds, uses_midi, uses_picture_in_picture, keeps_midi, chooses_locale | K scans plan and unit rows. Additional code extends the plan's result. |

Inputs last for one synchronous call. The adapter checks representability
before crossing the ABI. A caller discards unpublished outputs after a trap.
Indices are u32, byte accounting and revisions u64. There is no shared mutable
process state. The original source includes nine inline tests across three
files and no standalone test files.

Run ./check.sh with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR
and RUST_TREE set. The benchmark entry is ./check.sh bench.
