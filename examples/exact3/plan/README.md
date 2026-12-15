# exact-plan in Laser K

This is an experimental interface for the pinned Format-7 implementation.
The [aggregate](aggregate.csv) lists every assignment using the line
counts in the brief. The [lead ledger](coverage.csv) and each group's
coverage.csv list disjoint paths using the audit's LF counts. A name in this map
reserves an interface for a writer. Only implemented groups have runnable
entry points. The pinned Rust crate remains the reference for every row.
See [PLAN.md](PLAN.md) for writers, build order and the publication rules.

The lead covers entry, bytes, pool and the [envelopes](envelopes/README.md)
generators and field codecs. The join includes schema and row operations,
instruction assembly and decoding, values and page state, strings, messages
and surface arguments, plus semantic validation and component traversal.
The shared file has ID, span, error and row layouts. Schema supplies
the generated constants and 60 typed accessors. The digest suite has
a replay. The [codec](codec/README.md) admits and re-encodes owned
and static plans. Redecode, builders, launches, collections
and their test files still need work. Run [check.sh](check.sh) for [evidence](evidence.json)
and see [research.md](research.md) for limits and residual checks.

## Public interface

The mapping covers the crate root and its public modules at the pin,
including feature-gated and test-visible exports. The K prefix replaces
Rust module paths. Reexports refer to the same functions. In particular
`account_source` aliases `plan_is_account_source`, `bytecode::is_literal`
and `bytecode::MAX_STRING` reuse the root predicate and strings limit,
and `collection` includes the account, paging and write-site modules.
The `generated` glob is expanded below. All rows in the owner column
refer to the K stores described in the plan. Result buffers belong to
the receiving K scope, including a refusal's diagnostic bytes.

Fields and variants below retain their Rust names and declaration order
at the interface. A checked accessor reconstructs a logical field from
the representation in types.lsrk. IDs and lengths are u32, byte totals
are u64, u16 uses a range-checked u32 and f64 wire values keep raw bits.
Optional index fields use PLAN_NONE. Text uses a UTF-8 loan or PlanText
with explicit backing. A reference is a synchronous loan. Iterators use
front/back cursors. A callback becomes a cursor step or a closed dispatch.
Cloning copies plain records, retains shared handles or deep-copies
owned storage as appropriate. Drop releases the owner. Equality compares
contents except where identity is explicit. Serialize through the codec,
never through a machine struct layout.

### src/lib.rs

| Rust | K counterpart and logical fields or variants | Owner |
| --- | --- | --- |
| `STATIC_PAGES` | `PLAN_STATIC_PAGES` | plan |
| `ACTIVITY_PLACEMENTS` | `PLAN_ACTIVITY_PLACEMENTS` | plan |
| `HAPTIC_KINDS` | `PLAN_HAPTIC_KINDS` | plan |
| `StrId` | `PlanStrId` | plan |
| `IconPathId` | `PlanIconPathId` | plan |
| `IconPathId::raw_for_icon` | `plan_icon_path_id_raw_for_icon` | plan |
| `Code` | `PlanCode` · `offset`, `len` | plan |
| `Bytes` | `PlanBytes` · `offset`, `len` | plan |
| `PlanError` | `PlanError` · `Truncated`, `BadMagic`, `DeriveOrder`, `WrongEntry`, `WrongSurface`, `UnsupportedVersion`, `FormatDigestMismatch`, `UnadmittedTable`, `TableDigestMismatch`, `BadCount`, `BadUtf8`, `TrailingBytes`, `UnknownEnum`, `BadReference`, `BadCode`, `UnknownValueTag`, `NonFiniteValue`, `ValueTooDeep`, `RegionArms`, `ArmOwner`, `TimerWait`, `ZeroInterval`, `FrameTimer`, `MutationSlotOwned`, `MutationSlotType`, `FaceWeight`, `FaceStretch`, `FaceSource`, `DuplicateFace`, `StackMembers`, `StackMember`, `GenericStacks`, `TooManyStacks`, `SiteTooDeep`, `TypeCycle` | plan |
| `MAX_SITE_DEPTH` | `PLAN_MAX_SITE_DEPTH` | plan |
| `CodeError` | `PlanCodeError` · `Empty`, `Truncated`, `UnknownOpcode`, `NonFinite`, `BadIndex`, `BadEnum`, `NoReturn`, `BadJump` | plan |
| `CodeError::at` | `plan_code_error_at` | plan |
| `Plan::redecode` | `plan_redecode` | plan |
| `Plan::list_maximum` | `plan_list_maximum` | plan |
| `Plan::list_length_violation` | `plan_list_length_violation` | plan |
| `Plan::validate_semantics` | `plan_validate_semantics` | plan |
| `Plan::pagination` | `plan_pagination` | plan |
| `Plan::persistable` | `plan_persistable` | plan |
| `Plan::owner_region` | `plan_owner_region` | plan |
| `Plan::validate_mutation_slot` | `plan_validate_mutation_slot` | plan |
| `Plan::without_compiled_values` | `plan_without_compiled_values` | plan |
| `Plan::clear_account_initials` | `plan_clear_account_initials` | plan |
| `is_portable_asset_path` | `plan_is_portable_asset_path` | plan |
| `is_css_family_name` | `plan_is_css_family_name` | plan |
| `RUNNER_OWNED_SOURCES` | `PLAN_RUNNER_OWNED_SOURCES` | plan |
| `is_account_source` | `plan_is_account_source` | plan |
| `runner_owned_source` | `plan_runner_owned_source` | plan |
| `host_owned_source` | `plan_host_owned_source` | plan |
| `ResourceSource` | `PlanResourceSource` · `Ordinary`, `Runner`, `Account`, `CredentialedFetch`, `AccountDependent` | plan |
| `ResourceSource::unscoped` | `plan_resource_source_unscoped` | plan |
| `ResourceSource::host_owned` | `plan_resource_source_host_owned` | plan |
| `ResourceSource::account_scoped` | `plan_resource_source_account_scoped` | plan |
| `account_field` | `plan_account_field` | plan |
| `Plan::hatch_platform_bit` | `plan_hatch_platform_bit` | plan |
| `Plan::add_hatch` | `plan_add_hatch` | plan |
| `Plan::package_extensions` | `plan_package_extensions` | plan |
| `Plan::view_event_name` | `plan_view_event_name` | plan |
| `Plan::add_view` | `plan_add_view` | plan |
| `Plan::set_module_substitute` | `plan_set_module_substitute` | plan |
| `Plan::set_tool_face` | `plan_set_tool_face` | plan |
| `Plan::view_named` | `plan_view_named` | plan |
| `Plan::with_design` | `plan_with_design` | plan |
| `Plan::resource_each` | `plan_resource_each` | plan |
| `Plan::SERVING_ORIGIN` | `PLAN_SERVING_ORIGIN` | plan |
| `Plan::MISSING_SERVING_ORIGIN` | `PLAN_MISSING_SERVING_ORIGIN` | plan |
| `Plan::fetch_named` | `plan_fetch_named` | plan |
| `Plan::fetch_parts` | `plan_fetch_parts` | plan |
| `Plan::module_named` | `plan_module_named` | plan |
| `Plan::handles_hatch` | `plan_handles_hatch` | plan |
| `Plan::route_guard_resources` | `plan_route_guard_resources` | plan |
| `Plan::route_hold_slot` | `plan_route_hold_slot` | plan |
| `Plan::route_static_pages` | `plan_route_static_pages` | plan |

### src/asm.rs

| Rust | K counterpart and logical fields or variants | Owner |
| --- | --- | --- |
| `Label` | `PlanLabel` | assembler |
| `Arg` | `PlanArg` · `U8`, `U16`, `U32`, `F64`, `Str`, `Enum`, `Idx` | assembler |
| `Asm` | `PlanAsm` | assembler |
| `Asm::new` | `plan_asm_new` | assembler |
| `Asm::position` | `plan_asm_position` | assembler |
| `Asm::op` | `plan_asm_op` | assembler |
| `Asm::number` | `plan_asm_number` | assembler |
| `Asm::bool` | `plan_asm_bool` | assembler |
| `Asm::str` | `plan_asm_str` | assembler |
| `Asm::load_slot` | `plan_asm_load_slot` | assembler |
| `Asm::load_derive` | `plan_asm_load_derive` | assembler |
| `Asm::load_resource` | `plan_asm_load_resource` | assembler |
| `Asm::load_param` | `plan_asm_load_param` | assembler |
| `Asm::load_item` | `plan_asm_load_item` | assembler |
| `Asm::load_index` | `plan_asm_load_index` | assembler |
| `Asm::load_bound` | `plan_asm_load_bound` | assembler |
| `Asm::field` | `plan_asm_field` | assembler |
| `Asm::record` | `plan_asm_record` | assembler |
| `Asm::list` | `plan_asm_list` | assembler |
| `Asm::native_props` | `plan_asm_native_props` | assembler |
| `Asm::call` | `plan_asm_call` | assembler |
| `Asm::store_slot` | `plan_asm_store_slot` | assembler |
| `Asm::command` | `plan_asm_command` | assembler |
| `Asm::send` | `plan_asm_send` | assembler |
| `Asm::refresh` | `plan_asm_refresh` | assembler |
| `Asm::pending_resource` | `plan_asm_pending_resource` | assembler |
| `Asm::pending_mutation` | `plan_asm_pending_mutation` | assembler |
| `Asm::failed_mutation` | `plan_asm_failed_mutation` | assembler |
| `Asm::failure_mutation` | `plan_asm_failure_mutation` | assembler |
| `Asm::failed_resource` | `plan_asm_failed_resource` | assembler |
| `Asm::failure_resource` | `plan_asm_failure_resource` | assembler |
| `Asm::current_resource` | `plan_asm_current_resource` | assembler |
| `Asm::bind_local` | `plan_asm_bind_local` | assembler |
| `Asm::load_local` | `plan_asm_load_local` | assembler |
| `Asm::drop_local` | `plan_asm_drop_local` | assembler |
| `Asm::label` | `plan_asm_label` | assembler |
| `Asm::place` | `plan_asm_place` | assembler |
| `Asm::jump` | `plan_asm_jump` | assembler |
| `Asm::jump_if_false` | `plan_asm_jump_if_false` | assembler |
| `Asm::jump_if_none` | `plan_asm_jump_if_none` | assembler |
| `Asm::each_item` | `plan_asm_each_item` | assembler |
| `Asm::simple` | `plan_asm_simple` | assembler |
| `Asm::finish` | `plan_asm_finish` | assembler |
| `Asm::is_placed` | `plan_asm_is_placed` | assembler |

