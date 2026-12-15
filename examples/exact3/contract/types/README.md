# Contract types in K

Experimental port at Exact3 fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f.
The [plan](PLAN.md) assigns the 62 source files and five Rust test
files. The [coverage table](coverage.csv) tracks behavior separately
from this interface. Line counts use the brief's convention, counting
the empty line after the final newline. The table totals 26,723 lines.
Only implemented rows backed by evidence count. Keep shipping Rust.

## Public API contract

Each row gives the K name reserved for the Rust item and the owner of
the result or mutation. The six public modules are namespaces for the
rows below. Root re-exports use the same K function. Public fields of
the records below keep their names in [shared.lsrk](shared.lsrk).
Enum tags follow Rust declaration order with payloads as documented
there, except URL refusal status reserves zero for admission. Scalar
IDs are local to a generation. A query returning a row borrows its
owner through the last use. Cloning a published descriptor keeps its
generation live. Default starts empty, structural equality compares
contents and Debug is diagnostic only. The driver owns release of the
check generation. The syntax owner keeps file and expansion alive.
See the plan for storage, rollback and release rules.

| Rust type, public fields or variants | K projection | Owner |
|---|---|---|
| Ty (Enum, Id, TaggedEnum, Number, String, Bool, Unit, Option, List, BoundedList, Record, Action, Unknown) | CtTy | check type and edge arenas |
| TypeError (id, message, span) | CtTypeError | diagnostic result |
| Shapes (routes, route_slot, route_components, route_param_kinds, route_query_kinds, route_tabs, map, tagged_enums, declared, fns, static_data, style_attr, strings, actions, shadows, depths, ambiguous, sounds, effects, refused) | CtShapes | declarations and observation tables |
| Ref (Slot, Derive, Resource, Mutation, Action, Prop, Param, Item, Index, Bound, Local) | CtRef | copied from binding |
| StatusRef (Resource, Mutation, Collection, Write) | CtStatusRef | copied index or span ID |
| Scope | CtScope | branch |
| ComponentTypes (name, props, slots, derives, resources, mutations, actions, sources) | CtComponentTypes | component pass then checked result |
| Checked (file, types, expanded) | CtChecked | check publication with syntax hold |
| Types (shapes, components) | CtTypes | checked result |
| holes::HoleInfo / HoleInfo (context, expected, in_scope, candidates) | CtHoleInfo | sink then hole map |
| routes::PathPart (Text, Segment, Query) | CtPathPart | route result with syntax hold |
| strings::Strings (base, tables) | CtStrings | string table publication |
| url::UrlSink (Href, ImageSrc, MediaSrc, SvgHref) | CtUrlSink | caller |
| url::UrlRefusal (ForbiddenScheme, DisallowedDataUrl, SchemeRelative, UndeclaredScheme, ControlCharacter) | CtUrlRefusal | result with copied text |
| MAX_REFUSALS | CT_MAX_REFUSALS (20) | constant |
| MAX_TYPE_DEPTH | CT_MAX_TYPE_DEPTH (64) | constant |
| HANDLERS | CT_HANDLERS | event roster |
| records::COMPILER_RECORDS | CT_COMPILER_RECORDS | records roster |
| placeholder::EMPTY | CT_EMPTY | literal |
| url::RASTER_DATA_IMAGE_PREFIXES | ct_raster_data_image_prefix | URL literals |
| url::RASTER_DATA_IMAGE_PATTERN | CT_RASTER_DATA_IMAGE_PATTERN | URL literal |

