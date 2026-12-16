# Exports of the plan crate's K

Stable for other crates: the names, field order and field types below
do not change. A changed layout is published as a new record. Vendor
the files named (copy them unchanged into your crate directory) and
import from them; do not copy single declarations. Each file names the
files it imports, so vendor those too.

## What other crates asked for

From STEER (other leads' NEEDS.md), largest first.

| Needed by | Need | Lines | Vendor | Use | State |
|---|---|---:|---|---|---|
| contract/cli | Plan: leased tool, module, expression, resource and view rows; the updated plan after hatch, face and substitute writes | 11685 | shared/records.lsrk, shared/tables.lsrk, shared/plan.lsrk | `plan_open` lends every table from the encoded bytes; `plan_<t>_of(tables)` and `plan_<t>_read` read tools, modules, resources, views and the code ranges (`PlanCode`) of expression rows; `plan_edit_add_hatch`, `plan_edit_tool_face`, `plan_edit_module_substitute` and `plan_edit_add_view` update the caller's tables, cells and strings in place; `plan_str` reads a string; `plan_save` encodes the updated plan | published |
| contract/lower | Asm and Code: assemble and intern code in the active builder; code ID, string and type reservations, first refusal | 10377 | shared/records.lsrk, shared/rows.lsrk, shared/tables.lsrk, shared/builder.lsrk | `plan_asm_*` (each Asm method) append to a body; `plan_asm_finish` closes it; `plan_builder_code` interns it and returns its PlanCode; `plan_builder_str` and the type functions (`plan_builder_primitive`, `_record`, `_list`, `_option`, `_list_with_maximum`, `_string_enum`) return IDs; a refusal is PLAN_NONE, offset PLAN_NONE or false, and `plan_builder_save` returns finish's first refusal | published |
| contract/lower | Plan: admit and encode ordinary, paged and account plans; the refusal and the encoded byte range | 8090 | shared/builder.lsrk, or shared/plan.lsrk for an opened plan | `plan_builder_save` finishes the builder (Plan::validate) and appends the canonical bytes to dst: PLAN_OK or the first refusal, dst unchanged on refusal, so the range is dst.len before and after. `plan_admit` and `plan_save` do the same for an opened or edited plan. Paged and account plans are encoded through the CollectionPlan row's `plan_collection_save_paged` and `plan_collection_save_account` | published |
| contract/cli | Value: compound values across evaluation, cache and frame writes; aliases and equality | 5493 | shared/records.lsrk, shared/values.lsrk | A value store (slots and cells) the caller owns holds every compound value. `plan_value_retain` and `plan_value_release` are Rust's clone and drop of a holder, with strong counts, identity and pointer equality for aliases; `plan_value_eq` is Rust's equality; `plan_value_to_bytes` and `plan_value_from_bytes` give a cache form; Debug and JSON text match Rust. The evaluator that writes frames stays the caller's | published |
| contract/lower | BindingsRow: attach the ordered Plan cells to the active builder and return its admitted row range (lower stages with the vendored plan_bindings_append and plan_bindings_read) | 4473 | shared/records.lsrk, shared/rows.lsrk, shared/tables.lsrk, shared/builder.lsrk | `plan_builder_attach_bindings(edit tables, edit cells, edit capacity, staged, staged_cells, data, part) -> PlanRange` appends rows `part` of the staged bindings table in order and returns the range they occupy, or start PLAN_NONE with nothing attached; `plan_builder_node_attached` builds the node over that range, as PlanBuilder::node does. `plan_builder_bindings` (from an Arena[PlanBindingsRow]), `plan_builder_node` and `plan_builder_set_looks` remain | published |
| contract/cli | Code: typed bytecode rows and checked ranges for cached derives and dependency walks | 1842 | shared/records.lsrk, shared/tables.lsrk, shared/plan.lsrk | `plan_code_checked(code, span)` is Plan::code's range check (false where Rust panics); the body is then `code.tail(span.offset).take(span.len)`. `plan_code_cursor`, `plan_code_next` and `plan_code_failed` are bytecode::instructions as PlanInstruction rows (op 255 ends a body; after a malformed instruction its pc is DecodeError's). `plan_code_derives` projects the derives table once; over it `plan_code_read` is Plan::read_code (the derive an alias resolves to) and `plan_code_dependencies` is transitive_instructions into an Arena[PlanInstruction]. Derive rows and their PlanCode ranges are `plan_derives_of` and `plan_derives_read` | published |
| contract/types | Stdlib: the standard library signatures by name for checker resolution, and runner-owned sources | 1497 | shared/records.lsrk, shared/stdlib.lsrk | An entry is its wire index (Stdlib::ALL order, listed under shared/stdlib.lsrk). `plan_stdlib_from_name` is Stdlib::from_name (PLAN_NONE for None); `plan_stdlib_name`, `_param_count`, `_param`, `_result`, `_locale`, `_call_arity`, `_call_min_arity`, `_default_count`, `_default` and `_omitted_defaults` are name, params, returns, localized, arity, min_arity, defaults and omitted; names and types are spans of the text `plan_stdlib_text` appends. `plan_source_runner_owned`, `plan_source_account` and `plan_source_host_owned` are runner_owned_source, is_account_source and host_owned_source | published |
| apple/tool | Plan: validated module package names and plan string rows for local selection | 1343 | shared/records.lsrk, shared/tables.lsrk, shared/plan.lsrk | Confirmed package iteration: `plan_open` validates (Plan::decode) and lends the tables; `let t=plan_modules_of(tables)`, then for i in 0..<t.rows `plan_modules_read(t:, cells:, data:, id: i)` is `plan.modules[i]`, whose package, extension, declared, request, sync and substitute are PlanStrIds; `plan_str(spans:, id: row.package.index)` is `plan.str(m.package)`, a span of data (lent) or of owned text after edits. Views are `plan_views_of` and `plan_views_read`. `plan_packages_by_extension` is Plan::package_extensions and `plan_view_by_tag` Plan::view_named. These are the same production functions as the vendor/plan provider, made public | published |
| contract/lower | CollectionPlan: check the ordinary, paged or account declaration and return the first refusal or encoded table after the account callback | 781 | shared/records.lsrk, shared/plan.lsrk | Over an opened or edited plan (plan_open's stores) and one declaration that lends from the caller's text: `plan_collection_save` is CollectionPlan::from_plan, `plan_collection_save_paged` from_plan_paged and `plan_collection_save_account` from_plan_account (keep_sealed is policy 0). Each returns PlanCollectionError (tag 0 accepted, 1 plan error, 2 named Refusal), appends the envelope to dst and sets the opened PlanCollectionPlan; dst and opened are unchanged on refusal. `plan_collection_origin_order` is encode_origin_order and `plan_collection_display` the error's Display | published |
| web | typed plan rows: NodesRow, RegionsRow, ArmsRow, BindingsRow, HandlersRow, ActionsRow, DerivesRow with their Range and Code fields, and the string table | 0 | shared/records.lsrk, shared/tables.lsrk, shared/plan.lsrk | Each row is a fixed-width `pub record` (PlanNodesRow … PlanDerivesRow) in records.lsrk. `plan_open` lends every table from the encoded bytes; `plan_<t>_of(tables)` and `plan_<t>_read(t, cells, data, id)` read one typed row; `plan_str(spans, id)` reads the string table; bytecode::instructions is the Code row's `plan_code_*`, PlanBuilder is shared/builder.lsrk and Plan::is_component_region is `plan_region_is_component(tables, cells, data, region)`. Rows are read one at a time: K lends no Slice of an Arena of records (BLOCKERS.md, Arena[u32] entry) | published |
| web | Value and its canonical encoding | 0 | shared/records.lsrk, shared/values.lsrk | PlanValue in a caller-owned store (slots and cells), as in contract/cli's Value row. Canonical encoding: `plan_value_encode` is Value::encode (a tag byte then the payload, appended to dst) and `plan_value_to_bytes` is to_bytes; `plan_value_decode(…, edit r, data)` is Value::decode at the reader, and `plan_value_from_bytes` is from_bytes (exactly one value, trailing bytes refused). `plan_value_eq(slots, cells, a, b)` is `PartialEq for Value` (text by bytes, numbers by `==`), so an evaluator in K returns bytes every consumer reads alike | published |

### Other NEEDS.md rows naming exact-plan

These rows are not in STEER. They come from origin/port/exact3 at
9103dc16d5. Each maps onto modules already published, with the same
names and layouts as above. Only LaunchSet is not published under
shared/.

| Needed by | Need | Lines | Served by |
|---|---|---:|---|
| host/tui-stub | Plan, TypesId, TypeKind, source and field rows | 6,595 | `plan_open`; `plan_types_read` (PlanTypesRow.kind is PlanTypeKind), `plan_fields_read`, `plan_sources_read`, `plan_str` |
| semantics/difftest | Plan, SlotsId, TypesId, Value | 6,344 | `plan_open`; tables.lsrk rows by ID; values.lsrk construct, read, compare and encode |
| semantics/difftest | PlanBuilder, Opcode | 1,299 | builder.lsrk (`plan_builder_*`, `plan_asm_*`); an encoded operation is `plan_code_next`'s op byte |
| android/hybrid | Plan and LaunchSet | 5,884 | Plan: `plan_open`, `plan_admit` and tables.lsrk. LaunchSet: not published under shared/; its K is the launch group's (launch/terms.lsrk and others, complete) |
| engine/core-plan | Plan, Value, SlotsId | 5,484 | `plan_open`; `plan_slots_read`; values.lsrk `plan_value_retain`, `plan_value_release` and the constructors |
| apple | Plan, SlotsId, Value | 3,080 | `plan_slots_read`, `plan_types_read`; values.lsrk owned values and `plan_value_decode` |
| apple | Plan, ModulesRow, Value | 1,548 | `plan_modules_read` and `plan_str` (as for apple/tool); values.lsrk |
| cli | Plan loans for node types and parents, regions, arms, locale names and handler identities | 1,999 | `plan_nodes_read` (node_type, parent), `plan_regions_read`, `plan_arms_read`, `plan_locales_read` (name), `plan_handlers_read` |
| session | Plan, Code, ComponentUsesId, Instruction | 1,959 | `plan_component_uses_read`; `plan_code_checked`, `plan_code_cursor` and `plan_code_next` (PlanInstruction) |
| engine/core-engine | Value, Code; Plan.binding, Plan.str | style_snapshot 1,841; border and stacking 681 | values.lsrk; the plan_code_* walk; `plan_bindings_read`, `plan_str` |

Tables are lent, not copied. A Rust caller that needs `&mut Vec` rows
is still blocked by the interface (BLOCKERS.md, "The Rust interface
lends Vecs").

## shared/records.lsrk

<!-- records: generated by shared/publish.py -->
| Record | Fields |
|---|---|
| PlanBytes | offset: u32, len: u32 |
| PlanTable | first: u32, rows: u32, width: u32, lent: bool, source: PlanBytes, wire_size: u32 |
| PlanRowsIter | front: u32, back: u32 |
| PlanStrId | index: u32 |
| PlanRange | start: u32, len: u32 |
| PlanCode | offset: u32, len: u32 |
| PlanActionsRow | name: PlanStrId, params: PlanRange, writes: PlanRange, body: PlanCode |
| PlanActivatePolicy | wire: u8 |
| PlanActivitySlotsRow | name: PlanStrId, root: u32 |
| PlanArgsRow | expr: PlanCode |
| PlanArmsRow | region: u32 |
| PlanAxesRow | name: PlanStrId, values: PlanStrId |
| PlanBindingKind | wire: u8 |
| PlanBindingsRow | kind: PlanBindingKind, id: u32, expr: PlanCode, written: bool |
| PlanComponentDefFramesRow | def: u32, slots: PlanRange, action_props: PlanRange |
| PlanComponentDefsRow | name: PlanStrId, arm: u32, props: PlanRange |
| PlanComponentSlotsRow | def: u32, parent: u32, arm: u32, order: u32 |
| PlanComponentUseActionsRow | target: u32, curried: PlanRange |
| PlanComponentUseFramesRow | use_id: u32, action_args: PlanRange, slot_arm: u32 |
| PlanComponentUsesRow | def: u32, parent: u32, arm: u32, order: u32, args: PlanRange |
| PlanDerivesRow | name: PlanStrId, ty: u32, body: PlanCode, owner: u32, unsettled: bool |
| PlanEventKind | wire: u8 |
| PlanFacesRow | source: PlanStrId, weight: u32, weight_max: u32, stretch_min: u32, stretch_max: u32, italic: bool |
| PlanFamiliesRow | name: PlanStrId, faces: PlanRange |
| PlanFetchPartsRow | name: PlanStrId, value: PlanStrId |
| PlanFetchesRow | source: u32, method: PlanStrId, url: PlanStrId, origin: PlanStrId, params: PlanRange, headers: PlanRange, body: PlanStrId, document: PlanStrId, pointer: PlanStrId |
| PlanFieldsRow | name: PlanStrId, ty: u32 |
| PlanHandlersRow | event: PlanEventKind, action: u32, args: PlanRange |
| PlanHatchesRow | word: PlanStrId, platforms: u32 |
| PlanIconPathId | index: u32 |
| PlanIconsRow | name: PlanStrId, sf: PlanStrId, view_box: PlanStrId, path: PlanIconPathId, svg: PlanStrId |
| PlanKeyframesRow | name: PlanStrId, css: PlanStrId |
| PlanListMaximaRow | maximum: u32 |
| PlanLocalesRow | name: PlanStrId, rtl: bool, format: PlanStrId, texts: PlanRange |
| PlanLooksRow | node: u32, state: u8, bindings: PlanRange |
| PlanModuleEventsRow | extension: PlanStrId, package: PlanStrId, declared: PlanStrId, action: u32, raised: PlanStrId, hold: u32, budget: u32 |
| PlanModulesRow | source: u32, extension: PlanStrId, package: PlanStrId, declared: PlanStrId, send: bool, live: bool, request: PlanStrId, sync: PlanStrId, substitute: PlanStrId |
| PlanMutationMode | wire: u8 |
| PlanMutationRefreshesRow | resource: u32 |
| PlanMutationsRow | name: PlanStrId, slot: u32, ty: u32, refreshes: PlanRange, then: u32, mode: PlanMutationMode |
| PlanNodesRow | node_type: u8, parent: u32, arm: u32, order: u32, bindings: PlanRange, handlers: PlanRange, surface: u32 |
| PlanPaintPolicy | wire: u8 |
| PlanParamsRow | name: PlanStrId, ty: u32 |
| PlanProfilesRow | name: PlanStrId, src: PlanStrId, intent: PlanStrId |
| PlanQueryParamsRow | name: PlanStrId |
| PlanRedirectsRow | from_pattern: PlanStrId, to_route: u32, param_map: PlanStrId, status: u32 |
| PlanRegionKind | wire: u8 |
| PlanRegionsRow | kind: PlanRegionKind, parent: u32, arm: u32, order: u32, subject: PlanCode, key: PlanCode, arms: PlanRange |
| PlanRenderPolicy | wire: u8 |
| PlanResourcePagesRow | resource: u32, cursor_ty: u32, query_key_expr: PlanCode, next_expr: PlanCode, max_pages: u32 |
| PlanResourcesRow | name: PlanStrId, source: PlanStrId, args: PlanRange, context: u32, ty: u32, initial: PlanBytes, initial_args: PlanBytes, reader: bool, placeholder: u32, placeholder_value: PlanBytes, each: PlanRange, transient: bool, keep: bool, gate: PlanRange |
| PlanRouteGuardsRow | route: u32, predicate: PlanCode, redirect_to: u32, slot_name: PlanStrId, resources: PlanStrId, pending_component: PlanStrId, hold_slot: u32 |
| PlanRouteInspectorsRow | route: u32 |
| PlanRouteParamKind | wire: u8 |
| PlanRouteParamsRow | route: u32, name: PlanStrId, is_query: bool, kind: PlanRouteParamKind, identity: bool, required: bool, default_value: PlanStrId, enum_values: PlanStrId |
| PlanRoutePresentation | wire: u8 |
| PlanRouteSplitsRow | route: u32, width: u32, min_width: u32, min_pane: u32, max_pane: u32 |
| PlanRouteWindowsRow | route: u32, policy: u32 |
| PlanRoutesRow | name: PlanStrId, pattern: PlanStrId, parent: u32, tab: bool, notfound: bool, render: PlanRenderPolicy, activate: PlanActivatePolicy, paint: PlanPaintPolicy, pages: PlanStrId, pages_args: PlanBytes, presentation: PlanRoutePresentation, detents: PlanStrId |
| PlanSequencesRow | name: PlanStrId, gated: bool, gate: PlanCode, keyed: bool, key: PlanCode, tracks: PlanCode, bpm: PlanCode, from: PlanCode, count_in: PlanCode, clock: PlanCode, clock_out: PlanCode, ended: u32 |
| PlanSlotsRow | name: PlanStrId, ty: u32, init: PlanCode, owner: u32, late: bool, persist: bool |
| PlanSoundsRow | src: PlanStrId, frames: u32, rate: u32, channels: u8, digest: PlanStrId |
| PlanSourceParamsRow | ty: u32 |
| PlanSourcesRow | name: PlanStrId, params: PlanRange, ty: u32 |
| PlanStackMemberKind | wire: u8 |
| PlanStackMembersRow | kind: PlanStackMemberKind, family: u32 |
| PlanStacksRow | members: PlanRange |
| PlanSurfaceArgsMode | wire: u8 |
| PlanSurfaceArgsRow | name: PlanStrId, expr: PlanCode |
| PlanSurfacesRow | mode: PlanSurfaceArgsMode, name: PlanStrId, args: PlanRange |
| PlanTextsRow | key: PlanStrId, text: PlanStrId |
| PlanThemeRow | name: PlanStrId, role: PlanStrId, value: PlanStrId, kind: u8, slices: PlanRange |
| PlanThemeSlicesRow | value: PlanStrId |
| PlanTimersRow | change: bool, wait: u8, max_ms: u32, tolerance_ms: u32, interval_ms: u32, action: u32, once: bool, frame: bool, name: PlanStrId, gated: bool, gate: PlanCode, keyed: bool, key: PlanCode |
| PlanToolsRow | name: PlanStrId, consequence: PlanStrId, additive: bool, idempotent: bool, closed: bool, description: PlanStrId, action: u32, returns: u32, fails: u32, available: u32, face: PlanStrId |
| PlanTypeKind | wire: u8 |
| PlanTypesRow | kind: PlanTypeKind, elem: u32, fields: PlanRange, name: PlanStrId |
| PlanViewsRow | tag: PlanStrId, extension: PlanStrId, package: PlanStrId, displayed: bool, binds: PlanStrId, agent: PlanStrId |
| PlanWritesRow | slot: u32 |
| PlanAccountPartition | policy: u8 |
| PlanArg | kind: u8, bits: u64 |
| PlanAsm | labels: u32, patches: u32, finished: bool |
| PlanCodeError | tag: u32, pc: u32, name: u32, value: u32 |
| PlanText | offset: u32, len: u32, lent: bool |
| PlanError | tag: u32, table: u32, row: u32, field: u32, x: u64, y: u64, code: PlanCodeError |
| PlanRefusal | reason: u32, source: PlanText, error: PlanError |
| PlanCollectionError | tag: u32, name: PlanText, refusal: PlanRefusal |
| PlanWriteSites | rows: PlanRange, work: u32 |
| PlanDeclaration | name: PlanText, shape: u32, key: u32, authority: u8, order: PlanBytes, region: u32, pitch: u64, pending: u32, current: u32, failure: u32, sites: PlanWriteSites, entities: PlanRange, served: u32 |
| PlanCollectionPlan | declaration: PlanDeclaration, account: u32, projected: u32, descending: bool, paging: u32, classification: u32 |
| PlanHeader | kernel_schema_digest: u64, compiler_identity: u64, app_id: PlanText, router: u32, locale: u32, format: u32, snapshot_entry: PlanText, surface: PlanText, snapshot_refresh: u32 |
| PlanInstruction | pc: u32, op: u8, arg0: u64, arg1: u64, arg2: u64, number: u64 |
| PlanMask | low: u64, high: u64 |
| PlanPaging | next_kind: u8, cursor_pointer: PlanText, query_param: PlanText, max_pages: u32 |
| PlanReader | pos: u32, sticky: bool, error: PlanError |
| PlanServedPart | source: u32, second_key: u32, field_pointers: PlanRange |
| PlanSession | last: u32 |
| PlanStrings | id: u32, epoch: u32, pooled: u32, count: u32 |
| PlanValue | payload: u64, meta: u64 |
| PlanWriteSite | action: u32, statement_offset: u32, operation: u8, argument: PlanCode, result: u32, pending: u32 |
| PlanBuilder | types_indexed: u32, delayed: u32, finished: bool |
| PlanFace | source: PlanText, weight: u32, weight_max: u32, stretch_min: u32, stretch_max: u32, italic: bool |
| PlanLabel | index: u32 |
| PlanStdlibDefault | is_text: bool, bits: u64, text: PlanText |
| PlanProgress | done: u32, remaining: u64, published: u32, error_tag: u32 |
| PlanDecodeError | pc: u32 |
| PlanPageProjection | resource: u32, field: u32, item: u32, pc: u32 |
| PlanOperand | kind: u8, name: u32 |
| PlanStr | slot: u32, generation: u32 |
| PlanHeapStr | text: PlanStr |
| PlanInlineStr | payload: u64, meta: u64 |
| PlanItems | slot: u32, generation: u32 |
| PlanPage | bits: u32 |
| PlanResourceSource | kind: u32, host_owned: bool |
| PlanAccountFrameWork | encodes: u64, blocks: u64, site_visits: u64, frame_site_visits: u64, payload_bytes: u64, bytes: u64 |
| PlanUnits | code: PlanRowsIter, sites: PlanRowsIter |
| PlanLaunch | kind: u32, literal: PlanValue, param: u32, query: PlanText, children: PlanRange |
| PlanLaunchBody | kind: u32, document: PlanText |
| PlanLaunchRow | resource: PlanText, source: PlanText, method: PlanText, url: PlanText, origin: PlanText, headers: PlanRange, body: PlanLaunchBody, gate: u32, args: PlanRange |
| PlanReads | resources: u32, instructions: u32, nodes: u32, sources: u32, headers: u32, tokens: u32, rows: u32, text: u32 |
| PlanLaunchSet | rows: PlanRange, refused: PlanRange, visits: PlanReads |
| PlanIndex | sources: PlanRange, tokens: PlanRange |
| PlanMatchKey | kind: u32, exact: PlanText, plural: u32 |
| PlanCompiledVariant | key: PlanMatchKey, pattern: PlanText |
| PlanCompiledMessage | is_match: bool, text_or_selector: PlanText, numeric_plural: bool, variants: PlanRange |
| PlanCatalogIssue | kind: u32, locale: PlanText, key: PlanText, error: PlanText, expected: PlanRange, found: PlanRange |
| PlanUndeclared | by_name: bool, surface: PlanText, argument: PlanText, passed: u32 |
| PlanLookup | index: PlanIndex, indexed: bool |
| PlanSelectCollection | checked: bool, generation: u32 |
| PlanStdlib | wire: u8 |
| PlanOpcode | wire: u8 |
| PlanCodePatch | at: u32, label: u32 |
| PlanCodecView | header: PlanHeader, code: PlanBytes, bytes: PlanBytes |
| PlanValuesBudget | nodes: u64, text: u64, exhausted: bool, strings: u32, objects: u32 |
| PlanValuesSlot | first: u32, capacity: u32, len: u32, kind: u32, generation: u32, next: u32, refs: u64 |
<!-- end records -->

## shared/rows.lsrk

All return false or PLAN_NONE (4294967295) on a refused input; none has
a precondition.

| Function | Result |
|---|---|
| plan_rows_new(layout: Slice[u8]) -> PlanTable | an empty owned table; wire_size 0 for an invalid layout |
| plan_rows_lent(edit t: PlanTable, data: Slice[u8], span: PlanBytes, layout: Slice[u8]) -> bool | t lends whole rows of data[span] |
| plan_rows_fits(t: PlanTable, cells: Arena[u64], data, layout: Slice[u8]) -> bool | the descriptor is consistent with its storage |
| plan_rows_get(t: PlanTable, cells: Arena[u64], data, layout: Slice[u8], id: u32, edit row: Slice[u64]) -> bool | row id's fields, one u64 each |
| plan_rows_iter(t: PlanTable) -> PlanRowsIter | a cursor over every row |
| plan_rows_next(edit it: PlanRowsIter) -> u32 | the next row id from the front, or PLAN_NONE |
| plan_rows_next_back(edit it: PlanRowsIter) -> u32 | the next row id from the back, or PLAN_NONE |
| plan_rows_copy(edit t: PlanTable, edit cells: Arena[u64], data, layout: Slice[u8], limit: u32) -> bool | t's rows copied to the end of cells; t then owns them |
| plan_rows_materialize(edit t: PlanTable, edit cells: Arena[u64], data, layout: Slice[u8], limit: u32) -> bool | a lent t copied into cells; an owned t checked |
| plan_rows_replace(edit t: PlanTable, edit cells: Arena[u64], data, layout: Slice[u8], id: u32, row: Slice[u64], limit: u32) -> bool | row id set, after materializing |
| plan_rows_append(edit t: PlanTable, edit cells: Arena[u64], data, layout: Slice[u8], row: Slice[u64], limit: u32) -> bool | a row added at the end, relocating t if it is not the arena's tail |
| plan_rows_equal(a, b: PlanTable, cells: Arena[u64], data, layout: Slice[u8]) -> bool | same rows, field by field |
| plan_schema_wire_row(data, layout: Slice[u8], index: u32, edit row: Slice[u64]) -> bool | one wire row of data decoded |

## shared/tables.lsrk

For each table t of format.json (60, named as in PLAN_TABLE_<T>), with
row record Plan<T>Row:

| Function | Result |
|---|---|
| plan_<t>_new() -> PlanTable | an empty owned table with t's layout |
| plan_<t>_lent(edit t: PlanTable, data: Slice[u8], span: PlanBytes) -> bool | t lends whole rows of data[span] |
| plan_<t>_of(tables: Arena[PlanTable]) -> PlanTable | table t of an opened plan (plan.lsrk), or an empty table if absent |
| plan_<t>_read(t: PlanTable, cells: Arena[u64], data: Slice[u8], id: u32) -> Plan<T>Row | row id, or a zeroed row if id is absent |
| plan_<t>_append(edit t: PlanTable, edit cells: Arena[u64], data: Slice[u8], value: Plan<T>Row, limit: u32) -> bool | value added at the end |
| plan_<t>_replace(edit t: PlanTable, edit cells: Arena[u64], data: Slice[u8], id: u32, value: Plan<T>Row, limit: u32) -> bool | row id set to value |


## shared/plan.lsrk

One plan held in K: opened from encoded bytes, read and edited through
tables.lsrk, validated and encoded again. It imports records.lsrk.
Production K (codec, semantics, schema, collection, code) generated into one file by
publish.py; only the functions below are public.

| Function | Result |
|---|---|
| plan_open(data: Slice[u8], mode: u32, entry: Slice[u8], edit view: PlanCodecView, edit spans: Arena[PlanText], edit tables: Arena[PlanTable], edit cells: Arena[u64], edit scratch: Slice[u32]) -> PlanError | Plan::decode (mode 0), decode_terminal (1) or decode_snapshot (2, entry names the snapshot entry); tag PLAN_OK (0) or the first refusal. Tables and spans lend from data. A PLAN_CAPACITY refusal whose x exceeds y asks for x scratch words |
| plan_pool(spans: Arena[PlanText]) -> PlanStrings | the string pool the edits extend |
| plan_str(spans: Arena[PlanText], id: u32) -> PlanText | Plan::str: a lent span indexes data, another the owned arena; an absent id is empty |
| plan_edit_add_hatch(edit tables, edit cells, edit pool, edit spans, edit owned: Arena[u8], data, word: Slice[u8], platforms: u32) -> bool | Plan::add_hatch; refuses platforms above 65535 |
| plan_edit_add_view(…, tag, extension, package: Slice[u8], displayed: bool, binds: Slice[u8], ends: Slice[u32], agent: Slice[u8], edit scratch: Slice[u8]) -> bool | Plan::add_view; binds back to back with cumulative ends |
| plan_edit_module_substitute(…, i: u64, json: Slice[u8]) -> bool | Plan::set_module_substitute; refuses an absent row (Rust panics) |
| plan_edit_tool_face(…, i: u64, json: Slice[u8]) -> bool | Plan::set_tool_face; refuses an absent row (Rust panics) |
| plan_admit(header: PlanHeader, tables, cells, spans, owned, data, bytes, code: Slice[u8], edit scratch: Slice[u32]) -> PlanError | Plan::validate of the opened or edited plan |
| plan_save(header: PlanHeader, tables, cells, spans, owned, data, bytes, code: Slice[u8], edit dst: Arena[u8]) -> bool | Plan::encode appended to dst; a refusal leaves dst unchanged |
| plan_collection_save(header: PlanHeader, tables, cells, spans, owned, data, bytes, code, source: Slice[u8], d: PlanDeclaration, sites: Arena[PlanWriteSite], edit work: Arena[u64], parts: Arena[PlanServedPart], texts: Arena[PlanText], edit body: Slice[u8], edit scratch: Slice[u32], edit map: Slice[u64], edit dst: Arena[u8], edit opened: PlanCollectionPlan) -> PlanCollectionError | CollectionPlan::from_plan: the envelope appended to dst and opened set, or tag 1 (refusal.error, a plan error) or 2 (refusal.reason, one-based Refusal order: 1 Count … 24 Source); dst and opened unchanged on refusal. body, scratch and map are workspace: tag 1 with PLAN_CAPACITY and table 0, 1 or 2 asks for x body bytes, scratch words or map words (y supplied) |
| plan_collection_save_paged(…, texts: Arena[PlanText], paging: PlanPaging, paging_text: Slice[u8], edit body, edit scratch, edit map, edit dst: Arena[u8], edit pagings: Arena[PlanPaging], edit opened: PlanCollectionPlan) -> PlanCollectionError | CollectionPlan::from_plan_paged: as plan_collection_save, then the paging checked (Refusal 24, Source) and the paged envelope appended; paging's cursor pointer and query name are spans of paging_text, next_kind 0 is Link headers and 1 a body cursor. On success paging is appended to pagings and opened.paging indexes it |
| plan_collection_save_account(…, texts: Arena[PlanText], partition: PlanAccountPartition, edit body, edit scratch, edit map, edit dst: Arena[u8], edit opened: PlanCollectionPlan) -> PlanCollectionError | CollectionPlan::from_plan_account: as plan_collection_save, then the partition (policy 0, keep_sealed) checked against the plan's `exactAccount` resource and the account envelope appended; opened.account is the policy. An AccountFetch refusal's source is a span of the plan's text, which plan_collection_display reads as resource |
| plan_collection_origin_order(key, field: u32, descending: bool, edit dst: Arena[u8]) -> bool | encode_origin_order appended to dst |
| plan_collection_display(e: PlanCollectionError, source, resource, a, b, c: Slice[u8], edit dst: Arena[u8]) -> bool | Error's Display appended to dst; a plan error's table, field and code labels are a, b and c; false (dst unchanged) for tag 0 |
| plan_packages_by_extension(tables, cells, spans, owned: Arena[u8], data: Slice[u8], edit dst: Arena[u64]) -> bool | Plan::package_extensions: per extension text, in order, extension \| package<<32 string IDs, the last of the modules, views and module events rows winning; false when dst is not empty (dst unchanged) or cannot grow |
| plan_view_by_tag(tables, cells, spans, owned: Arena[u8], data, tag: Slice[u8]) -> u32 | Plan::view_named: the first views row whose tag is tag, or PLAN_NONE |
| plan_region_is_component(tables, cells, data: Slice[u8], region: u32) -> bool | Plan::is_component_region: a component definition's region or a use frame's slot region |
| plan_code_checked(code: Slice[u8], span: PlanCode) -> bool | Plan::code's range check over the code pool; false where Rust panics |
| plan_code_cursor() -> PlanReader | a cursor at a body's start: pos 0, not sticky, error PLAN_OK naming no table, row or field (PLAN_NONE) |
| plan_code_next(edit r: PlanReader, body: Slice[u8]) -> PlanInstruction | bytecode::instructions' next item; op 255 when done, and after a malformed instruction (plan_code_failed true) the answer's pc is DecodeError's pc |
| plan_code_failed(r: PlanReader) -> bool | the walk met a DecodeError |
| plan_code_derives(tables, cells: Arena[u64], data: Slice[u8], edit rows: Slice[u32]) -> u32 | five words per derive (body offset, len, owner, unsettled, type); returns the words needed and writes them only when rows holds them all; PLAN_NONE for an invalid derives table |
| plan_code_read(rows: Slice[u32], code, body: Slice[u8]) -> u32 | Plan::read_code: the derive whose body to read instead of an alias body, PLAN_NONE for no alias, 4294967294 for a derive body outside code |
| plan_code_dependencies(rows: Slice[u32], code, body: Slice[u8], edit result: Arena[PlanInstruction]) -> u32 | bytecode::transitive_instructions appended in Rust's order, a DecodeError as an op 255 entry at its pc; PLAN_OK, or PLAN_INVALID or PLAN_CAPACITY with result unchanged |

A declaration lends from the caller's `source` text: its name, order
bytes and every entity and field-pointer text are spans of it.
`d.sites.rows` selects rows of `sites`, `d.entities` and a served
part's `field_pointers` select rows of `texts`, `d.served` indexes
`parts` (PLAN_NONE for an origin collection), and `d.sites.work` is
PLAN_NONE unless the caller counts site work in `work`. Copy the
PLAN_REFUSE_* reason numbers from collection/declaration.lsrk.

The code entry points take code, the plan's code pool, and rows,
plan_code_derives' projection (`rows.take(answer)`), and lend nothing:
read_code's answer names a derive, whose body is
`code.tail(rows[5*d]).take(rows[5*d+1])`. plan_code_dependencies keeps
Rust's order and its once-per-derive scan.

An edit interns its strings before it appends or replaces a row, so a
refused edit may still have added a string (as Rust's would). bytes and
code are the pools named by view (`data.tail(view.code.offset).take(view.code.len)`).


## shared/builder.lsrk

PlanBuilder and Asm held in K. It imports records.lsrk. Production K
(builder, code, values, codec, semantics, schema) generated into one
file by publish.py from builder_api.lsrk.in.

Each Rust method `PlanBuilder::m` is `plan_builder_m` and each
`Asm::m` is `plan_asm_m`, with the signatures listed in builder/README.md
and the builder's K sources: 92 builder and 41 Asm functions, 149 public
functions in all. A caller
owns every store as a sibling arena. Also public:

| Function | Result |
|---|---|
| plan_builder_empty() -> PlanBuilder | the state plan_builder_new starts from |
| plan_builder_pair(first, second: u32) -> u64 | a font_stack member (kind, family) |
| plan_builder_bindings(edit tables, edit cells, edit capacity, items: Arena[PlanBindingsRow], part: PlanRange) -> PlanRange | items[part] appended to bindings in order; the admitted range, or start PLAN_NONE |
| plan_builder_attach_bindings(edit tables, edit cells, edit capacity, staged: PlanTable, staged_cells: Arena[u64], data: Slice[u8], part: PlanRange) -> PlanRange | rows `part` of a bindings table the caller staged with tables.lsrk (`plan_bindings_new`, `plan_bindings_append`) appended to the builder's bindings in order; the admitted range, or start PLAN_NONE with nothing attached for an invalid table or part |
| plan_builder_node_attached(edit tables, edit cells, edit capacity, node_type: u8, parent, arm, order: u32, bindings: PlanRange, events: Arena[PlanHandlersRow], exprs: Arena[PlanCode], surface: u32) -> u32 | PlanBuilder::node over an attached range: after plan_builder_attach_bindings it equals node(…, &bindings, …); PLAN_NONE for a range outside the builder's bindings |
| plan_strings_new(edit session: PlanSession) -> PlanStrings | the string pool of a new construction |
| plan_codec_empty_header() -> PlanHeader | the header plan_builder_new fills |
| plan_value_unit, _bool, _number, _str, _some, _list, _record | Value constructors for constant, data and resource values |
| plan_encode(header, tables, cells, data, spans, text, bytes, code, edit dst) -> bool | Plan::encode of a candidate lent by plan_builder_plan |
| plan_builder_save(edit b, edit tables, edit cells, edit capacity, edit pool, edit spans, edit text, edit index, edit pending, edit targets, edit saved, header, labels, bytes, code, edit scratch: Slice[u32], edit dst) -> PlanError | PlanBuilder::finish then Plan::encode: PLAN_OK or the first refusal; dst gains the plan's bytes only on PLAN_OK, so the encoded range is dst.len before and after. A short scratch gives PLAN_CAPACITY with x the words needed and leaves the builder unfinished |

Asm and Code: `plan_asm_*` append to a body arena; `plan_asm_finish`
adds Return and resolves jumps; `plan_builder_code(edit code, edit
bodies, edit links, body)` interns it and returns its PlanCode (an equal
body shares its offset). `plan_builder_str` returns a string ID and the
type functions a type ID. Each returns PLAN_NONE, a PlanCode with offset
PLAN_NONE, or false when it refuses.

BindingsRow: `plan_builder_node(…, items: Arena[PlanBindingsRow], …)`
appends a node's bindings in order and `plan_builder_set_looks` a look's;
the node row's `bindings` is the admitted PlanRange
(`plan_nodes_read(plan_nodes_of(tables), cells, data, id).bindings`).
A caller that stages bindings in its own table (contract/lower's
shared/bindings.lsrk) attaches them with `plan_builder_attach_bindings`
and builds the node with `plan_builder_node_attached`.


## shared/values.lsrk

Rust's Value, Str and Items held in a K value store. It imports
records.lsrk. 53 public functions, under their production names
(values/README.md maps each to Rust):

| Group | Functions |
|---|---|
| construct | plan_value_unit, _none, _number(bits), _bool, _str, _str_shared_for_tests, _some, _list, _record, plan_items_from, plan_str_new, plan_value_from_shared, plan_value_to_shared_str |
| read | plan_value_tag (0 number, 1 bool, 2 heap text, 3 inline text, 4 unit, 5 option, 6 list, 7 record; 8 and above refused), _text, _text_len, _is_str, _as_number, _as_bool, _as_str |
| hold | plan_value_retain, plan_value_release, plan_value_str_strong_count, _same_str, _str_identity, plan_str_strong_count, plan_str_ptr_eq, plan_str_addr, plan_items_strong_count, plan_items_ptr_eq, plan_items_addr, plan_items_as_slice, plan_items_iter |
| compare | plan_value_eq, plan_items_eq, plan_str_eq, plan_str_cmp, plan_str_hash |
| text | plan_value_debug, plan_items_debug, plan_str_debug, plan_str_as_str, plan_str_push_to, plan_untyped_json, plan_quote_json, plan_push_json_number |
| bytes | plan_value_encode, plan_value_to_bytes, plan_value_decode, plan_value_from_bytes, plan_value_from_bytes_bounded, plan_reader_new, plan_values_budget |

Every value function takes the store as `slots: Arena[PlanValuesSlot]`
and `cells: Arena[PlanValue]` (edit where it allocates or changes holds).
A copied PlanValue is a loan; retain it before keeping a second holder.
Release the last holder to free its storage; a released value is dead
and later calls on it refuse.

See shared/README.md for the Rust each replaces and the import rules.

## shared/stdlib.lsrk

contract/types' Stdlib: the standard library signatures the checker
resolves by name, and the source classes. It imports records.lsrk.
publish.py generates its tables from schema/inputs/format.json.gz, the
stdlib list Rust's build.rs generates Stdlib from; K answers every
query from them. An entry is its wire index f:

0 performanceNow, 1 formatTime, 2 length, 3 isEmpty, 4 toString, 5 floor, 6 max, 7 min, 8 open, 9 push, 10 replace, 11 back, 12 select, 13 go, 14 reset, 15 stack, 16 top, 17 depth, 18 params, 19 searchParam, 20 encodeURIComponent, 21 encodeRouteSegment, 22 includes, 23 trim, 24 first, 25 t, 26 map, 27 filter, 28 join, 29 formatDate, 30 formatNumber, 31 frame, 32 measure, 33 at, 34 startsWith, 35 endsWith, 36 slice, 37 replaceAll, 38 toLowerCase, 39 concat, 40 indexOf, 41 split, 42 elementFromPoint, 43 elementsFromPoint, 44 querySelectorAll, 45 parseNumber, 46 ceil, 47 round, 48 calendarDiff, 49 toFixed, 50 formatDecimal, 51 formatDay, 52 sin, 53 cos, 54 sum, 55 sortBy, 56 toUpperCase, 57 range, 58 flat, 59 rangeFrame, 60 sharedFiles, 61 fragment, 62 escapeHtml.

Spans (PlanBytes) index the text `plan_stdlib_text` appends: with start
the arena's length before the call, a span s reads
`text.as_slice().tail(start+s.offset).take(s.len)`. An absent f answers
PLAN_NONE, a span or text at offset PLAN_NONE, or false.

| Function | Result |
|---|---|
| plan_stdlib_count() -> u32 | Stdlib::ALL.len() (63) |
| plan_stdlib_text(edit dst: Arena[u8]) -> bool | appends the names and spelled types; false leaves dst as it was |
| plan_stdlib_from_name(name: Slice[u8]) -> u32 | Stdlib::from_name, PLAN_NONE for None |
| plan_stdlib_name(f: u32) -> PlanBytes | name() |
| plan_stdlib_param_count(f: u32) -> u32 | params().len() |
| plan_stdlib_param(f, i: u32) -> PlanBytes | params()[i], the type as the table spells it |
| plan_stdlib_result(f: u32) -> PlanBytes | returns() |
| plan_stdlib_locale(f: u32) -> bool | localized() |
| plan_stdlib_call_arity(f: u32) -> u32 | arity(): params, plus the locale of a localized entry |
| plan_stdlib_call_min_arity(f: u32) -> u32 | min_arity() |
| plan_stdlib_default_count(f: u32) -> u32 | defaults().len() |
| plan_stdlib_default(f, i: u32) -> PlanStdlibDefault | defaults()[i]: Number(f64::MAX) is is_text false with bits 0x7fefffffffffffff, Str("") is is_text true with an empty text |
| plan_stdlib_omitted_defaults(f, given: u32) -> PlanRange | omitted(given) as a range of default indices |
| plan_source_runner_owned(name: Slice[u8]) -> bool | runner_owned_source |
| plan_source_account(name: Slice[u8]) -> bool | is_account_source (account_source) |
| plan_source_host_owned(name: Slice[u8]) -> bool | host_owned_source |