### src/builder.rs

| Rust | K counterpart and logical fields or variants | Owner |
| --- | --- | --- |
| `Face` | `PlanFace` · `source`, `weight`, `stretch`, `italic` | builder |
| `PlanBuilder` | `PlanBuilder` with private Plan | builder |
| `PlanBuilder::new` | `plan_builder_new` | builder |
| `PlanBuilder::from_plan` | `plan_builder_from_plan` | builder |
| `PlanBuilder::str` | `plan_builder_str` | builder |
| `PlanBuilder::code` | `plan_builder_code` | builder |
| `PlanBuilder::constant` | `plan_builder_constant` | builder |
| `PlanBuilder::data` | `plan_builder_data` | builder |
| `PlanBuilder::no_data` | `plan_builder_no_data` | builder |
| `PlanBuilder::primitive` | `plan_builder_primitive` | builder |
| `PlanBuilder::string_enum` | `plan_builder_string_enum` | builder |
| `PlanBuilder::option` | `plan_builder_option` | builder |
| `PlanBuilder::list` | `plan_builder_list` | builder |
| `PlanBuilder::list_with_maximum` | `plan_builder_list_with_maximum` | builder |
| `PlanBuilder::record` | `plan_builder_record` | builder |
| `PlanBuilder::font_family` | `plan_builder_font_family` | builder |
| `PlanBuilder::keyframes` | `plan_builder_keyframes` | builder |
| `PlanBuilder::sound` | `plan_builder_sound` | builder |
| `PlanBuilder::color_profile` | `plan_builder_color_profile` | builder |
| `PlanBuilder::theme_entry` | `plan_builder_theme_entry` | builder |
| `PlanBuilder::theme_token` | `plan_builder_theme_token` | builder |
| `PlanBuilder::axis` | `plan_builder_axis` | builder |
| `PlanBuilder::icon` | `plan_builder_icon` | builder |
| `PlanBuilder::font_stack` | `plan_builder_font_stack` | builder |
| `PlanBuilder::slot` | `plan_builder_slot` | builder |
| `PlanBuilder::query_param` | `plan_builder_query_param` | builder |
| `PlanBuilder::route` | `plan_builder_route` | builder |
| `PlanBuilder::set_route_presentation` | `plan_builder_set_route_presentation` | builder |
| `PlanBuilder::route_param` | `plan_builder_route_param` | builder |
| `PlanBuilder::redirect` | `plan_builder_redirect` | builder |
| `PlanBuilder::route_guard` | `plan_builder_route_guard` | builder |
| `PlanBuilder::route_guard_full` | `plan_builder_route_guard_full` | builder |
| `PlanBuilder::route_split` | `plan_builder_route_split` | builder |
| `PlanBuilder::route_split_bounds` | `plan_builder_route_split_bounds` | builder |
| `PlanBuilder::route_inspector` | `plan_builder_route_inspector` | builder |
| `PlanBuilder::route_window` | `plan_builder_route_window` | builder |
| `PlanBuilder::set_route_pages` | `plan_builder_set_route_pages` | builder |
| `PlanBuilder::set_route_policy` | `plan_builder_set_route_policy` | builder |
| `PlanBuilder::set_router` | `plan_builder_set_router` | builder |
| `PlanBuilder::locale` | `plan_builder_locale` | builder |
| `PlanBuilder::set_locale` | `plan_builder_set_locale` | builder |
| `PlanBuilder::set_format` | `plan_builder_set_format` | builder |
| `PlanBuilder::derive` | `plan_builder_derive` | builder |
| `PlanBuilder::set_derive_unsettled` | `plan_builder_set_derive_unsettled` | builder |
| `PlanBuilder::resource` | `plan_builder_resource` | builder |
| `PlanBuilder::mutation` | `plan_builder_mutation` | builder |
| `PlanBuilder::set_mutation_then` | `plan_builder_set_mutation_then` | builder |
| `PlanBuilder::set_mutation_mode` | `plan_builder_set_mutation_mode` | builder |
| `PlanBuilder::mutation_refreshes` | `plan_builder_mutation_refreshes` | builder |
| `PlanBuilder::source` | `plan_builder_source` | builder |
| `PlanBuilder::module` | `plan_builder_module` | builder |
| `PlanBuilder::fetch` | `plan_builder_fetch` | builder |
| `PlanBuilder::module_event` | `plan_builder_module_event` | builder |
| `PlanBuilder::tool` | `plan_builder_tool` | builder |
| `PlanBuilder::args` | `plan_builder_args` | builder |
| `PlanBuilder::action` | `plan_builder_action` | builder |
| `PlanBuilder::timer` | `plan_builder_timer` | builder |
| `PlanBuilder::frame_timer` | `plan_builder_frame_timer` | builder |
| `PlanBuilder::change_task` | `plan_builder_change_task` | builder |
| `PlanBuilder::set_timer_wait` | `plan_builder_set_timer_wait` | builder |
| `PlanBuilder::set_timer_tolerance` | `plan_builder_set_timer_tolerance` | builder |
| `PlanBuilder::set_timer_name` | `plan_builder_set_timer_name` | builder |
| `PlanBuilder::set_timer_gate` | `plan_builder_set_timer_gate` | builder |
| `PlanBuilder::sequence` | `plan_builder_sequence` | builder |
| `PlanBuilder::region` | `plan_builder_region` | builder |
| `PlanBuilder::surface` | `plan_builder_surface` | builder |
| `PlanBuilder::node` | `plan_builder_node` | builder |
| `PlanBuilder::set_looks` | `plan_builder_set_looks` | builder |
| `PlanBuilder::set_slot_init` | `plan_builder_set_slot_init` | builder |
| `PlanBuilder::set_slot_owner` | `plan_builder_set_slot_owner` | builder |
| `PlanBuilder::set_slot_late` | `plan_builder_set_slot_late` | builder |
| `PlanBuilder::set_slot_persist` | `plan_builder_set_slot_persist` | builder |
| `PlanBuilder::set_derive_body` | `plan_builder_set_derive_body` | builder |
| `PlanBuilder::set_resource_args` | `plan_builder_set_resource_args` | builder |
| `PlanBuilder::set_resource_each` | `plan_builder_set_resource_each` | builder |
| `PlanBuilder::resource_pages` | `plan_builder_resource_pages` | builder |
| `PlanBuilder::set_resource_context` | `plan_builder_set_resource_context` | builder |
| `PlanBuilder::set_resource_placeholder_value` | `plan_builder_set_resource_placeholder_value` | builder |
| `PlanBuilder::set_resource_initial` | `plan_builder_set_resource_initial` | builder |
| `PlanBuilder::set_resource_initial_args` | `plan_builder_set_resource_initial_args` | builder |
| `PlanBuilder::set_resource_placeholder` | `plan_builder_set_resource_placeholder` | builder |
| `PlanBuilder::set_resource_reader` | `plan_builder_set_resource_reader` | builder |
| `PlanBuilder::set_resource_transient` | `plan_builder_set_resource_transient` | builder |
| `PlanBuilder::set_resource_keep` | `plan_builder_set_resource_keep` | builder |
| `PlanBuilder::set_resource_gate` | `plan_builder_set_resource_gate` | builder |
| `PlanBuilder::set_resource_mount` | `plan_builder_set_resource_mount` | builder |
| `PlanBuilder::set_action_body` | `plan_builder_set_action_body` | builder |
| `PlanBuilder::component_def` | `plan_builder_component_def` | builder |
| `PlanBuilder::component_use` | `plan_builder_component_use` | builder |
| `PlanBuilder::component_def_frame` | `plan_builder_component_def_frame` | builder |
| `PlanBuilder::component_use_frame` | `plan_builder_component_use_frame` | builder |
| `PlanBuilder::component_slot` | `plan_builder_component_slot` | builder |
| `PlanBuilder::finish` | `plan_builder_finish` | builder |
| `PlanBuilder::plan` | `plan_builder_plan` | builder |