| Rust function or method | K counterpart | Owner |
|---|---|---|
| Ty::fmt | ct_ty_fmt | diagnostic text |
| TypeError::fmt | ct_type_error_fmt | diagnostic text |
| ComponentTypes::surface_arguments | ct_component_types_surface_arguments | component |
| HoleInfo::format_message | ct_hole_info_format_message | hole result |
| HoleInfo::from_message | ct_hole_info_from_message | hole result |
| Scope::component | ct_scope_component | branch |
| Scope::enter_action | ct_scope_enter_action | branch |
| Scope::in_action | ct_scope_in_action | branch |
| Scope::leave_action | ct_scope_leave_action | branch |
| Scope::lookup | ct_scope_lookup | branch |
| Scope::page_args | ct_scope_page_args | branch |
| Scope::page_next | ct_scope_page_next | branch |
| Scope::pop | ct_scope_pop | branch |
| Scope::push | ct_scope_push | branch |
| Scope::push_each | ct_scope_push_each | branch |
| Scope::push_each_of | ct_scope_push_each_of | branch |
| Scope::push_let | ct_scope_push_let | branch |
| Scope::push_none | ct_scope_push_none | branch |
| Scope::push_region | ct_scope_push_region | branch |
| Scope::push_some_of | ct_scope_push_some_of | branch |
| Scope::push_write_id | ct_scope_push_write_id | branch |
| Scope::region_depth | ct_scope_region_depth | branch |
| Scope::status_ref | ct_scope_status_ref | branch |
| Scope::suggest | ct_scope_suggest | branch |
| Scope::write_id | ct_scope_write_id | branch |
| Shapes::bounded | ct_shapes_bounded | shape store |
| Shapes::depth | ct_shapes_depth | shape store |
| Shapes::enum_record_fields | ct_shapes_enum_record_fields | shape store |
| Shapes::enum_variant_offset | ct_shapes_enum_variant_offset | shape store |
| Shapes::field | ct_shapes_field | shape store |
| Shapes::member | ct_shapes_member | shape store |
| Shapes::named_origin_add | ct_shapes_named_origin_add | shape store |
| Shapes::page_cursor | ct_shapes_page_cursor | shape store |
| Shapes::prints_id_to_string | ct_shapes_prints_id_to_string | shape store |
| Shapes::reads_length_field | ct_shapes_reads_length_field | shape store |
| Shapes::record_update_shape | ct_shapes_record_update_shape | shape store |
| Shapes::resolve | ct_shapes_resolve | shape store |
| Shapes::resolve_value | ct_shapes_resolve_value | shape store |
| Shapes::tracks_list_maxima | ct_shapes_tracks_list_maxima | shape store |
| Shapes::write_id_site | ct_shapes_write_id_site | shape store |
| Strings::base_table | ct_strings_base_table | string table |
| Ty::concatenated | ct_ty_concatenated | type store |
| Ty::contains_enum | ct_ty_contains_enum | type store |
| Ty::contains_list_maximum | ct_ty_contains_list_maximum | type store |
| Ty::flattened | ct_ty_flattened | type store |
| Ty::from_roster | ct_ty_from_roster | type store |
| Ty::is_complete | ct_ty_is_complete | type store |
| Ty::is_string | ct_ty_is_string | type store |
| Ty::list_maximum | ct_ty_list_maximum | type store |
| Ty::matches_roster | ct_ty_matches_roster | type store |
| Ty::unify | ct_ty_unify | type store |
| Types::component_scope | ct_types_component_scope | branch |
| activity_option_type | ct_activity_option_type | inference result |
| ascribe | ct_ascribe | inference result |
| check | ct_check | check result |
| check_all | ct_check_all | check result |
| check_all_expanded | ct_check_all_expanded | check result |
| check_all_for_verification | ct_check_all_for_verification | check result |
| check_all_with_holes | ct_check_all_with_holes | check result |
| check_declarations | ct_check_declarations | check result |
| collection_count_error | ct_collection_count_error | inference result |
| event_record | ct_event_record | event roster or output |
| handler_accepts | ct_handler_accepts | event roster or output |
| handler_arity | ct_handler_arity | event roster or output |
| handler_arity_message | ct_handler_arity_message | event roster or output |
| handler_parameters | ct_handler_parameters | event roster or output |
| handler_payload | ct_handler_payload | event roster or output |
| handler_signature | ct_handler_signature | event roster or output |
| infer | ct_infer | inference result |
| infer_recording_ternaries | ct_infer_recording_ternaries | inference result |
| is_handler | ct_is_handler | event roster or output |
| page_status | ct_page_status | inference result |
| placeholder::materialize | ct_placeholder_materialize | value result |
| placeholder::zero | ct_placeholder_zero | value result |
| records::base | ct_records_base | shape store |
| records::is_record_call | ct_records_is_record_call | shape store |
| routes::check_table | ct_routes_check_table | route result |
| routes::expand_path | ct_routes_expand_path | route result |
| routes::is_external_pages_call | ct_routes_is_external_pages_call | route result |
| routes::needs_routes | ct_routes_needs_routes | route result |
| routes::query_calls | ct_routes_query_calls | route result |
| routes::table | ct_routes_table | route result |
| strings::is_text_call | ct_strings_is_text_call | query |
| url::admit_url_scheme | ct_admit_url_scheme | caller output |
| url::allowed_schemes | ct_allowed_schemes | caller output |
| url::allowed_schemes_pattern | ct_allowed_schemes_pattern | caller output |
| url::normalize_http_origin / normalize_http_origin | ct_normalize_http_origin | caller output |
| url::runtime_safe_href_js | ct_runtime_safe_href_js | caller output |

## Running the experiment

From this directory source the lane's lane-env.sh and run `./check.sh`.
Use `./check.sh bench` for paired measurements. All build artifacts
belong in lane scratch. The adapter and Rust oracle are scaffolding
and earn no coverage.
The lead implementation has native scalar and slice entry points. Stage
shared.lsrk and vendor/base/text.lsrk as siblings of lead/url.lsrk.
A custom scheme array consists of concatenated UTF-8 plus exclusive
u32 ends, including empty entries. All URL functions return a u64 with
status high and committed byte count low. Status 0 means success.
For admission use the refusal tags in shared.lsrk. For origin status
1 carries diagnostic text. Status 6 rejects malformed input, 7 a
short loan. Neither changes the destination. The list writer joins
valid schemes with commas, which never occur inside a valid scheme.

The original Rust checker still owns type inference, scope management
and every file without a K evidence row. The scratch adapter for URL
keeps Rust public enum definitions and borrows generated K constants.
It packs and unpacks caller data and does no policy work. The URL
oracle has 192 Rust lines, its benchmark 82 and the adapter 99
including 17 for constant extraction. The harness has 217 Python,
11 shell and 11 Node lines plus 48 lines of K replay support.
