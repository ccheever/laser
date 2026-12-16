# Contract lowering

Experimental port of contract-lower at Exact3 fa6a2bcc. The interface
below includes planned K APIs. The [foundation ledger](coverage.csv) and
each group's own ledger record implementation status. Rust still owns the pipeline, integration
and host calls. [PLAN.md](PLAN.md) specifies publication, release, storage
layout and the group split. Only the lead updates the aggregate files.

## Running

[SEAMS.tsv](SEAMS.tsv) ranks shared work by the size of waiting rows.
[EXPORTS.md](EXPORTS.md) gives the stable K contracts and
[NEEDS.md](NEEDS.md) lists the missing operations from other crates.

Run `./check.sh build` for the whole production K library. Set
`LASER`, `LASER_LEAN_CHECK` and `LASER_CACHE_DIR`. The driver uses
a fresh directory under `CARGO_TARGET_DIR` when set, otherwise the
system temporary directory. It prints that path and assembles the
landed groups for both release builds with Lean. Both targets use
the same combined source, frozen records and kernel style API.
The driver checks the inputs again after compiling. Successful
builds leave `libcombined.a`, `combined.wasm` and `build.json` there.
This mode runs no tests and requires no Rust tree or Rust build.

Run `./check.sh shared` for direct sibling imports, the frozen records,
the joined native and Wasm builds, a native client for the dataset
parsers, the complete generated vocabulary comparison and the joined
Wasm callback probe.
This mode does not run the Rust suites. `./check.sh adapter` adds them.

The shared check compares the [mutation inputs](oracle/mutation-inputs.tsv)
for param_folded, file_tokens, element_attrs, pool, param_visit,
collection_args, element_scope, host_rows, origin_job, dataset_writer,
hints, scale_batch, frame_names, timing_sites, atom_rows, vocabulary_job,
guard_names, instance_parts, call_edges, scan_rows, term_findings,
forma_roles and edit_tags
against the current compiler pin, binaries, staged K dependencies,
tests and guard drivers.
A change identifies the affected input before the test run. Keep the
original seed results for unchanged modules. When changing a module
or its vectors, record its new sweep and the matching input hashes.
The production build skips this test-only step.