### src/bytecode.rs

| Rust | K counterpart and logical fields or variants | Owner |
| --- | --- | --- |
| `MAX_VALUE_NODES` | `PLAN_MAX_VALUE_NODES` | code |
| `MAX_VALUE_BYTES` | `PLAN_MAX_VALUE_BYTES` | code |
| `MAX_VALUE_DEPTH` | `PLAN_MAX_VALUE_DEPTH` | code |
| `MAX_LIST_STEPS` | `PLAN_MAX_LIST_STEPS` | code |
| `Instruction` | `PlanInstruction` · `pc`, `op`, `args`, `number` | code |
| `DecodeError` | `PlanDecodeError` · `pc` | code |
| `decode` | `plan_bytecode_decode` | code |
| `instructions` | `plan_bytecode_instructions` | code |
| `PageProjection` | `PlanPageProjection` · `resource`, `field`, `item`, `pc` | code |
| `page_projection` | `plan_bytecode_page_projection` | code |
| `page_derive` | `plan_bytecode_page_derive` | code |
| `transitive_instructions` | `plan_bytecode_transitive_instructions` | code |
| `page_query_key` | `plan_bytecode_page_query_key` | code |
| `stdlib_list_stepped` | `plan_bytecode_stdlib_list_stepped` | code |
| `stdlib_checks_string_extent` | `plan_bytecode_stdlib_checks_string_extent` | code |
| `stdlib_returns_option` | `plan_bytecode_stdlib_returns_option` | code |
| `js_binary_operator` | `plan_bytecode_js_binary_operator` | code |
| `js_number_literal` | `plan_bytecode_js_number_literal` | code |
| `js_number_expr` | `plan_bytecode_js_number_expr` | code |

### src/bytes.rs

| Rust | K counterpart and logical fields or variants | Owner |
| --- | --- | --- |
| `MAX_COUNT` | `PLAN_MAX_COUNT` | codec |
| `RESERVE` | `PLAN_RESERVE` | codec |
| `Reader` | `PlanReader` | reader |
| `Reader::new` | `plan_reader_new` | reader |
| `Reader::remaining` | `plan_reader_remaining` | reader |
| `Reader::reserve` | `plan_reader_reserve` | reader |
| `Reader::position` | `plan_reader_position` | reader |
| `Reader::is_empty` | `plan_reader_is_empty` | reader |
| `Reader::bytes` | `plan_reader_bytes` | reader |
| `Reader::count` | `plan_reader_count` | reader |
| `Reader::peek` | `plan_reader_peek` | reader |
| `Reader::u8` | `plan_reader_u8` | reader |
| `Reader::u16` | `plan_reader_u16` | reader |
| `Reader::u32` | `plan_reader_u32` | reader |
| `Reader::i32` | `plan_reader_i32` | reader |
| `Reader::u64` | `plan_reader_u64` | reader |
| `Reader::f64` | `plan_reader_f64` | reader |
| `Reader::string` | `plan_reader_string` | reader |
| `Reader::str` | `plan_reader_str` | reader |
| `Sticky` | `PlanReader` with sticky flag | sticky |
| `Sticky::new` | `plan_sticky_new` | sticky |
| `Sticky::failed` | `plan_sticky_failed` | sticky |
| `Sticky::fail` | `plan_sticky_fail` | sticky |
| `Sticky::position` | `plan_reader_position` | sticky |
| `Sticky::reserve` | `plan_reader_reserve` | sticky |
| `Sticky::count` | `plan_reader_count` | sticky |
| `Sticky::u8` | `plan_reader_u8` | sticky |
| `Sticky::u16` | `plan_reader_u16` | sticky |
| `Sticky::u32` | `plan_reader_u32` | sticky |
| `Sticky::i32` | `plan_reader_i32` | sticky |
| `Sticky::f64` | `plan_reader_f64` | sticky |
| `Sticky::finish` | `plan_sticky_finish` | sticky |
| `Writer` | `Arena[u8]` | writer |
| `Writer::into_vec` | `plan_writer_into_vec` | writer |
| `Writer::len` | `plan_writer_len` | writer |
| `Writer::is_empty` | `plan_writer_is_empty` | writer |
| `Writer::bytes` | `plan_writer_bytes` | writer |
| `Writer::u8` | `plan_writer_u8` | writer |
| `Writer::u16` | `plan_writer_u16` | writer |
| `Writer::u32` | `plan_writer_u32` | writer |
| `Writer::i32` | `plan_writer_i32` | writer |
| `Writer::u64` | `plan_writer_u64` | writer |
| `Writer::f64` | `plan_writer_f64` | writer |
| `Writer::string` | `plan_writer_string` | writer |

### src/collection.rs

| Rust | K counterpart and logical fields or variants | Owner |
| --- | --- | --- |
| `encode_origin_order` | `plan_collection_encode_origin_order` | collection |
| `ROW_FIELDS` | `PLAN_ROW_FIELDS` | collection |
| `WriteSite` | `PlanWriteSite` · `action`, `statement_offset`, `operation`, `argument`, `result`, `pending` | collection |
| `ServedPart` | `PlanServedPart` · `source`, `second_key`, `field_pointers` | collection |
| `FIELD_POINTER_DEPTH` | `PLAN_FIELD_POINTER_DEPTH` | collection |
| `served_graphql_pointer` | `plan_collection_served_graphql_pointer` | collection |
| `parse_field_pointer` | `plan_collection_parse_field_pointer` | collection |
| `invalid_field_pointer` | `plan_collection_invalid_field_pointer` | collection |
| `Declaration` | `PlanDeclaration` · `name`, `shape`, `key`, `authority`, `order`, `region`, `pitch`, `pending`, `current`, `failure`, `sites`, `entities`, `served` | collection |
| `Admission` | `PlanAdmission` · `Open`, `NoPort`, `InPlace` | collection |
| `Refusal` | `PlanRefusal` · `Count`, `Name`, `Authority`, `Order`, `Pitch`, `Shape`, `Key`, `Region`, `Action`, `Statement`, `Argument`, `ResultSlot`, `StatusSlot`, `BodyGuard`, `TooLarge`, `NoPort`, `ReplaceWhole`, `SetFields`, `AccountPolicy`, `AccountSource`, `AccountProjection`, `AccountFetch`, `Declaration`, `Source` | collection |
| `Error` | `PlanCollectionError` · `Format`, `Collection`, `ProductLinks` | collection |
| `composite_key` | `plan_collection_composite_key` | collection |
| `CollectionPlan` | `PlanCollectionPlan` | collection |
| `SelectCollection` | `PlanSelectCollection` | collection |
| `SelectCollection::select` | `plan_select_collection_select` | collection |
| `CollectionPlan::from_plan` | `plan_collection_plan_from_plan` | collection |
| `CollectionPlan::encode` | `plan_collection_plan_encode` | collection |
| `CollectionPlan::decode` | `plan_collection_plan_decode` | collection |
| `CollectionPlan::decode_extended` | `plan_collection_plan_decode_extended` | collection |
| `CollectionPlan::decode_flat` | `plan_collection_plan_decode_flat` | collection |
| `CollectionPlan::decode_served_extended` | `plan_collection_plan_decode_served_extended` | collection |
| `CollectionPlan::into_plan` | `plan_collection_plan_into_plan` | collection |
| `CollectionPlan::plan` | `plan_collection_plan_plan` | collection |
| `CollectionPlan::declaration` | `plan_collection_plan_declaration` | collection |
| `CollectionPlan::projected_order` | `plan_collection_plan_projected_order` | collection |
| `CollectionPlan::paging` | `plan_collection_plan_paging` | collection |
| `CollectionPlan::account_partition` | `plan_collection_plan_account_partition` | collection |
| `CollectionPlan::set_fields` | `plan_collection_plan_set_fields` | collection |
| `CollectionPlan::argument_site_visits` | `plan_collection_plan_argument_site_visits` | collection |
| `CollectionPlan::argument_instruction_visits` | `plan_collection_plan_argument_instruction_visits` | collection |
| `CollectionPlan::set_check_instruction_visits` | `plan_collection_plan_set_check_instruction_visits` | collection |
| `Declaration::has_projected_order` | `plan_declaration_has_projected_order` | collection |
| `Declaration::projected_order` | `plan_declaration_projected_order` | collection |
| `Declaration::has_mapped_fields` | `plan_declaration_has_mapped_fields` | collection |
| `Declaration::has_composite_key` | `plan_declaration_has_composite_key` | collection |
| `Declaration::is_in_served_order` | `plan_declaration_is_in_served_order` | collection |
| `row_field` | `plan_collection_row_field` | collection |
| `notebook_write_stamps` | `plan_collection_notebook_write_stamps` | collection |
| `WriteSites` | `PlanWriteSites` | collection |

### src/collection/account.rs

