# Core link in Laser K

This interface map includes planned entries. [Coverage](coverage.csv)
records what runs, using physical lines from the pinned Exact3 files.

## Interface and ownership

The caller lends a validated plan for a synchronous operation. IDs,
offsets and lengths use u32. The caller publishes only the reported
prefix on success. A refusal discards scratch storage. A trap publishes
nothing and loses the exact charge. Each session retains its column and
plan. No borrowed pointer may survive a yield.

| Rust public item | K destination | State owner |
|---|---|---|
| `emit_collection` | `cl_emit_collection` | Link selection owns flags and output. Core plan owns sessions. |
| `DYNAMIC` | `cl_DYNAMIC` | Link selection owns flags and output. Core plan owns sessions. |
| `dynamic` | `cl_dynamic` | Link selection owns flags and output. Core plan owns sessions. |
| `dynamic_images` | `cl_dynamic_images` | Link selection owns flags and output. Core plan owns sessions. |
| `terminal` | `cl_terminal` | Link selection owns flags and output. Core plan owns sessions. |
| `admit` | `cl_admit` | Link selection owns flags and output. Core plan owns sessions. |
| `admit_ios` | `cl_admit_ios` | Link selection owns flags and output. Core plan owns sessions. |
| `translate` | `cl_translate` | Link selection owns flags and output. Core plan owns sessions. |
| `boot` | `cl_boot` | Link selection owns flags and output. Core plan owns sessions. |
| `boot_at` | `cl_boot_at` | Link selection owns flags and output. Core plan owns sessions. |
| `boot_at_with_facts` | `cl_boot_at_with_facts` | Link selection owns flags and output. Core plan owns sessions. |
| `layout_link` | `cl_layout_link` | Link selection owns flags and output. Core plan owns sessions. |
| `emit` | `cl_emit` | Link selection owns flags and output. Core plan owns sessions. |
| `emit_images` | `cl_emit_images` | Link selection owns flags and output. Core plan owns sessions. |
| `emit_tier2` | `cl_emit_tier2` | Link selection owns flags and output. Core plan owns sessions. |
| `emit_images_tier2` | `cl_emit_images_tier2` | Link selection owns flags and output. Core plan owns sessions. |
| `emit_terminal` | `cl_emit_terminal` | Link selection owns flags and output. Core plan owns sessions. |
| `emit_terminal_module` | `cl_emit_terminal_module` | Link selection owns flags and output. Core plan owns sessions. |
| `linked_styles` | `cl_linked_styles` | Link selection owns flags and output. Core plan owns sessions. |
| `development` | `cl_development` | Development selector owns source flags and mask. |
| `plan_uses_custom_fonts` | `cl_plan_uses_custom_fonts` | Font scan owns selection and JSON order. |
| `plan_uses_font_typography` | `cl_plan_uses_font_typography` | Font scan owns selection and JSON order. |
| `plan_uses_android_typography` | `cl_plan_uses_android_typography` | Font scan owns selection and JSON order. |
| `serialize_custom_font_stacks` | `cl_serialize_custom_font_stacks` | Font scan owns selection and JSON order. |
| `plan_uses_select` | `cl_plan_uses_select` | Font scan owns selection and JSON order. |
| `plan_uses_images` | `cl_plan_uses_images` | Plan scan owns decisions and site order. |
| `plan_uses_native_tab_bar` | `cl_plan_uses_native_tab_bar` | Plan scan owns decisions and site order. |
| `plan_uses_material` | `cl_plan_uses_material` | Plan scan owns decisions and site order. |
| `plan_uses_element_scroll` | `cl_plan_uses_element_scroll` | Plan scan owns decisions and site order. |
| `plan_uses_field_commands` | `cl_plan_uses_field_commands` | Plan scan owns decisions and site order. |
| `plan_uses_window_commands` | `cl_plan_uses_window_commands` | Plan scan owns decisions and site order. |
| `plan_uses_host_commands` | `cl_plan_uses_host_commands` | Plan scan owns decisions and site order. |
| `plan_uses_set_scheme` | `cl_plan_uses_set_scheme` | Plan scan owns decisions and site order. |
| `plan_uses_open_window` | `cl_plan_uses_open_window` | Plan scan owns decisions and site order. |
| `plan_uses_color_scheme` | `cl_plan_uses_color_scheme` | Plan scan owns decisions and site order. |
| `plan_uses_accent_color` | `cl_plan_uses_accent_color` | Plan scan owns decisions and site order. |
| `plan_uses_colour_roles` | `cl_plan_uses_colour_roles` | Plan scan owns decisions and site order. |
| `plan_uses_dialogs` | `cl_plan_uses_dialogs` | Plan scan owns decisions and site order. |
| `plan_uses_video` | `cl_plan_uses_video` | Plan scan owns decisions and site order. |
| `plan_uses_native_views` | `cl_plan_uses_native_views` | Plan scan owns decisions and site order. |
| `plan_uses_paragraphs` | `cl_plan_uses_paragraphs` | Plan scan owns decisions and site order. |
| `plan_uses_vectors` | `cl_plan_uses_vectors` | Plan scan owns decisions and site order. |
| `plan_uses_hrefs` | `cl_plan_uses_hrefs` | Plan scan owns decisions and site order. |
| `plan_uses_standalone_translate` | `cl_plan_uses_standalone_translate` | Plan scan owns decisions and site order. |
| `plan_uses_android_transforms` | `cl_plan_uses_android_transforms` | Plan scan owns decisions and site order. |
| `plan_uses_scroll_edge` | `cl_plan_uses_scroll_edge` | Plan scan owns decisions and site order. |
| `plan_uses_refresh` | `cl_plan_uses_refresh` | Plan scan owns decisions and site order. |
| `refresh_sites` | `cl_refresh_sites` | Plan scan owns decisions and site order. |
| `plan_uses_foreground_blur` | `cl_plan_uses_foreground_blur` | Paint scan owns decisions and binding order. |
| `plan_uses_box_shadow` | `cl_plan_uses_box_shadow` | Paint scan owns decisions and binding order. |
| `plan_uses_gradient` | `cl_plan_uses_gradient` | Paint scan owns decisions and binding order. |
| `plan_uses_translate` | `cl_plan_uses_translate` | Paint scan owns decisions and binding order. |
| `plan_uses_press_feedback` | `cl_plan_uses_press_feedback` | Paint scan owns decisions and binding order. |
| `press_feedback_bindings` | `cl_press_feedback_bindings` | Paint scan owns decisions and binding order. |
| `plan_uses_animations` | `cl_plan_uses_animations` | Paint scan owns decisions and binding order. |
| `animation_bindings` | `cl_animation_bindings` | Paint scan owns decisions and binding order. |
| `emit_native` | `cl_emit_native` | Native selector owns target policy and grant errors. |
| `emit_native_with_colours` | `cl_emit_native_with_colours` | Native selector owns target policy and grant errors. |
| `emit_uikit` | `cl_emit_uikit` | Native selector owns target policy and grant errors. |
| `emit_uikit_development` | `cl_emit_uikit_development` | Native selector owns target policy and grant errors. |
| `emit_appkit` | `cl_emit_appkit` | Native selector owns target policy and grant errors. |
| `emit_appkit_development` | `cl_emit_appkit_development` | Native selector owns target policy and grant errors. |
| `emit_module_development` | `cl_emit_module_development` | Native selector owns target policy and grant errors. |
| `clipboard_writer` | `cl_clipboard_writer` | Native selector owns target policy and grant errors. |
| `app_clipboard_writer` | `cl_app_clipboard_writer` | Native selector owns target policy and grant errors. |
| `tier2::promotions_skipping` | `cl_promotions_skipping` | K owns subtree exclusion and core plan produces promotions. |
| `plan_tier2_text_promotions` | `cl_plan_tier2_text_promotions` | K owns subtree exclusion and core plan produces promotions. |
| `plan_needs_tier2_text` | `cl_plan_needs_tier2_text` | K owns subtree exclusion and core plan produces promotions. |
| tier2 | tier2.lsrk | The root promotion queries also appear under tier2. |
| build_math_table, math_dimension, lower_dimension, resolve_math | cl_build_math_table, cl_math_dimension, cl_lower_dimension, cl_resolve_math | The interner owns IDs and trees. Table builder owns ordered operations. Caller owns the calculation sink. |
| parse_style | cl_parse_style | Parser owns its patch, theme and declaration result. |
| tier2_carried_style, Tier2Promotion, format_tier2_promotion_diagnostic (also under tier2) | cp_tier2_carried_style, CpTier2Promotion, cp_format_tier2_promotion_diagnostic | Core plan reexports. |
| dialog_commands_required, needs_tier2_text, tier2_text_promotions | cp_dialog_commands_required, cp_needs_tier2_text, cp_tier2_text_promotions | Core plan reexports. |
| is_literal | plan_is_literal | Plan bytecode owns value policy. |
| CLI main (private) | cl_step | K owns request order, diagnostics and exit status. Host performs file and stream operations. |

## Check

Supply LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR,
K_PIN, EXACT3_PIN and RUST_TREE at the reference pin. The entry
points are `./check.sh`, `./check.sh build` and `./check.sh bench`.
Compare alternating paired optimized image scans over the colour
admission fixtures. Report memory separately. Shipping Rust stays.

The first comparison covers cl_plan_uses_images. The harness and check
driver total 212 lines. The 49-line experimental adapter is separate.
Neither counts towards K coverage. The Rust oracle is built offline
and locked. The build-only path needs no Rust checkout.