For the [CLI exports](EXPORTS.md#contractcli), run
`python3 -B oracle/cli.py "$OUTPUT" --check` with a fresh output directory.
This also checks that the names, imports and base records work together
in one consumer. The shared check runs the same consumer with Rust
answers for plan, row, site and resolver operations. It also checks a
[mapped generation](oracle/cli_handoff.lsrk) using all four interfaces.
Omit `--check` to emit only the K siblings.

For the separate [atom consumer](oracle/linked_style.lsrk), run
`python3 -B oracle/linked_style.py "$OUTPUT"` with a different new
directory. This checks how a CLI row's physical IDs correspond to the
atom planner and to the linked kernel color validator. It writes
`report.json`. The shared check also runs this consumer.

Run `./check.sh` here with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR,
CARGO_TARGET_DIR and RUST_TREE pointing to the chosen tools, scratch
locations and pinned Exact3 root. Use Python 3, Node, Clang, GNU time and
the Rust toolchain of the pin with dependencies cached. The driver audits
coverage against the tree, rebuilds native and Wasm targets, regenerates
the vectors, checks refusal of seeded mutations and runs Cargo in a
private copy. Scratch logs stay in the directory printed on startup.
The default Cargo test profile omits debug symbols to conserve scratch
space. Set CARGO_PROFILE_TEST_DEBUG to override it. Assertions and
overflow checks keep their normal test settings.
`./check.sh bench` measures identity and style lookup with alternating
first arms, a Rust control and process peak RSS. See [measurements](research.md).

For the foundation subset alone run `python3 -B oracle/join.py > "$work/lower.lsrk"`
with a scratch directory in `work`. From there run
`"$LASER" build lower.lsrk --release --lean --static-lib liblower.a`.
[Joining foundation](PLAN.md#joining-foundation) gives the function
contracts and subset join for other groups.

## Ownership

The last column names the K group responsible for each operation. Each
group owns scratch storage for its pass and releases it on return or
refusal. Inputs, including the checked AST and analysis, remain borrowed.
ROM tables live for the program. The entry job owns the builder, context
and unpublished outputs. Only entry transfers a validated plan or the
collection pair, captures and sites. The recipient releases its result
generation. The diagnostics pass publishes a separate warning list.
Error selection owns first occurrence and ordering. The caller supplies
disjoint storage for synchronous byte results and owns the returned prefix.
A failed call publishes no prefix unless it explicitly returns progress.
Discard private work on trap. The host executes requested I/O and owns
kernel objects between acquire and close.

Names are from the public module tree, including aliases, generated
vocabulary and the hidden termination coverage control. Fields in braces
correspond in order. Numbers inside a variant name its tuple fields.
Derived traits project the same fields, with Rust owning ABI conveniences.
Trait implementations with custom behavior appear separately.

| Public Rust item | K counterpart | Owner |
|---|---|---|
| `anatomy::Described` | `ClDescribed` | anatomy |
| `anatomy::Described.{parts, variants, library, chain}` | `ClDescribed.{parts, variants, library, chain}` | anatomy |
| `anatomy::GROUPS` | `CL_ANATOMY_GROUPS` | anatomy |
| `anatomy::described` | `cl_anatomy_described` | anatomy |
| `anatomy::slot::SlotChain` | `ClSlotChain` | anatomy |
| `anatomy::slot::SlotChain.{component, nodes}` | `ClSlotChain.{component, nodes}` | anatomy |
| `anatomy::slot::SlotChains` | `ClSlotChains` | anatomy |
| `anatomy::slot::SlotChains::from_ir` | `cl_anatomy_slot_slot_chains_from_ir` | anatomy |
| `anatomy::slot::UNFOLDED` | `CL_ANATOMY_SLOT_UNFOLDED` | anatomy |
| `anatomy::slot::check_slots` | `cl_anatomy_slot_check_slots` | anatomy |
| `anatomy::slot::denied` | `cl_anatomy_slot_denied` | anatomy |
| `anatomy::slot::reach` | `cl_anatomy_slot_reach` | anatomy |
| `mod anatomy` | `cl_anatomy_*` | anatomy |
| `mod anatomy::slot` | `cl_anatomy_slot_*` | anatomy |
| `icons::Home` | `ClHome` | assets |
| `icons::Home.{root, package}` | `ClHome.{root, package}` | assets |
| `icons::Home::leaves` | `cl_icons_home_leaves` | assets |
| `icons::Home::of` | `cl_icons_home_of` | assets |
| `icons::Home::svg` | `cl_icons_home_svg` | assets |
| `icons::Unread` | `ClUnread` | assets |
| `icons::Unread::{Missing(0), Leaves, Failed(0)}` | `ClUnread.tag 0..2 and payload` | assets |
| `icons::draws` | `cl_icons_draws` | assets |
| `icons::read_confined` | `cl_icons_read_confined` | assets |
| `icons::shipped_targets` | `cl_icons_shipped_targets` | assets |
| `icons::written_in` | `cl_icons_written_in` | assets |
| `image_svg_paths` | `cl_image_svg_paths` | assets |
| `mod icons` | `cl_icons_*` | assets |
| `check_collection_port` | `cl_check_collection_port` | collections |
| `Profile` | `ClProfile` | controls |
| `Profile::{Web, Terminal}` | `ClProfile.tag 0..1 and payload` | controls |
| `controls::PICKER_ADMISSION` | `CL_CONTROLS_PICKER_ADMISSION` | controls |
| `controls::accept_tokens` | `cl_controls_accept_tokens` | controls |
| `controls::media_accept` | `cl_controls_media_accept` | controls |
| `mod controls` | `cl_controls_*` | controls |
| `DesignScan` | `ClDesignScan` | design |
| `forma_vocab` | `cl_forma_vocab` | design |
| `package_band_line` | `cl_package_band_line` | design |
| `package_unband` | `cl_package_unband` | design |
| `mod rows` | `cl_rows_*` | design_rows |
| `rows::Broken` | `ClBroken` | design_rows |
| `rows::Broken.{row, error}` | `ClBroken.{row, error}` | design_rows |
| `rows::Declared` | `ClDesignDeclared` | design_rows |
| `rows::Fonts` | `ClFonts` | design_rows |
| `rows::Left` | `ClLeft` | design_rows |
| `rows::Left::reaches` | `cl_rows_left_reaches` | design_rows |
| `rows::Place` | `ClPlace` | design_rows |
| `rows::Place.{row, at, literal, element, order, index}` | `ClPlace.{row, at, literal, element, order, index}` | design_rows |
| `rows::Place::plain` | `cl_rows_place_plain` | design_rows |
| `rows::Row` | `ClRow` | design_rows |
| `rows::Row.{attr, places, fonts, computed, within}` | `ClRow.{attr, places, fonts, computed, within}` | design_rows |
| `rows::Typing` | `ClTyping` | design_rows |
| `rows::Typing::eq` | `cl_rows_typing_eq` | design_rows |
| `rows::check` | `cl_rows_check` | design_rows |
| `rows::first_failing` | `cl_rows_first_failing` | design_rows |
| `MAX_WARNINGS` | `CL_MAX_WARNINGS` | diagnostics |
| `lint` | `cl_lint` | diagnostics |
| `lint_unused` | `cl_lint_unused` | diagnostics |
| `lint_unused_with_views` | `cl_lint_unused_with_views` | diagnostics |
| `lint_with_views` | `cl_lint_with_views` | diagnostics |
| `warnings` | `cl_warnings` | diagnostics |
| `BASE_SCALE` | `CL_BASE_SCALE` | entry |
| `ComponentTier` | `ClComponentTier` | entry |
| `ComponentTier::compiles_defs` | `cl_component_tier_compiles_defs` | entry |
| `ComponentTier::compiles_frames` | `cl_component_tier_compiles_frames` | entry |
| `ComponentTier::{Inline, Defs, Frames}` | `ClComponentTier.tag 0..2 and payload` | entry |
| `LoweredPlan` | `ClLoweredPlan` | entry |
| `LoweredPlan::{Ordinary(0), Collection(0, 1)}` | `ClLoweredPlan.tag 0..1 and payload` | entry |
| `MAX_REFUSALS` | `CL_MAX_REFUSALS` | entry |
| `Vec<LowerError>::from` | `cl_err_one` | entry |
| `cx::LowerCapture, LowerCapture` | `ClLowerCapture` | entry |
| `cx::LowerCapture.{icon_paths, retention, synthetic_candidates, rows, left, design_scan}` | `ClLowerCapture.{icon_paths, retention, synthetic_candidates, rows, left, design_scan}` | entry |
| `cx::LowerOptions, LowerOptions` | `ClLowerOptions` | entry |
| `cx::LowerOptions.{declared_views, stop, keep_design_scan, offered_design_scan, observe_icon_paths}` | `ClLowerOptions.{declared_views, stop, keep_design_scan, offered_design_scan, observe_icon_paths}` | entry |
| `cx::StopMode, StopMode` | `ClStopMode` | entry |
| `cx::StopMode::{RetentionOnly, BeforeView, FirstRefusal}` | `ClStopMode.tag 0..2 and payload` | entry |
| `join_package_designs` | `cl_join_package_designs` | entry |
| `lower` | `cl_lower` | entry |
| `lower_admitted` | `cl_lower_admitted` | entry |
| `lower_admitted_with_options` | `cl_lower_admitted_with_options` | entry |
| `lower_all` | `cl_lower_all` | entry |
| `lower_all_inline` | `cl_lower_all_inline` | entry |
| `lower_all_with_options` | `cl_lower_all_with_options` | entry |
| `lower_at_tier` | `cl_lower_at_tier` | entry |
| `lower_inline` | `cl_lower_inline` | entry |
| `lower_with_collection_port` | `cl_lower_with_collection_port` | entry |
| `lower_with_collection_port_captured` | `cl_lower_with_collection_port_captured` | entry |
| `lower_with_collection_port_finalizing_account` | `cl_lower_with_collection_port_finalizing_account` | entry |
| `lower_with_collection_port_mapped` | `cl_lower_with_collection_port_mapped` | entry |
| `mod cx` | `cl_cx_*` | entry |
| `package_line` | `cl_package_line` | entry |
| `package_references` | `cl_package_references` | entry |
| `with_package_designs` | `cl_with_package_designs` | entry |
| `AssertItem` | `ClAssertItem` | expressions |
| `AssertItem.{span, lhs, rhs}` | `ClAssertItem.{span, lhs, rhs}` | expressions |
| `RoutePagesItem` | `ClRoutePagesItem` | expressions |
| `RoutePagesItem.{route_name, pattern, span, code}` | `ClRoutePagesItem.{route_name, pattern, span, code}` | expressions |
| `compile_assert_plan` | `cl_compile_assert_plan` | expressions |
| `compile_route_pages_plan` | `cl_compile_route_pages_plan` | expressions |
| `expr::command_args` | `cl_expr_command_args` | expressions |
| `mod expr` | `cl_expr_*` | expressions |
| `LowerError` | `ClLowerError` | foundation |
| `LowerError.{id, message, span}` | `ClLowerError.{id, message, span}` | foundation |
| `LowerError::fmt` | `cl_error_display` | foundation |
| `OPERAND_LIMIT` | `CL_OPERAND_LIMIT` | foundation |
| `compiler_identity` | `cl_compiler_identity` | foundation |
| `mod style_names` | `cl_style_names_*` | foundation |
| `mod warning_rank` | `cl_warning_rank_*` | foundation |
| `style_names::RENAMED_TOKENS` | `CL_STYLE_NAMES_RENAMED_TOKENS` | foundation |
| `style_names::STYLE_NAMES` | `CL_STYLE_NAMES_STYLE_NAMES` | foundation |
| `style_names::lookup` | `cl_style_names_lookup` | foundation |
| `style_names::renamed_token` | `cl_style_names_renamed_token` | foundation |
| `warning_rank::information` | `cl_warning_rank_information` | foundation |
| `warning_rank::one_scheme_close` | `cl_warning_rank_one_scheme_close` | foundation |
| `warning_rank::one_scheme_line` | `cl_warning_rank_one_scheme_line` | foundation |
| `warning_rank::one_scheme_site` | `cl_warning_rank_one_scheme_site` | foundation |
| `warning_rank::rank` | `cl_warning_rank_rank` | foundation |
| `warning_rank::web_only` | `cl_warning_rank_web_only` | foundation |
| `formats::FIELDS` | `CL_FORMATS_FIELDS` | locales |
| `formats::record` | `cl_formats_record` | locales |
| `formats::records` | `cl_formats_records` | locales |
| `mod formats` | `cl_formats_*` | locales |
| `mod motion` | `cl_motion_*` | params |
| `mod params` | `cl_params_*` | params |
| `mod var_tokens` | `cl_var_tokens_*` | params |
| `motion::Site` | `ClMotionSite` | params |
| `motion::Site.{span, attr, component, tokens}` | `ClMotionSite.{span, attr, component, tokens}` | params |
| `motion::substitute` | `cl_motion_substitute` | params |
| `motion::tokens` | `cl_motion_tokens` | params |
| `motion::tokens_and_var_tokens` | `cl_motion_tokens_and_var_tokens` | params |
| `params::Folded` | `ClFolded` | params |
| `params::Folded::new` | `cl_params_folded_new` | params |
| `params::LINE` | `CL_PARAMS_LINE` | params |
| `params::Owned` | `ClOwned` | params |
| `params::PREFIX` | `CL_PARAMS_PREFIX` | params |
| `params::ParamToken` | `ClParamToken` | params |
| `params::ParamToken.{token, full, identity, param, package, root}` | `ClParamToken.{token, full, identity, param, package, root}` | params |
| `params::Resolver` | `ClResolver` | params |
| `params::Resolver::lines` | `cl_params_resolver_lines` | params |
| `params::Resolver::names_a_param` | `cl_params_resolver_names_a_param` | params |
| `params::Resolver::new` | `cl_params_resolver_new` | params |
| `params::Resolver::resolve` | `cl_params_resolver_resolve` | params |
| `params::Shown` | `ClShown` | params |
| `params::Shown::new` | `cl_params_shown_new` | params |
| `params::Shown::text` | `cl_params_shown_text` | params |
| `params::add_to` | `cl_params_add_to` | params |
| `params::collisions` | `cl_params_collisions` | params |
| `params::declared` | `cl_params_declared` | params |
| `params::design_tokens` | `cl_params_design_tokens` | params |
| `params::entry_errors` | `cl_params_entry_errors` | params |
| `params::escaped` | `cl_params_escaped` | params |
| `params::folded` | `cl_params_folded` | params |
| `params::folded_in` | `cl_params_folded_in` | params |
| `params::folds` | `cl_params_folds` | params |
| `params::full_name` | `cl_params_full_name` | params |
| `params::identities` | `cl_params_identities` | params |
| `params::number` | `cl_params_number` | params |
| `params::owned` | `cl_params_owned` | params |
| `params::range` | `cl_params_range` | params |
| `params::resolve` | `cl_params_resolve` | params |
| `params::rewrite` | `cl_params_rewrite` | params |
| `params::shown` | `cl_params_shown` | params |
| `params::token_name` | `cl_params_token_name` | params |
| `params::tokens` | `cl_params_tokens` | params |
| `params::unknown` | `cl_params_unknown` | params |
| `params::unused` | `cl_params_unused` | params |
| `params::written_ranges` | `cl_params_written_ranges` | params |
| `var_tokens::Rewritten` | `ClRewritten` | params |
| `var_tokens::Rewritten.{refused, fallbacks}` | `ClRewritten.{refused, fallbacks}` | params |
| `var_tokens::Tokens` | `ClTokens` | params |
| `var_tokens::Tokens::from_parsed` | `cl_var_tokens_tokens_from_parsed` | params |
| `var_tokens::Tokens::of` | `cl_var_tokens_tokens_of` | params |
| `var_tokens::fallback_warning` | `cl_var_tokens_fallback_warning` | params |
| `var_tokens::rewrite` | `cl_var_tokens_rewrite` | params |
| `var_tokens::whole_var` | `cl_var_tokens_whole_var` | params |
| `AttributeArms` | `ClAttributeArms` | sites |
| `AttributeArms.{key, attribute, winner, leaves, condition}` | `ClAttributeArms.{key, attribute, winner, leaves, condition}` | sites |
| `ButtonSite` | `ClButtonSite` | sites |
| `ButtonSite.{native, bare_reason, migrate}` | `ClButtonSite.{native, bare_reason, migrate}` | sites |
| `CaptureSites` | `ClCaptureSites` | sites |
| `CaptureSites::from` | `cl_capture_sites_from` | sites |
| `CaptureSites::is_mapped` | `cl_capture_sites_is_mapped` | sites |
| `CaptureSites::{None, Mapped, WithOmissions, Admission, Verification, Selection, Publication(omissions)}` | `ClCaptureSites.tag 0..6 and payload` | sites |
| `Declared` | `ClDeclared` | sites |
| `Declared.{name, span, instance, component}` | `ClDeclared.{name, span, instance, component}` | sites |
| `NodeSite` | `ClNodeSite` | sites |
| `NodeSite.{span, end, instance, component_def, parent, slot_hosts, rows, omitted, looks, button, part, library}` | `ClNodeSite.{span, end, instance, component_def, parent, slot_hosts, rows, omitted, looks, button, part, library}` | sites |
| `Origin` | `ClOrigin` | sites |
| `Origin::label` | `cl_origin_label` | sites |
| `Origin::written` | `cl_origin_written` | sites |
| `Origin::{Own(0), Class(0, 1), Tag, State(of, state, span), Folded(base, parts)}` | `ClOrigin.tag 0..4 and payload` | sites |
| `Selection` | `ClSelection` | sites |
| `Selection.{key, candidates, winner, guards, inputs}` | `ClSelection.{key, candidates, winner, guards, inputs}` | sites |
| `Sites` | `ClSites` | sites |
| `Sites.{surface_signatures, selections, selection_program, attribute_arms, arm_program, extents, instances, component_uses, regions, region_spans, nodes, slots, derives, resources, actions, binding_spans, tool_names, translations, commands, writes}` | `ClSites.{surface_signatures, selections, selection_program, attribute_arms, arm_program, extents, instances, component_uses, regions, region_spans, nodes, slots, derives, resources, actions, binding_spans, tool_names, translations, commands, writes}` | sites |
| `Sites::captures_callers` | `cl_sites_captures_callers` | sites |
| `Written` | `ClWritten` | sites |
| `Written.{span, name}` | `ClWritten.{span, name}` | sites |
| `SurfaceType` | `ClSurfaceType` | sources |
| `SurfaceType::{Number, String, Enum(0), Bool, Unit, Option, List(0), Record(0), NestedRecord, NestedList, Action, Unknown}` | `ClSurfaceType.tag 0..11 and payload` | sources |
| `header_secrets` | `cl_header_secrets` | sources |
| `send_using` | `cl_send_using` | sources |
| `PRESS_OPACITY_TO` | `CL_PRESS_OPACITY_TO` | styles |
| `style_values` | `cl_style_values` | styles |
| `mod tags` | `cl_tags_*` | tags |
| `tags::AttrTarget` | `ClAttrTarget` | tags |
| `tags::AttrTarget::{Styles(0), Prop(0), InvertedBoolProp(0), Handler(0), Flex, Shorthand, Surface, MediaMetadata, DataTransfer}` | `ClAttrTarget.tag 0..8 and payload` | tags |
| `tags::HEAD_FIELDS` | `CL_TAGS_HEAD_FIELDS` | tags |
| `tags::PropTy` | `ClPropTy` | tags |
| `tags::PropTy::{Str, Bool, Int, Float}` | `ClPropTy.tag 0..3 and payload` | tags |
| `tags::Tag` | `ClTag` | tags |
| `tags::Tag.{node_type, fixed_styles, fixed_props, positional}` | `ClTag.{node_type, fixed_styles, fixed_props, positional}` | tags |
| `tags::attr` | `cl_tags_attr` | tags |
| `tags::attr_valued` | `cl_tags_attr_valued` | tags |
| `tags::prop_ty` | `cl_tags_prop_ty` | tags |
| `tags::renamed` | `cl_tags_renamed` | tags |
| `tags::rows` | `cl_tags_rows` | tags |
| `tags::style` | `cl_tags_style` | tags |
| `tags::tag` | `cl_tags_tag` | tags |
| `Inputs::{eq, fmt}` | `cl_inputs_eq, cl_inputs_fmt` | term |
| `mod termination` | `cl_termination_*` | term |
| `termination::Assumptions, Assumptions` | `ClAssumptions` | term |
| `termination::Assumptions::{AdmittedValues}` | `ClAssumptions.tag 0..0 and payload` | term |
| `termination::Bound, Bound` | `ClBound` | term |
| `termination::Bound::{AtMost(0), FromInput(0), FromInputs(0)}` | `ClBound.tag 0..2 and payload` | term |
| `termination::Check` | `ClCheck` | term |
| `termination::Check::bounds` | `cl_termination_check_bounds` | term |
| `termination::Check::coverage` | `cl_termination_check_coverage` | term |
| `termination::Check::has_warnings` | `cl_termination_check_has_warnings` | term |
| `termination::Check::iteration_sites` | `cl_termination_check_iteration_sites` | term |
| `termination::Check::new` | `cl_termination_check_new` | term |
| `termination::Check::warnings` | `cl_termination_check_warnings` | term |
| `termination::Check::with_render_bindings` | `cl_termination_check_with_render_bindings` | term |
| `termination::Coverage` | `ClCoverage` | term |
| `termination::Coverage::rows` | `cl_termination_coverage_rows` | term |
| `termination::Input, Input` | `ClTermInput` | term |
| `termination::Input::{Reply(0), Mutation(0), Slot(0), Snapshot(0), PersistedState(0), CarriedState(0), LateState(0), Locale(0), Parameter(0, 1), Route, RouteStack, RouteParameter(0), Query(0), Clock, Geometry, SharedFiles, Row(0), AnalysisSnapshotLimit, AnalysisCallbackLimit, AnalysisIncomplete, PlanValue}` | `ClTermInput.tag 0..20 and payload` | term |
| `termination::Inputs, Inputs` | `ClInputs` | term |
| `termination::Inputs::values` | `cl_termination_inputs_values` | term |
| `termination::LIST_STEP_LIMIT, LIST_STEP_LIMIT` | `CL_TERMINATION_LIST_STEP_LIMIT` | term |
| `termination::Site, Site` | `ClTermSite` | term |
| `termination::Site::{Action(0), Derive(0), State(0), Handler(0, 1), Timer(0), Sequence(0), Resource(0), RenderRegion(0), RenderNode(0)}` | `ClTermSite.tag 0..8 and payload` | term |
| `termination::SiteBound, SiteBound` | `ClSiteBound` | term |
| `termination::SiteBound.{site, steps, instances, assumptions}` | `ClSiteBound.{site, steps, instances, assumptions}` | term |
| `termination::SiteBound::holds_for_all_admitted_values` | `cl_termination_site_bound_holds_for_all_admitted_values` | term |
| `termination::plan_warnings` | `cl_termination_plan_warnings` | term |
| `termination::plan_warnings_mapped` | `cl_termination_plan_warnings_mapped` | term |
| `termination::termination_bounds, termination_bounds` | `cl_termination_bounds` | term |
| `DeclaredView` | `ClDeclaredView` | transforms |
| `DeclaredView.{extension, props, required, defaults, events}` | `ClDeclaredView.{extension, props, required, defaults, events}` | transforms |
| `EVENT_MARKER` | `CL_EVENT_MARKER` | transforms |
| `expand_row_deletes` | `cl_expand_row_deletes` | transforms |
| `is_module_tag` | `cl_is_module_tag` | transforms |
| `module_tags` | `cl_module_tags` | transforms |
| `names_tokens_outside_views` | `cl_names_tokens_outside_views` | transforms |
| `dataset::PAINT_PARTS` | `CL_DATASET_PAINT_PARTS` | vocabulary |
| `dataset::data_words, data_words` | `cl_dataset_data_words` | vocabulary |
| `dataset::hatch_words, hatch_words` | `cl_dataset_hatch_words` | vocabulary |
| `dataset::is_word` | `cl_dataset_is_word` | vocabulary |
| `dataset::part_value` | `cl_dataset_part_value` | vocabulary |
| `dataset::reserved` | `cl_dataset_reserved` | vocabulary |
| `dataset::word` | `cl_dataset_word` | vocabulary |
| `editor_grammar::KEYWORDS` | `CL_EDITOR_GRAMMAR_KEYWORDS` | vocabulary |
| `editor_grammar::check_source` | `cl_editor_grammar_check_source` | vocabulary |
| `editor_grammar::generate_textmate_grammar` | `cl_editor_grammar_generate_textmate_grammar` | vocabulary |
| `editor_grammar::generate_treesitter_grammar` | `cl_editor_grammar_generate_treesitter_grammar` | vocabulary |
| `mod dataset` | `cl_dataset_*` | vocabulary |
| `mod editor_grammar` | `cl_editor_grammar_*` | vocabulary |
| `mod part_colors` | `cl_part_colors_*` | vocabulary |
| `mod vocab` | `cl_vocab_*` | vocabulary |
| `part_colors::COLORS` | `CL_PART_COLORS_COLORS` | vocabulary |
| `part_colors::components` | `cl_part_colors_components` | vocabulary |
| `part_colors::property` | `cl_part_colors_property` | vocabulary |
| `vocab::ATTR_CANDIDATES` | `CL_VOCAB_ATTR_CANDIDATES` | vocabulary |
| `vocab::BOX_TRANSFORM_REFUSAL` | `CL_VOCAB_BOX_TRANSFORM_REFUSAL` | vocabulary |
| `vocab::BUTTON_DEFAULT_NOTE` | `CL_VOCAB_BUTTON_DEFAULT_NOTE` | vocabulary |
| `vocab::COMPILE_ATTRS` | `CL_VOCAB_COMPILE_ATTRS` | vocabulary |
| `vocab::CONTEXTUAL` | `CL_VOCAB_CONTEXTUAL` | vocabulary |
| `vocab::CompileAttr` | `ClCompileAttr` | vocabulary |
| `vocab::CompileAttr.{name, accepts, only, note}` | `ClCompileAttr.{name, accepts, only, note}` | vocabulary |
| `vocab::DATA_NOTE` | `CL_VOCAB_DATA_NOTE` | vocabulary |
| `vocab::HTML_CANDIDATES` | `CL_VOCAB_HTML_CANDIDATES` | vocabulary |
| `vocab::MODULE_NOTE` | `CL_VOCAB_MODULE_NOTE` | vocabulary |
| `vocab::RENAMED_CANDIDATES` | `CL_VOCAB_RENAMED_CANDIDATES` | vocabulary |
| `vocab::STYLE_DEFAULTS` | `CL_VOCAB_STYLE_DEFAULTS` | vocabulary |
| `vocab::STYLE_HOSTS` | `CL_VOCAB_STYLE_HOSTS` | vocabulary |
| `vocab::StyleHost` | `ClStyleHost` | vocabulary |
| `vocab::StyleHost.{host, on, none, why}` | `ClStyleHost.{host, on, none, why}` | vocabulary |
| `vocab::TAG_CANDIDATES` | `CL_VOCAB_TAG_CANDIDATES` | vocabulary |
| `vocab::TAG_NOTES` | `CL_VOCAB_TAG_NOTES` | vocabulary |
| `vocab::TRANSFER_FIELDS` | `CL_VOCAB_TRANSFER_FIELDS` | vocabulary |
| `vocab::accepts` | `cl_vocab_accepts` | vocabulary |
| `vocab::attrs` | `cl_vocab_attrs` | vocabulary |
| `vocab::authored_names` | `cl_vocab_authored_names` | vocabulary |
| `vocab::codec` | `cl_vocab_codec` | vocabulary |
| `vocab::collection_edge_refusal` | `cl_vocab_collection_edge_refusal` | vocabulary |
| `vocab::color_roles` | `cl_vocab_color_roles` | vocabulary |
| `vocab::compile_attr` | `cl_vocab_compile_attr` | vocabulary |
| `vocab::default` | `cl_vocab_default` | vocabulary |
| `vocab::detent_out_of_order` | `cl_vocab_detent_out_of_order` | vocabulary |
| `vocab::detent_word` | `cl_vocab_detent_word` | vocabulary |
| `vocab::html_tags` | `cl_vocab_html_tags` | vocabulary |
| `vocab::open_set` | `cl_vocab_open_set` | vocabulary |
| `vocab::refusal` | `cl_vocab_refusal` | vocabulary |
| `vocab::renamed` | `cl_vocab_renamed` | vocabulary |
| `vocab::screen_lock_note` | `cl_vocab_screen_lock_note` | vocabulary |
| `vocab::shorthand_rows` | `cl_vocab_shorthand_rows` | vocabulary |
| `vocab::style_hosts` | `cl_vocab_style_hosts` | vocabulary |
| `vocab::tag_note` | `cl_vocab_tag_note` | vocabulary |
| `vocab::tags` | `cl_vocab_tags` | vocabulary |
| `vocab::takes_roles` | `cl_vocab_takes_roles` | vocabulary |
| `vocab::transition_properties` | `cl_vocab_transition_properties` | vocabulary |

## Foundation progress

K owns the pinned version hash, unsigned operand narrowing, local advance,
diagnostic rows and ordering, warning summaries, style and rename tables,
lookup and press checks. The caller supplies operand-specific text.
The indexed LowerError becomes a flattened ClDiagnostic on the synchronous
ABI. Expression identity travels with the opaque Rust span, recovered
by the returned source ordinal. Rust owns the exchange buffers, converts
the argument and result types, calls the overflow message closure when
requested and projects the two K constant tables into static references.
The integrated adapter also removes the tag, valued attribute, role and
spelling implementations. The styles adapter
also uses K for class selection, shorthand projection, state row
checks and press placement. K owns the atom and decoration indices
and publication order. The remaining Rust includes condition typing and
selection storage, expression services, overflow analysis and plan storage.

The oracle links the reference and compiles the three modules with
private helpers verbatim beside the driver. It reads the inline operand
and warning fixtures, every style declaration and the missing-name test.
Vectors include full output bytes, target IDs and ordered diagnostic
indices. The integrated suites exercise the rest of the crate in context.
The adapter records successful K calls in each suite. The stock tests
do not request spelling suggestions on this pin. A separate scratch
probe calls both spelling entry points after all stock tests finish.
Another checks the scoped decoration table and prop rows in a textarea.
Three more check atom forms, style bindings and face publication.
The state probe checks complete encoded plans for class and node
rows in both mapping modes. A shorthand probe checks all twelve border
rows, the column-count error and both literal and conditional padding. A class
probe pairs mixed padding declarations and checks scroll insets.
The limits probe checks duplicate, shared and missing palette
functions, a recursion cycle and all three fold budget diagnostics.
The media probe checks all eleven names against both K projections
and rejects an unknown name.
The dependent is exact-engine-origin, whose
tests call lower_with_collection_port. See [evidence](evidence.json)
for commands and counts, and [research](research.md) for two additional
dependent suites with failures at the pin.

The current evidence header records targeted foundation, import and
adapter runs on the compiler named in pins. The combined scope field
distinguishes this checkpoint from a full group run. Each join entry
identifies its own K source hash. The 277-file joins include expressions
and values. The 278-file library adds the function name index. The
285-file library includes the class registry and the new validation
and expression modules from the 513a16a27 merge.
The 288-file assembly adds the expressions and values changes
from 7ed7c602af and the first graphics predicates.
Check each snapshot's own compiler, checker and suite records before
using it to describe the current integration.

## Joined build

The check discovers group drivers in [manifest order](GROUPS.tsv),
runs each one, tests imported record calls on native and Wasm,
and builds a single library for the adapter. The four foundation modules,
the four modules in [tags](tags/README.md), the eight
[styles](styles/README.md) modules and the [values](values/README.md),
[locales](locales/README.md), [sites](sites/README.md), [expressions](expressions/README.md),
[sources](sources/README.md), [termination](term/README.md),
[transforms](transforms/README.md), [collections](collections/README.md),
[params](params/README.md), [assets](assets/README.md)
[graphics](graphics/README.md) and [layout warnings](warnings_layout/README.md)
adapters use the same library. Both lower and origin must reach K through
tag and value calls, locale services, site capture, selection programs, shape declarations,
source declarations, collection flows and tree transforms. Eight
collection work tests run again with the group's alternate bindings,
alongside four boundary tests. Their names are checked against the
stock results before counting them as supplemental cases. The
parameter call inventory is checked against the five installed
modules. Both lower and the 25 core evaluation tests must reach
their required parameter entries. The evaluation suite must also
reach layout and asset services. The 205 lower tests, 110 CLI
library tests and 12 CLI termination cases each require a completed
analysis pass plus completed termination calls. The origin suite
lowers plans without requesting this analysis at the pin. Lower
must also reach ten layout operations and the asset entries for
fonts, sounds, images, icons and color. The asset projection uses
the vendored SVG adapter with the same generated bindings. A separate layout probe replays
the group's vectors with the joined library and checks every recorded
operation. A separate SVG probe checks the four joined entry points,
440 tag inputs and the precedence of parent and child errors. The
group supplies the refusal code. Rust renders its pinned diagnostic
and passes through the source span. The width suite must also reach the collection width, local and field limits.
Before compiling the stock suites, the driver checks the 105 inline
lower tests and all 282 external Rust test files across four packages
against the pinned checkout. It records SHA-256 digests of the external
tests, generated bindings and changed projections. A second manifest
captures the files that add the private probes. It traces completed calls in a scratch copy
of the generated bindings. The styles installer obtains the
seven PAIRS from the values declaration so the remaining Rust callers
see the same row order as K. The original
tag match patterns remain input data for the unported Rust build script.
A copy named patterns.txt in the scratch overlay keeps them outside the
Rust module graph. K builds without the Rust tree. A projection of
constant storage supplies static slices to Rust. K selects descriptors,
checks the tree, decides roles and publishes recipient keys at runtime.

For a standalone snapshot keep the crate at `contract/lower`,
the published `base/snapshot` tree, `base/refresh.py` and the shared
`num` sources at the same revision. The params driver checks its
vendored numbers against the independent originals before compiling.

Run `./check.sh joined` for the group drivers, import probes and joined
build alone. Concurrent parent runs sharing a Cargo target lock each
group's output until the evidence has been read. Different groups
can proceed in parallel. A group failure fails both commands. When the library
still builds, the default check continues through foundation and the
adapter. It saves results in scratch as partial.json if a group failed,
leaving published evidence unchanged.

For a random sweep pass only changed file stems to
`oracle/mutate.sh` for foundation or `styles/oracle/mutate.sh` for
styles. Each uses one job and at most 40 faults per file. The
first stage compiles the dependencies of that file's recorded
vector blocks to Wasm. Survivors also run the original family
checks. Each scratch directory records the input hashes and pin.

Run `./check.sh foundation` to repeat the foundation tests on a new
compiler without waiting for the group drivers. It includes Rust
capture, generated inputs, bypass and mutation checks, and native
and Wasm replay. Each seeded fault builds a replay from the current
K and Rust answers. A [named refusal](oracle/foundation-refusals.json)
can be reused when the compiler, checker, source files, scripts,
vectors and entire generated mutant match. Unmatched edits require
fresh named test failures. The run writes `foundation.json` and
`foundation-refusals.json` to scratch.

For a focused replay run `./check.sh adapter`. This tests the record
imports, builds the full joined library and runs the same adapter
suites as the default check. It saves `shared.json` after the library
checks and `adapter.json` after the Rust suites in the printed scratch
directory. It excludes the standalone group and foundation
drivers and cannot update the crate's evidence. The report separates
existing Rust files modified in the overlay from new Rust modules.

Run `python3 -B oracle/coverage.py > "$work/aggregate.csv"`
with a scratch directory in work to read all ledgers in one table.
The command checks each path against the pinned tree and [partition](GROUPS.tsv).
It counts unpublished groups as untouched and follows the brief's newline
split when a group uses physical lines. Each checked-in row has one writer.

Run `python3 -B oracle/scaffolding.py` from the checkout to reproduce
the physical line counts below. The harness rows include tracked
sources in oracle directories and the check.sh drivers. Adapter
subdirectories have separate rows. Rust includes .inc fragments.
Shared K tests are the lead's direct sibling tests. The table excludes
vendored sources, data files and generated build output. None of these
lines contributes to the Rust coverage totals.

| Scope | Rust | Python | K | JavaScript | Shell | C |
|---|---:|---:|---:|---:|---:|---:|
| Lead harness | 987 | 2,604 | 3,443 | 109 | 59 | 0 |
| Lead adapter | 267 | 692 | 0 | 0 | 0 | 0 |
| Group harnesses | 51,581 | 20,095 | 23,945 | 572 | 453 | 8 |
| Group adapters | 38,789 | 6,636 | 154 | 0 | 0 | 0 |
| Shared K tests | 0 | 0 | 6,495 | 0 | 0 | 0 |
| Total | 91,624 | 30,027 | 34,037 | 681 | 512 | 8 |

For mixed Rust modules, exercising a subset of the behavior through K
does not establish replay of the entire test file. The inventory
accepts origin/work.rs as a test-only source module after checking
the parent declaration in origin.rs and the tests in the module.

The foundation run also compiles [generated comparisons](oracle/generate.rs)
against the unmodified private Rust sources and the forwarding modules.
The scratch bindings record each K call. The control must visit every
adapter export and each independent early return must fail the comparison.
The malformed UTF-8 check uses the raw ABI since Rust strings exclude
those inputs. Other groups have separate test and audit scopes.