| Rust | K counterpart and logical fields or variants | Owner |
| --- | --- | --- |
| `AccountPartition` | `PlanAccountPartition` | collection |
| `AccountPartition::keep_sealed` | `plan_account_partition_keep_sealed` | collection |
| `AccountFrameWork` | `PlanAccountFrameWork` · `encodes`, `blocks`, `site_visits`, `frame_site_visits`, `payload_bytes`, `bytes` | collection |
| `CollectionPlan::needs_account_classification` | `plan_collection_plan_needs_account_classification` | collection |
| `CollectionPlan::classifications` | `plan_collection_plan_classifications` | collection |
| `CollectionPlan::from_plan_account` | `plan_collection_plan_from_plan_account` | collection |
| `CollectionPlan::account_frame_work` | `plan_collection_plan_account_frame_work` | collection |
| `CollectionPlan::decode_account` | `plan_collection_plan_decode_account` | collection |
| `CollectionPlan::decode_with_account` | `plan_collection_plan_decode_with_account` | collection |
| `Plan::needs_account_classification` | `plan_needs_account_classification` | plan |
| `Plan::resource_sources` | `plan_resource_sources` | plan |
| `Plan::account_call` | `plan_account_call` | plan |

### src/collection/paging.rs

| Rust | K counterpart and logical fields or variants | Owner |
| --- | --- | --- |
| `Paging` | `PlanPaging` · `max_pages` | collection |
| `Paging::new` | `plan_paging_new` | collection |
| `Paging::body_cursor` | `plan_paging_body_cursor` | collection |
| `paging_query_param_ok` | `plan_paging_query_param_ok` | collection |
| `paging_query_collision` | `plan_paging_query_collision` | collection |
| `CollectionPlan::from_plan_paged` | `plan_collection_plan_from_plan_paged` | collection |
| `CollectionPlan::decode_paged` | `plan_collection_plan_decode_paged` | collection |
| `CollectionPlan::decode_with_paging` | `plan_collection_plan_decode_with_paging` | collection |

### src/collection/write_sites.rs

| Rust | K counterpart and logical fields or variants | Owner |
| --- | --- | --- |
| `WriteSites` | `PlanWriteSites` | collection |
| `WriteSites::len` | `plan_write_sites_len` | collection |
| `WriteSites::is_empty` | `plan_write_sites_is_empty` | collection |
| `WriteSites::visits` | `plan_write_sites_visits` | collection |

### src/components.rs

| Rust | K counterpart and logical fields or variants | Owner |
| --- | --- | --- |
| `Plan::is_component_region` | `plan_is_component_region` | plan |
| `Plan::component_action_prop` | `plan_component_action_prop` | plan |
| `Plan::def_frame` | `plan_def_frame` | plan |
| `Plan::use_frame` | `plan_use_frame` | plan |
| `Plan::component_prop` | `plan_component_prop` | plan |

### src/entry.rs

| Rust | K counterpart and logical fields or variants | Owner |
| --- | --- | --- |
| `entry_identifier` | `plan_entry_identifier` | input |

### src/i18n.rs

| Rust | K counterpart and logical fields or variants | Owner |
| --- | --- | --- |
| `PluralCategory` | `PlanPluralCategory` · `Zero`, `One`, `Two`, `Few`, `Many`, `Other` | message |
| `PluralCategory::as_str` | `plan_plural_category_as_str` | message |
| `PluralCategory::parse` | `plan_plural_category_parse` | message |
| `plural_category` | `plan_plural_category` | message |
| `MatchKey` | `PlanMatchKey` · `Exact`, `Plural`, `Wildcard` | message |
| `CompiledVariant` | `PlanCompiledVariant` · `key`, `pattern` | message |
| `CompiledMessage` | `PlanCompiledMessage` · `Simple`, `Match` | message |
| `compile_message` | `plan_compile_message` | message |
| `CompiledMessage::referenced_placeholders` | `plan_compiled_message_referenced_placeholders` | message |
| `CompiledMessage::evaluate` | `plan_compiled_message_evaluate` | message |
| `CatalogIssue` | `PlanCatalogIssue` · `MissingKey`, `UnusedKey`, `InvalidMessage`, `PlaceholderMismatch`, `UntranslatedAxLabel` | message |
| `audit_locale_catalogs` | `plan_audit_locale_catalogs` | message |
| `pseudo_localize` | `plan_pseudo_localize` | message |

### src/launch_set.rs

| Rust | K counterpart and logical fields or variants | Owner |
| --- | --- | --- |
| `Launch` | `PlanLaunch` · `Literal`, `RouteName`, `Param`, `Query`, `Eq`, `Not`, `If`, `Record`, `OptSome` | launch |
| `LaunchBody` | `PlanLaunchBody` · `Empty`, `Json`, `Graphql` | launch |
| `LaunchRow` | `PlanLaunchRow` · `resource`, `source`, `method`, `url`, `origin`, `headers`, `body`, `gate`, `args` | launch |
| `LaunchSet` | `PlanLaunchSet` · `rows`, `refused`, `visits` | launch |
| `LAUNCH_ROWS` | `PLAN_LAUNCH_ROWS` | launch |
| `Reads` | `PlanReads` · `plan` | launch |
| `Reads::source` | `plan_reads_source` | launch |
| `Reads::headers` | `plan_reads_headers` | launch |
| `Reads::token` | `plan_reads_token` | launch |
| `Lookup` | `seeds` of `plan_launch_set_derive_by` · 0 `Index`, `PLAN_LAUNCH_SCAN_SOURCES`, `PLAN_LAUNCH_EARLY_HEADERS`, `PLAN_LAUNCH_SCAN_THEME` | launch |
| `Lookup::source` | `plan_lookup_source` | launch |
| `Lookup::token` | `plan_lookup_token` | launch |
| `Index` | `PlanIndex` | launch |
| `Index::new` | `plan_index_new` | launch |
| `LaunchSet::derive` | `plan_launch_set_derive` | launch |
| `LaunchSet::derive_by` | `plan_launch_set_derive_by` | launch |
| `Debug` of `(rows, refused)` | `plan_launch_debug` | launch |
| `is_readonly_graphql_document` | `plan_is_readonly_graphql_document` | launch |

### src/mismatch.rs

| Rust | K counterpart and logical fields or variants | Owner |
| --- | --- | --- |
| `mismatch` | `plan_mismatch` | value store |

### src/page.rs

| Rust | K counterpart and logical fields or variants | Owner |
| --- | --- | --- |
| `SOURCE` | `PLAN_PAGE_SOURCE` | page |
| `FIELDS` | `PLAN_PAGE_FIELDS` | page |
| `NAVIGATION_TYPES` | `PLAN_PAGE_NAVIGATION_TYPES` | page |
| `GPU_TIERS` | `PLAN_PAGE_GPU_TIERS` | page |
| `Page` | `PlanPage` · `hidden`, `background`, `on_line`, `can_share`, `can_share_files`, `can_share_pictures`, `can_open_files`, `iframe_partition`, `has_focus`, `navigation`, `frozen`, `persisted`, `restores`, `gpu_tier` | page |
| `Page::from_bits` | `plan_page_from_bits` | page |
| `Page::bits` | `plan_page_bits` | page |
| `Page::in_background` | `plan_page_in_background` | page |
| `Page::gpu_tier` | `plan_page_gpu_tier` | page |
| `Page::navigation_type` | `plan_page_navigation_type` | page |
| `Page::visibility_state` | `plan_page_visibility_state` | page |
| `Page::field` | `plan_page_field` | page |

### src/pool.rs

| Rust | K counterpart and logical fields or variants | Owner |
| --- | --- | --- |
| `Strings` | `PlanStrings` | strings |
| `Strings::len` | `plan_strings_len` | strings |
| `Strings::is_empty` | `plan_strings_is_empty` | strings |
| `Strings::get` | `plan_strings_get` | strings |
| `Strings::iter` | `plan_strings_iter` | strings |
| `Strings::push` | `plan_strings_push` | strings |
| `Strings::extend` | `plan_strings_extend` | strings |
| `Strings::set` | `plan_strings_set` | strings |
| `Strings::identity` | `plan_strings_identity` | strings |

### src/shared.rs

| Rust | K counterpart and logical fields or variants | Owner |
| --- | --- | --- |
| `Str` | `PlanStr` | value store |
| `Str::ptr_eq` | `plan_str_ptr_eq` | value store |
| `Str::as_str` | `plan_str_as_str` | value store |
| `Str::strong_count` | `plan_str_strong_count` | value store |
| `HeapStr` | `PlanHeapStr` | value store |
| `InlineStr` | `PlanInlineStr` | value store |
| `InlineStr::CAP` | `PLAN_INLINE_CAP` | value store |
| `Items` | `PlanItems` | value store |
| `Items::ptr_eq` | `plan_items_ptr_eq` | value store |
| `Items::addr` | `plan_items_addr` | value store |
| `Items::strong_count` | `plan_items_strong_count` | value store |
| `Items::as_slice` | `plan_items_as_slice` | value store |
| `Str::addr` | `plan_str_addr` | value store |

### src/strings.rs

