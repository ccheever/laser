# Control lowering

The public API is the first four rows. The remaining rows specify the
crate-private calls for elements, attributes and diagnostics. See
coverage.csv for the implemented subset. Names in braces correspond
in order. All operations are synchronous.

| Rust | K | State and publication |
|---|---|---|
| fields::Profile (Web, Terminal) | ClProfile (0, 1) | Job owns profile, Web is the default |
| controls::PICKER_ADMISSION | CL_CONTROLS_PICKER_ADMISSION | Immutable K bytes |
| controls::accept_tokens | cl_controls_accept_tokens | K writes normalized tokens in order into a caller loan |
| controls::media_accept | cl_controls_media_accept | Pure predicate on borrowed UTF-8 |
| controls::{canonical_type_attrs,range_attrs} | cl_controls_{canonical_type_attrs,range_attrs} | K selects replacements, builder retains source spans |
| controls::{check_material_placement,check_link_interactions,check_search_results,control,check_nesting,check_progress,check_zero_size} | cl_controls_{check_material_placement,check_link_interactions,check_search_results,control,check_nesting,check_progress,check_zero_size} | K chooses first failure and control kind |
| controls::{FULL_WIDTH,CONTAINED,tag,native_tag,native_row} | CL_CONTROLS_{FULL_WIDTH,CONTAINED}, cl_controls_{tag,native_tag,native_row} | Immutable descriptor rows |
| Lowerer::control_word, controls::derived_rows | cl_controls_{control_word,derived_rows} | K orders additions, job retains builder IDs |
| controls::{button_context,is_badge}, Lowerer::check_native_button | cl_controls_{button_context,is_badge,check_native_button} | K owns contextual exclusions, branch products and face checks |
| fields::{placeholder_refusal,placeholder_hint,disables,textfield_elsewhere}, Lowerer::field_appearance | cl_fields_{placeholder_refusal,placeholder_hint,disables,textfield_elsewhere,field_appearance} | K selects appearance, diagnostics and implied edits |
| Lowerer::{button_appearance,painted_radio_group} | cl_buttons_{button_appearance,painted_radio_group} | K owns ButtonSite decision, reason, migration and group default |
| menus::{check_menu_placement,check_menu_remove,check_menu_keys,check_invoker,implied_closedby}, HR | cl_menus_{check_menu_placement,check_menu_remove,check_menu_keys,check_invoker,implied_closedby}, CL_MENUS_HR | K owns grammar, shortcuts and defaults |
| Lowerer::check_menu_shapes | cl_menus_check_menu_shapes | K owns row order, repeated and exclusive alternatives, alert decision |
| menu_rows::Parent::{Popover,Section,step}, notes | cl_menu_rows_step, cl_menu_rows_notes | K owns placement transition and target classification. Caller restores parent at exit |
| popover_surface::{implied,check_authored} | cl_popover_surface_{implied,check_authored} | K owns branch defaults and reserved attribute check |
| alert_parts::check_authored, Lowerer::alert_parts | cl_alert_parts_{check_authored,alert_parts} | K selects grouping and ordered edits, caller holds node generation |
| Lowerer::heading_style | cl_headings_heading_style | K selects expressions and ordered binding requests |
| tips::check | cl_tips_check | K selects first refusal or symbol service request |

The job lends checked syntax, spans, producer responses and independent
output storage. No borrowed view escapes. Discard scratch on capacity
failure and retry against the same generation. Only the job publishes
successful prefixes and releases the generation after the final reader.

Run `bash check.sh` with the port environment and RUST_TREE pointing at
the Rust pin. The standalone benchmark is `bash check.sh bench`.
The first public oracle uses 24 Rust lines. No adapter is counted as K.
