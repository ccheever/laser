# Core plan styles

The seven rows in coverage.csv distinguish implemented behavior from this
interface plan. All names below refer to the joined K graph. The lead owns
the definitions in types.lsrk and shared/. Session owns publication and
retirement. A plan, its UTF-8 pool and provider dispatch table stay borrowed
until the last mounted reader retires. An inactive link never grants a call.

| Rust in computed.rs | K interface | State owner |
|---|---|---|
| Declaration (Set, Clear, EmptyShadow, Palette, Shadows, Gradient, EmptyAnim, KeyframeAnims, Paint, PlaceholderColour, Invalid) | CpDeclaration | Styles keeps payload indices, paint owns paint data |
| Bind, StyleLink, BlockGuard, TypographyLink | CpStyleUnit.bind, parse, block, typography | Product link table |
| StyleUnit and its borders, block, display_scope, grid, offsets, math, font_math, typography, insets, named, metric, baked, paint, parse, bind | CpStyleUnit with like-named fields | Product link table |
| GridLink and guard_in_scope, configure, columns | CpGridLink with like-named fields | Grid provider |
| SCALAR_STYLES | CP_SCALAR_STYLES | Immutable link selection |
| BoundStyle, BoundStyle::publish | CpBoundStyle, cp_bound_style_publish | Mounted styles retain choices. Turn commits writes |
| bind_style, bind_selected_style, bind_guarded_style | cp_bind_style, cp_bind_selected_style, cp_bind_guarded_style | Styles allocates alternatives and cancels on failure |
| guard_calls, open_style_supported | cp_guard_calls, cp_open_style_supported | Inspection borrows binding facts |
| bind_scalar_style, bind_painted_style | cp_bind_scalar_style, cp_bind_painted_style | Styles owns dynamic bindings and tracked scalar keys |
| math_px, parse_scalar_open | cp_math_px, cp_parse_scalar_open | Styles scratch and caller result |
| bind_border, bind_guarded_border | cp_bind_border, cp_bind_guarded_border | Mounted styles |
| forms, guarded_forms, display_forms | cp_forms, cp_guarded_forms, cp_display_forms | Styles owns ordered temporary choices |
| solvers, flex_columns, literal_value | cp_solvers, cp_flex_columns, cp_literal_value | Inspection borrows display, list and bytecode facts |

| Other Rust items | K interface | State owner |
|---|---|---|
| theme::colour, family, fixed_scalar, fixed_literal, any_token | cp_colour, cp_family, cp_fixed_scalar, cp_fixed_literal, cp_any_token | Borrow original value spans from plan |
| themed, themed_full, rows, rows_full, FULL_THEME | cp_themed, cp_themed_full, cp_rows, cp_rows_full, CP_FULL_THEME | Styles chooses substitution. Rows owns tree and lends field slots |
| field::publish, valid_level, repeated | cp_field_publish, cp_field_valid_level, cp_field_repeated | Styles issues requests. Core turn owns fields. Session owns journal |
| Session::relink_columns | cp_session_relink_columns | Mounted state holds column link handle |
| root_font::readers, Size, RootFont, WithFont, RootFont::new, stage | cp_styles_readers, CpStylesSize, CpStylesFont, session state, cp_styles_font_new, cp_styles_stage | Styles owns root slots and pending size until session commit |
| Session::root_font_preference, MountedState::parts_mut, effective, resized | cp_session_root_font_preference, cp_styles_parts, cp_styles_effective, cp_styles_resized | Mounted font and last accepted host |
| splits::OwnerBlock, SavedPane, PaneStyleState, apply_column_styles | Core OwnerBlock loan, CpStylesPane, saved and modal tables, cp_styles_apply_columns | Styles stages pane preimages and bounds. Session installs after core accepts |
| Session::has_content_owner, update_owner, local_safe_area, port_observation | cp_session_has_content_owner, cp_session_update_owner, cp_session_local_safe_area, cp_session_port_observation | Styles owns saved panes. Layout lends ancestor rectangles |
| translate::linked_literal, linked_declaration, names_text_style | cp_linked_literal, cp_linked_declaration, cp_names_text_style | Inspection borrows plan and resolved declarations |
| mount_order, schedule, scene, with_support | cp_mount_order, cp_styles_schedule, cp_styles_scene, cp_styles_with_support | Styles owns traversal, rule staging and wire buffer until success |

Use `./check.sh` with LASER, LASER_LEAN_CHECK, RUST_TREE, CARGO_TARGET_DIR
and LASER_CACHE_DIR set. The baseline workload will compare optimized
fixed colour lookups on identical inputs in alternating order, recording
all timings and scratch space. No performance threshold applies.