| Rust | K counterpart and logical fields or variants | Owner |
| --- | --- | --- |
| `validate_message` | `plan_validate_message` | message |
| `placeholders` | `plan_placeholders` | message |
| `fill` | `plan_fill` | message |
| `hour_cycle` | `plan_hour_cycle` | message |
| `format_tag` | `plan_format_tag` | message |
| `Plan::resolve_locale` | `plan_resolve_locale` | plan |
| `Plan::localized` | `plan_localized` | plan |
| `Plan::format_data` | `plan_format_data` | plan |
| `MAX_STRING` | `PLAN_MAX_STRING` | message |

### src/surface_arguments.rs

| Rust | K counterpart and logical fields or variants | Owner |
| --- | --- | --- |
| `MARKER` | `PLAN_SURFACE_MARKER` | surface |
| `record_len` | `plan_record_len` | surface |
| `record` | `plan_record` | surface |
| `declared` | `plan_declared` | surface |
| `Undeclared` | `PlanUndeclared` · `Name`, `Arity` | surface |
| `Undeclared::surface` | `plan_undeclared_surface` | surface |
| `undeclared` | `plan_undeclared` | surface |

### src/units.rs

| Rust | K counterpart and logical fields or variants | Owner |
| --- | --- | --- |
| `Units` | `PlanUnits` | plan or collection |
| `Units::plan` | `plan_units_plan` | plan or collection |
| `Units::each_unit` | `plan_units_each_unit` | plan or collection |
| `Units::needs_account_classification` | `plan_units_needs_account_classification` | plan or collection |

### src/unsettled.rs

| Rust | K counterpart and logical fields or variants | Owner |
| --- | --- | --- |
| `Plan::unsettled_body` | `plan_unsettled_body` | plan |
| `Plan::read_code` | `plan_read_code` | plan |
| `Plan::read_code_in` | `plan_read_code_in` | plan |
| `Plan::owner_frames` | `plan_owner_frames` | plan |
| `Plan::frame_cut` | `plan_frame_cut` | plan |
| `is_literal` | `plan_is_literal` | plan |

### src/value.rs

| Rust | K counterpart and logical fields or variants | Owner |
| --- | --- | --- |
| `Value` | `PlanValue` · `Number`, `Bool`, `HeapStr`, `InlineStr`, `Unit`, `Option`, `List`, `Record` | value store |
| `Value::str` | `plan_value_str` | value store |
| `Value::text` | `plan_value_text` | value store |
| `Value::str_shared_for_tests` | `plan_value_str_shared_for_tests` | value store |
| `Value::text_len` | `plan_value_text_len` | value store |
| `Value::is_str` | `plan_value_is_str` | value store |
| `Value::to_shared_str` | `plan_value_to_shared_str` | value store |
| `Value::same_str` | `plan_value_same_str` | value store |
| `Value::str_strong_count` | `plan_value_str_strong_count` | value store |
| `Value::str_identity` | `plan_value_str_identity` | value store |
| `Value::some` | `plan_value_some` | value store |
| `Value::NONE` | `PLAN_VALUE_NONE` | value store |
| `Value::record` | `plan_value_record` | value store |
| `Value::list` | `plan_value_list` | value store |
| `Value::as_number` | `plan_value_as_number` | value store |
| `Value::as_str` | `plan_value_as_str` | value store |
| `Value::as_bool` | `plan_value_as_bool` | value store |
| `Value::conforms` | `plan_value_conforms` | value store |
| `Value::typed` | `plan_value_typed` | value store |
| `Value::encode` | `plan_value_encode` | value store |
| `Value::to_bytes` | `plan_value_to_bytes` | value store |
| `Value::decode` | `plan_value_decode` | value store |
| `Value::from_bytes` | `plan_value_from_bytes` | value store |
| `Value::from_bytes_bounded` | `plan_value_from_bytes_bounded` | value store |
| `Plan::field_index` | `plan_field_index` | plan |
| `push_json_number` | `plan_push_json_number` | value store |
| `quote_json` | `plan_quote_json` | value store |
| `untyped_json` | `plan_untyped_json` | value store |

### Public traits, conversions and aliases

| Rust API | K counterpart | Owner |
|---|---|---|
| `str_value!`, `Value::from` (&str, String, Str), Default, Debug, PartialEq | plan_value_is_str, plan_value_str, plan_value_from_shared, Unit, plan_value_debug, plan_value_eq | value store |
| `Str` From, Deref, AsRef, Borrow, Piece, Display, Debug, equality with str | plan_str_new, plan_str_as_str, plan_str_push_to, plan_str_debug, plan_str_eq | value store |
| `Items` From (Vec, array, Drain, slice), FromIterator, IntoIterator, Deref, Borrow, AsRef, Default, PartialEq, Debug | plan_items_from, plan_items_iter, plan_items_as_slice, empty items, plan_items_eq, plan_items_debug | value store |
| `Strings` Default, Clone, Index, IntoIterator, Debug, PartialEq | plan_strings_new, plan_strings_clone, plan_strings_get, plan_strings_iter, plan_strings_debug, plan_strings_eq | strings |
| `Writer` Default, Clone, Debug and `Reader` Clone, Debug | arena_new, plan_writer_clone, byte inspection, cursor copy and inspection | writer or reader |
| `IconPathId` Debug, Eq | redacted diagnostic, equality only. Only raw_for_icon converts to StrId | plan |
| `PlanError` and collection `Error` Display, Error, From PlanError | plan_error_display, plan_collection_error_display, PlanCollectionError with Format tag | receiver |
| `WriteSites` Vec alias or counted implementation with From, Clone, Deref, DerefMut, IntoIterator, PartialEq | plan_write_sites_from, clone, access, iter and eq with shared work counters | collection |
| `SelectCollection::Checked`, `Units` for Plan, CollectionPlan and references, `Lookup` for Index | checked collection handle, plan_units_* with optional site run, plan_lookup_* on explicit index | collection or launch |
| Derived Copy, Clone, Default, Debug, Eq, PartialEq, Hash and ordering where exposed | fieldwise operations, declared defaults, checked retention and release for shared fields, ordered structural projections for keys | row owner |

### Generated public interface

Expand `T` in the following table for **each** family below. Its fields
are in wire order. The accessor column retains the generator's exact
singular spelling. Scalar names within a family use the same ordinal
as format.json. A schema writer validates this projection against the pin.

| Rust | K counterpart | Owner |
|---|---|---|
| Plan and its header fields kernel_schema_digest, compiler_identity, app_id, router, locale, format, snapshot_entry, surface, snapshot_refresh | PlanHeader | plan |
| Plan.strings, code, data, each table field | PlanStrings with text stores, two byte stores, PlanTable directory and cells | plan |
| TId, TRange with start and len, iter, is_empty, TRow | checked u32 scoped to T, PlanRange and plan_range_iter / plan_range_is_empty, PlanTRow projection | plan |
| Rows, RowsIter, Row::WIDTH and read, len, is_empty, get, iter, to_mut, is_lent, next, next_back, size_hint | PlanTable, PlanRowsIter, plan_rows_* for each operation. Use wire width for lent tables | plan |
| table_id::COUNT, each upper-case table name, BASE_MASK, PAGINATED_MASK, COMPONENT_MASK, FRAMES_MASK, CORE_MASK, OPTIONAL_MASK, ALL_MASK, name, table_digest | PLAN_TABLE_ followed by constant name, plan_table_name, plan_codec_table_digest, plan_schema_*_mask | schema and [codec](codec/README.md) |
| FORMAT_DIGEST, FORMAT_VERSION, MAX_TABLE_ROWS, HEADER_EXT_FEATURES, HEADER_COMPILER_IDENTITY, MAGIC | PLAN_ followed by constant name | schema |
| StdlibDefault (Number, Str), Operand (U8, U16, U32, F64, Str, Enum, Idx) | PlanStdlibDefault, PlanOperand | schema |
| Stdlib arity, localized, params, min_arity, defaults, omitted, returns and Opcode operands | plan_stdlib_ followed by method, plan_opcode_operands | schema |
| collection DIGEST, MAGIC, ORIGIN, KEY_ASCENDING, ORIGIN_ORDER_DIGEST, SERVED_DIGEST, SERVED_EXTENDED_DIGEST, SERVED, SERVED_ORDER, SERVED_PAGED_DIGEST, ACCOUNT_ORIGIN_DIGEST, ACCOUNT_POLICY_KEEP_SEALED | PLAN_COLLECTION_ followed by constant name | schema |
| collection Operation (Add, Put, Remove, Set) | PlanOperation | collection |

| Plan method | K counterpart | Owner |
|---|---|---|
| `str` | `plan_str` | plan |
| `code` | `plan_code` | plan |
| `bytes` | `plan_bytes` | plan |
| `each_code` | `plan_each_code` | plan |
| `each_bytes_mut` | `plan_each_bytes_mut` | plan |
| `populated_tables_mask` | `plan_populated_tables_mask` | plan |
| `uses_components_format` | `plan_uses_components_format` | plan |
| `uses_frames_format` | `plan_uses_frames_format` | plan |
| `optional_table_digests` | `plan_optional_table_digests` | plan |
| `encode` | `plan_encode` | plan |
| `structure` | `plan_structure` | plan |
| `decode_snapshot` | `plan_decode` with PLAN_CODEC_SNAPSHOT and an entry | plan |
| `decode_terminal` | `plan_decode` with PLAN_CODEC_TERMINAL | plan |
| `decode` | `plan_decode` | plan |
| `decode_static` | `plan_decode_static` | plan |
| `decode_admitted` | `plan_decode` with an admission mask | plan |
| `decode_admitted_static` | `plan_decode_static` with an admission mask | plan |
| `decode_terminal_admitted` | `plan_decode` with PLAN_CODEC_TERMINAL and an admission mask | plan |
| `validate` | `plan_validate` | plan |
| `validate_admitted` | `plan_validate_admitted` | plan |
| `check_code` | `plan_check_code` | plan |

| Table / T | Plan accessor → K | Fields |
|---|---|---|
| types / Types | `type_` → `plan_type_` | kind, elem, fields, name |
| fields / Fields | `field` → `plan_field` | name, ty |
| faces / Faces | `face` → `plan_face` | source, weight, weight_max, stretch_min, stretch_max, italic |
| families / Families | `familie` → `plan_familie` | name, faces |
| stacks / Stacks | `stack` → `plan_stack` | members |
| stack_members / StackMembers | `stack_member` → `plan_stack_member` | kind, family |
| slots / Slots | `slot` → `plan_slot` | name, ty, init, owner, late, persist |
| derives / Derives | `derive` → `plan_derive` | name, ty, body, owner, unsettled |
| resources / Resources | `resource` → `plan_resource` | name, source, args, context, ty, initial, initial_args, reader, placeholder, placeholder_value, each, transient, keep, gate |
| mutations / Mutations | `mutation` → `plan_mutation` | name, slot, ty, refreshes, then, mode |
| mutation_refreshes / MutationRefreshes | `mutation_refreshe` → `plan_mutation_refreshe` | resource |
| args / Args | `arg` → `plan_arg` | expr |
| sources / Sources | `source` → `plan_source` | name, params, ty |
| modules / Modules | `module` → `plan_module` | source, extension, package, declared, send, live, request, sync, substitute |
| fetch_parts / FetchParts | `fetch_part` → `plan_fetch_part` | name, value |
| fetches / Fetches | `fetche` → `plan_fetche` | source, method, url, origin, params, headers, body, document, pointer |
| module_events / ModuleEvents | `module_event` → `plan_module_event` | extension, package, declared, action, raised, hold, budget |
| tools / Tools | `tool` → `plan_tool` | name, consequence, additive, idempotent, closed, description, action, returns, fails, available, face |
| source_params / SourceParams | `source_param` → `plan_source_param` | ty |
| actions / Actions | `action` → `plan_action` | name, params, writes, body |
| params / Params | `param` → `plan_param` | name, ty |
| writes / Writes | `write` → `plan_write` | slot |
| timers / Timers | `timer` → `plan_timer` | change, wait, max_ms, tolerance_ms, interval_ms, action, once, frame, name, gated, gate, keyed, key |
| sequences / Sequences | `sequence` → `plan_sequence` | name, gated, gate, keyed, key, tracks, bpm, from, count_in, clock, clock_out, ended |
| regions / Regions | `region` → `plan_region` | kind, parent, arm, order, subject, key, arms |
| arms / Arms | `arm` → `plan_arm` | region |
| surface_args / SurfaceArgs | `surface_arg` → `plan_surface_arg` | name, expr |
| surfaces / Surfaces | `surface` → `plan_surface` | mode, name, args |
| nodes / Nodes | `node` → `plan_node` | node_type, parent, arm, order, bindings, handlers, surface |
| activity_slots / ActivitySlots | `activity_slot` → `plan_activity_slot` | name, root |
| bindings / Bindings | `binding` → `plan_binding` | kind, id, expr, written |
| looks / Looks | `look` → `plan_look` | node, state, bindings |
| handlers / Handlers | `handler` → `plan_handler` | event, action, args |
| routes / Routes | `route` → `plan_route` | name, pattern, parent, tab, notfound, render, activate, paint, pages, pages_args, presentation, detents |
| keyframes / Keyframes | `keyframe` → `plan_keyframe` | name, css |
| sounds / Sounds | `sound` → `plan_sound` | src, frames, rate, channels, digest |
| profiles / Profiles | `profile` → `plan_profile` | name, src, intent |
| theme / Theme | `theme` → `plan_theme` | name, role, value, kind, slices |
| theme_slices / ThemeSlices | `theme_slice` → `plan_theme_slice` | value |
| axes / Axes | `axe` → `plan_axe` | name, values |
| icons / Icons | `icon` → `plan_icon` | name, sf, view_box, path, svg |
| hatches / Hatches | `hatche` → `plan_hatche` | word, platforms |
| views / Views | `view` → `plan_view` | tag, extension, package, displayed, binds, agent |
| texts / Texts | `text` → `plan_text` | key, text |
| locales / Locales | `locale` → `plan_locale` | name, rtl, format, texts |
| query_params / QueryParams | `query_param` → `plan_query_param` | name |
| list_maxima / ListMaxima | `list_maxima` → `plan_list_maxima` | maximum |
| component_defs / ComponentDefs | `component_def` → `plan_component_def` | name, arm, props |
| component_uses / ComponentUses | `component_use` → `plan_component_use` | def, parent, arm, order, args |
| route_params / RouteParams | `route_param` → `plan_route_param` | route, name, is_query, kind, identity, required, default_value, enum_values |
| redirects / Redirects | `redirect` → `plan_redirect` | from_pattern, to_route, param_map, status |
| route_guards / RouteGuards | `route_guard` → `plan_route_guard` | route, predicate, redirect_to, slot_name, resources, pending_component, hold_slot |
| route_splits / RouteSplits | `route_split` → `plan_route_split` | route, width, min_width, min_pane, max_pane |
| route_windows / RouteWindows | `route_window` → `plan_route_window` | route, policy |
| component_def_frames / ComponentDefFrames | `component_def_frame` → `plan_component_def_frame` | def, slots, action_props |
| component_use_actions / ComponentUseActions | `component_use_action` → `plan_component_use_action` | target, curried |
| component_use_frames / ComponentUseFrames | `component_use_frame` → `plan_component_use_frame` | use_id, action_args, slot_arm |
| component_slots / ComponentSlots | `component_slot` → `plan_component_slot` | def, parent, arm, order |
| route_inspectors / RouteInspectors | `route_inspector` → `plan_route_inspector` | route |
| resource_pages / ResourcePages | `resource_page` → `plan_resource_page` | resource, cursor_ty, query_key_expr, next_expr, max_pages |

For each enum E, map E::ALL, from_wire and name to PLAN_E_ALL,
plan_e_from_wire and plan_e_name (snake case). Opcode uses Debug for its name. All except Opcode also
expose plan_e_from_name. The schema owns the ordered variants.

| Rust enum | K type | Variants |
|---|---|---|
| ActivatePolicy | PlanActivatePolicy | Inferred, Idle, Never, Interaction |
| BindingKind | PlanBindingKind | Prop, Style |
| EventKind | PlanEventKind | Press, Change, Hover, Focus, Blur, Key, Submit, Load, Message, Contextmenu, Dblclick, Swiperight, Scroll, Navigate, Heightrelease, Transformgeometry, Transformrelease, Reorderdrop, Reachstart, Reachend, Loadedmetadata, Durationchange, Timeupdate, Play, Playing, Pause, Ended, Waiting, Seeking, Seeked, Ratechange, Volumechange, Error, Canplay, Pan, Select, Refresh, Input, Cancel, Panrelease, Pointerdown, Pointerup, Pointermove, Copy, Cut, Paste, Selectionchange, Beforeunload, Wheel, Drop, Resize, Seekbackward, Seekforward, Seekto, Previoustrack, Nexttrack, Stop, Fullscreenchange, Keyup, Keycapture, Intersect, Focusin, Focusout, Close, Toggle, Scrollend, Beforeinput, Midimessage, Dragenter, Dragleave, Currententrychange, Navigatesuccess, Navigateerror, Atompress, Newwindow, Download, Capture, Userpromptopened, Enterpictureinpicture, Leavepictureinpicture, Pictureinpictureerror, Historyswipe, Swipeleft, Scrolldragstart, Scrolldragend, Detentrelease, Longpress, Keyboardgeometrychange, Dragstart, Dragend, Dragover, Pancancel |
| MutationMode | PlanMutationMode | Newest, Queue, Parallel |
| PaintPolicy | PlanPaintPolicy | Settled, Boot |
| RegionKind | PlanRegionKind | When, Match, Each |
| RenderPolicy | PlanRenderPolicy | Client, Build, Cached, Request |
| RouteParamKind | PlanRouteParamKind | Text, SafeUint, SafeInt, Bool, Enum |
| RoutePresentation | PlanRoutePresentation | Push, Sheet, FullScreen, ModalOnCompact |
| StackMemberKind | PlanStackMemberKind | Family, SystemUi, UiSansSerif, SansSerif, UiSerif, Serif, UiMonospace, Monospace, UiRounded |
| SurfaceArgsMode | PlanSurfaceArgsMode | Named, Positional |
| TypeKind | PlanTypeKind | Number, Bool, String, Unit, Option, List, Record |
| Stdlib | PlanStdlib | PerformanceNow, FormatTime, Length, IsEmpty, ToString, Floor, Max, Min, Open, Push, Replace, Back, Select, Go, Reset, Stack, Top, Depth, Params, SearchParam, EncodeURIComponent, EncodeRouteSegment, Includes, Trim, First, T, Map, Filter, Join, FormatDate, FormatNumber, Frame, Measure, At, StartsWith, EndsWith, Slice, ReplaceAll, ToLowerCase, Concat, IndexOf, Split, ElementFromPoint, ElementsFromPoint, QuerySelectorAll, ParseNumber, Ceil, Round, CalendarDiff, ToFixed, FormatDecimal, FormatDay, Sin, Cos, Sum, SortBy, ToUpperCase, Range, Flat, RangeFrame, SharedFiles, Fragment, EscapeHtml |
| Opcode | PlanOpcode | Number, Bool, Str, None, Unit, Some, LoadSlot, LoadDerive, LoadResource, LoadParam, LoadItem, LoadBound, Field, Record, List, Add, Sub, Mul, Div, Rem, Neg, Eq, Ne, Lt, Le, Gt, Ge, Not, Concat, Jump, JumpIfFalse, JumpIfNone, Unwrap, Call, StoreSlot, Command, Pop, BindLocal, LoadLocal, DropLocal, Return, Send, Refresh, PendingResource, PendingMutation, FailedResource, NativeProps, LoadIndex, Map, Filter, FailureResource, FailedMutation, FailureMutation, CurrentResource, MoreResource, RetryResource, HasMoreResource, CappedResource, PendingMoreResource, FailedMoreResource, FailureMoreResource |

## Reference run

The release oracle uses an untouched checkout at the Exact3 pin.
Set RUST_TREE to its root. Set LASER and LASER_LEAN_CHECK to the K
tools and CARGO_TARGET_DIR and LASER_CACHE_DIR to private build and
cache directories. The parent of CARGO_TARGET_DIR holds scratch runs.
The harness reads the pins in oracle/pins when KPORT is unset.

```bash
cd "$RUST_TREE"
cargo test --release --offline --locked -p exact-plan
```

The brief counts newline-separated fields including a final empty field
per file. Coverage uses those 19,080 lines across 41 paths.

## Lead checks

From the checkout run the harness below. It creates a unique directory
under scratch. The Rust drivers in oracle/ are test scaffolding only.
They link the unmodified release rlib and generated K bindings. The
Node driver replays Rust expectations in freestanding Wasm. The entry
predicate has no Rust unit test of its own. Its K test adds boundary
cases, and the differential covers every byte in both positions plus
a fixed-seed corpus. Invalid UTF-8 is refused before a Rust str exists.

```bash
cd examples/exact3/plan
./check.sh build
./check.sh
```

The writer uses the arena length as its committed prefix. The private
plan_writer_bytes_within and plan_writer_word_within also accept an
exclusive end offset for writes that have to leave space for a suffix.
Ordinary appends use the entire u32 address range subject to the arena
budget. A failed append restores the old prefix.

The reader takes the same immutable data loan at every call. Read
`r.error.tag` before using its answer. Zero means success, one gives the
short read's needed and available bytes in x and y, ten gives the bad
count in x, and eleven means invalid UTF-8. A failed count consumes its
prefix and invalid text consumes its declared bytes. Sticky keeps the
first error and returns zero on later reads. Ordinary reads start afresh.
`plan_reader_peek` returns PLAN_NONE at end. A successful borrowed str is
a validated PlanBytes inside data. Use the raw u64 of an f64 field to
round-trip NaNs exactly. The reader oracle cross-checks both modes,
including progress through the following byte, with full-state Wasm replay.

check.sh rebuilds the Rust oracle and writes evidence.json. It harvests
the four embedded pool cases through the pinned source file because its
decoder has crate visibility. The other drivers link the release crate.
Temporary streams and K test literals stay in scratch. Their hashes are
in evidence.json. Run `./check.sh bench` separately for paired entry
timings. Scaffolding totals 3,449 lines of oracle and gate code outside
the adapter, plus 10 in check.sh. oracle/adapter/ has 640 Rust, 220 K
and 105 Python lines. Counts exclude raw samples and generated bindings.
These files earn no port coverage.

Create a Writer with `var dst: Arena[u8]=arena_new(0)`. Append methods
return false on refusal, roll back the field and leave dst usable.
The scope can read the arena directly or call plan_writer_into_vec with
a measured destination. Success clears the buffer, failure changes
neither side. plan_reader_string appends the validated bytes to its
destination and returns a span there. On capacity refusal it restores
the reader position. The owning scope releases the arenas on exit.

## String store

Join debug.lsrk before pool.lsrk. Start one PlanSession(last: 0) per
key space and issue every store with plan_strings_new. An id of zero
means exhausted. Each store owns its PlanStrings, Arena[PlanText] and
Arena[u8]. Decode into an empty store. Supply the same immutable data
for every loan, even after cloning. A non-lent decode copies the encoded
records once. Decode publishes on success only. A capacity refusal
restores the original position, a wire error reports progress through
the offending field. Use the span from plan_strings_get only after
checking len against PLAN_NONE. Use plan_text_byte for indexed access.
Consume plan_strings_iter with next or next_back until PLAN_NONE, with
back minus front IDs remaining. Extend accepts an iterator over another
store. For an external producer push one string per yield.

A pooled replacement materializes loans, preserves IDs and changes
the cache key. Replacing an extra leaves the key and pooled loans
alone. Compare keys only within one session. The K key represents
storage identity without exposing an address. Clone has its own key.
Equality uses exact UTF-8 bytes. Debug appends a quoted list to a
writer. The owning scope releases the arenas on cancellation or exit.

## Integrated tests

The native adapter compiles the generated bindings in a separate
rlib. It copies Exact3 to scratch and replaces the bodies in entry.rs,
bytes.rs and pool.rs there. The pool tests are copied verbatim from
the original module. The stock and adapted suites share the same
locked dependencies. The unchanged exact-js-value tests exercise
the writer and pool through the value codec and builder. Three
additional Contract watch-manifest tests exercise entry_identifier.
The check requires a first-call trace from each of these paths.

A PlanBridge session holds a K writer or string store. Rust passes
borrowed input, retains an opaque Sticky error payload, and allocates
the requested output for Vec, String and borrowed &str. A loan into
K-owned bytes requires a copy into the Rust output cache. An exclusive
edit invalidates it. A static loan goes directly to the original input.
Clone and equality use copied messages between owner sessions. Rust
assigns each session a namespace for keys that cross this boundary.
Local adapters target the native tests. They do not promise thread
sharing, no_std, or the allocation profile of the original Rust types.

Wasm runs the entry, Reader and Sticky checks. On 9d7587d8 the
freestanding Arena probe also succeeds. The Node runner invokes
each of the four writer and eight pool tests, reloading the memory
view after every call. These cases include the owned string paths.
The allocating modules require no imports.

## Combined check

Run `./check.sh build` with the K tools and output directories to produce
both native libraries and their ABI bindings without a Rust checkout.
The printed directory also contains the ordered source list, merged
module and import diagnostics. The code/layout.lsrk snapshot comes
from the K instruction generator. The full gate compares its SHA-256
with fresh generator output.

The root check builds both the standalone join and the native import
projection from [PLAN.md](PLAN.md). It runs every landed group check
in its own copy under scratch, records its receipt in evidence.json
and updates the 41-row view from the checks that ran. Between merges
`python3 oracle/ledger.py` combines the checked-in writer receipts
for the same pins with the lead receipt. During a rerun the root
evidence still describes its last run. See each writer's evidence.json
for newer individual rows. A nested crate
such as plan/observe has its own ledger. See [LEAD-NOTES.md](LEAD-NOTES.md)
for dependency status, reader imports and shared type decisions.
Run `./check.sh lead` to repeat the two builds, lead and envelopes
checks, original fixtures and lead integration separately. Its receipt
identifies this scope and lists only those five files. It leaves the
aggregate untouched. The default still runs all landed groups.
The lead vendors base snapshot 002. Include text.lsrk before reader.lsrk.


The envelope group has 1,021 additional oracle lines, four launcher lines and a 39-line
Rust build-script I/O adapter. Its K generator runs in the root gate
before compiling exact-plan. The check compares all three emitted
files with the stock build and verifies that the crate and dependent
suites pass. Its standalone check records differential evidence.
The root gate supplies the integrated evidence. The checked-in schema,
code, values and texts launchers keep their own test counts.

## Decoder inputs for the next groups

Run `./check.sh fixtures` from this directory. The command builds the
pinned release oracle, then runs the ordinary assertions from query,
list_maxima and format with calls to Plan::decode and its variants
recorded in scratch. The three invalid check_code ranges are included.
The full gate also runs the unmodified stock and adapter suites.
The gate checks report.json and the declaration block digest against
[the pinned fixture hashes](oracle/fixture_hashes.json). It also runs
the two originally ignored symbol assertions in unstripped Rust test
executables before and after the lead substitutions. The upstream
damaged-tail allocation assertion fails independently on stock Rust.
See [research.md](research.md) for its output.

Each per-test .bin concatenates records until EOF. Read one mode byte,
a little-endian u128, then three byte strings each preceded by a
little-endian u32 length. Modes 0, 1, 2 and 3 select owned, static,
admitted and terminal decoding. The u128 is the admitted table mask.
Mode 4 checks code on a plan with the offset and length in bits 0 to
31 and 32 to 63. The strings are original input, canonical re-encoding
on successful decode and the Rust Debug error on refusal. A successful
code check has empty output and error. An empty file means the test
made no captured calls. The link inspection runs separately.
The harvest gives no test-file credit until all cases run against K.

The same command captures 116 launch sets and eight GraphQL predicates
from all 20 tests in launch_set.rs. In mode 5 the input is a plan and
the output begins with eight little-endian u32 visit counters, followed
by Rust Debug text for the row and refusal vectors. Mode 6 carries a
GraphQL string and a single result byte. Both modes use a zero mask.
Inside held(), capture runs after sampling the live and peak counters.
Seeded counter corruption and lookup substitutions stay Rust assertions.

Collection fixtures include all 64 ordinary cases across collection,
collection/projected_order, served_extended, collection_add_id and
collection_allocation. Both projected_order tests share the collection
directory. Modes 7, 8 and 9 are selected, extended and flat decode.
Admission 0 is Open, 1 is NoPort and 2 is InPlace. On successful decode
the output begins with a length-prefixed normalized plan followed by
Rust Debug text for the declaration, projection, account and paging.
Mode 10 records encode with a length-prefixed plan and Debug text for
the declaration slice, and returns the actual envelope. Mode 11 is the
ordinary plan snapshot decoder with the name "snapshot". All lengths
are little-endian u32. Debug projections are diagnostic data. They
cannot preserve every NaN payload or directly initialize typed K rows.

The block replay uses the original successful envelope bytes from
modes 7 through 10. It checks every name, declaration and optional
served suffix as a unit. The driver takes digest classification from
the pinned Rust output. Equal blocks share one test literal with a
repeat count. Admission, magic, body validation, linkage of the K
decoder and the damaged-tail case remain separate work.

Additional format modes record 3,430 calls. All 32 ordinary format
tests now contribute observations.

| Mode | Input and expected result |
|---|---|
| 12 | Encoded plan and validation error, empty on success |
| 13 | Encoded plan and structure bytes |
| 14 | Builder plan before finish and normalized output or error |
| 15 | Length-prefixed plan followed by value bytes, type ID in the mask and one result byte |
| 16 | Value bytes and their canonical encoding or error |
| 17 | Remaining bytes of a value reader, final position in the mask and value bytes or error |
| 18 | Four-byte count, full zero-padded input length in the mask and u64 count or error |
| 19 | The assembler fixture's final instruction stream |
| 20 | The pinned format digest in little-endian order |

The assembler and digest modes give expected outputs only. Preserve
their source fixture steps when implementing the K replay.

## Typed launch and collection observations

Use the sibling `.rows` file with each fixture's `.bin` file. Walk
the original calls in order. Only modes 5 and 7 through 10 have a
matching record, consisting of the same mode byte, a u32 byte count
and that many payload bytes. A refused decode has an empty payload
and keeps its original diagnostic in the main file. A refused encode
still has all input declarations. The reference writer is
[projections.rs](oracle/projections.rs). The independent reader in
[projections.py](oracle/projections.py) checks boundaries and recovers
the whole declaration block of every successful call.

All integers are little endian. Counts and IDs are u32. A list has
a count followed by its elements. Text is a byte list in UTF-8.
Each optional element starts with one presence byte, followed by its
value if present. Every boolean, tag and operation takes one byte.
This is a test interchange format. It preserves the presence of a
sentinel-valued ID and all 64 bits of a pitch.

- Mode 5 starts with eight u32 visit counters and a list of launch
  rows. A row holds resource, source, method, URL, origin, a list of
  header text pairs, body, gate term and a list of named terms.
  Body 0 is empty, 1 is JSON and 2 carries GraphQL text. The rows are
  followed by a list of refusal names, reason strings and optional gates.
- Terms have a tag followed by their arguments in source order. Tag 0
  takes a byte list from Value::to_bytes, 1 is RouteName, 2 takes a
  u32 parameter, 3 takes query text, 4 takes two terms, 5 takes one,
  6 takes three, 7 takes a list of named terms and 8 takes one term.
  Each named term has its text key first.
- Mode 10 carries a list of declarations. Each has name, shape, key,
  authority byte, order bytes as a list, region, raw pitch bits,
  pending, current, failure, a list of write sites, a list of entity
  strings and an optional served part. Site fields are action, statement
  offset, operation, argument offset and length, optional result and
  optional pending. Served fields are source, optional second key and
  a list of pointer strings.
- Successful modes 7 through 9 carry a single declaration, optional
  projected order (field and descending flag), a keep-sealed flag
  and optional paging (u32 maximum pages and an optional pair of
  cursor pointer and query name).

## Additional mutation sweeps

Set PLAN_VECTORS to the root check's printed scratch directory and
PLAN_ENVELOPES to the directory on the first line of its envelopes.log.
Set TMPDIR to the scratch parent. From this directory use
`kmutate writer.lsrk --root . --run 'python3 oracle/fault.py writer.lsrk'`.
Replace both occurrences of the path for each lead source, including
envelopes/fields.lsrk and each generator module. Run against matching
successful evidence. The helper verifies the pinned vector hashes in
the scratch inputs before embedding them. It uses a native release
entry point for the larger reader and generator inputs. The ordinary
check runs those same tests on all three arms.

### Cost and allocation observations for launch

In format-inputs/launch_set/costs.dat each entry has one mode byte,
a u32-length-prefixed encoded plan, eight visit counts, eight bounds
(all u32) and two u64 values. All integers are little endian. Mode 0
contains the 26 law checks and mode 1 the 14 linearity checks. Both
store scale (1 or 8) and zero. Mode 2 stores constructed and charged
node counts. Mode 3 stores extra peak and retained bytes. Capture
happens after reading the counters. Host allocation sizes stay outside
the portable digest. The original tests still check their bounds.
The stream includes deliberate violations, so a replay of ordinary
derivation should use the indexed cases as its reference. See
oracle/launch_work.py for ordering and the exact expected violations.

The root checker keeps the detailed receipt in its printed scratch
directory on failure. It checks the compiler digest, input tree and
all 41 staged rows before publishing results into the checkout. When
checking across a merge, run from an archive of the revision so the
writer sources, launchers and coverage claims stay together.

### Ignored damaged-tail allocation test

Run `./check.sh damaged` to capture the original envelope and the
damaged one in whole.bin and damaged.bin in the printed directory.
The probe copies the fixture into scratch and observes it only after
the allocation counter stops. It checks the four-byte body length,
the missing final byte and the exact truncation diagnostic. Cargo's
test status propagates unchanged. The stock ignored case exits 101
on the reference host because it allocates one body-sized buffer.
The ordinary gate leaves this upstream case ignored.

### Builder observations

Run `./check.sh builder` to produce a .builder file per ordinary query,
list_maxima and format test. The 39 tests retain all original assertions.
Thirty-two of them make 648 calls to the selected methods. The check
compares both the original decoder streams and these additional records
against their pinned hashes. Empty files indicate no selected calls.

Each record contains a one-byte operation, a length-prefixed argument
block, a u32 result, a u32 length and the length-prefixed encoded plans
immediately before and after the call. Integers and u32 length prefixes
are little endian. Text is UTF-8. Repeat sequences to the end of the
argument block. The result is an ID with length zero except for code
and constant, which return offset and length, and query_param, which
has two zero words.

| Tag | Call | Argument block |
|---|---|---|
| 0 | str | Raw text |
| 1 | primitive | One type kind byte |
| 2 | list | u32 element ID |
| 3 | list_with_maximum | u32 element ID and u32 maximum, zero for absent |
| 4 | option | u32 element ID |
| 5 | record | Length-prefixed name, then pairs of length-prefixed name and u32 type ID |
| 6 | string_enum | Length-prefixed strings |
| 7 | code | Assembled body from the returned code range |
| 8 | constant | Encoded Value |
| 9 | query_param | Raw text |
| 10 | theme_entry | Zero byte followed by length-prefixed name, role and value |
| 11 | theme_token | Kind byte followed by length-prefixed name, role, value and slices |

These are observations at selected calls. The encoded plan omits the
builder's private indices, pending theme strings and body cache. Preserve
the original construction and resume sequence when replaying the tests.
Tag 7 captures the assembled pool input after label resolution.

The full gate normally checks one group at a time. With capacity for
two independent group checks, use `PLAN_GROUP_JOBS=2 ./check.sh`.
Each may run Cargo with the environment's job count. The joined builds
finish first. The lead replays and combined ledger follow both workers.
Each writer has its own log in the root scratch directory.
