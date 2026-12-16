# Static web ownership and parallel implementation

The lead owns this directory, the shared interface, embed and facts.
Each other writer owns only its named directory. Leave the existing motion
subcrate alone. [GROUPS.tsv](GROUPS.tsv) partitions the 342 files and
151,241 lines of exact-static-web, including the build script and Rust tests.
Use the pin from the brief. Source and integration tests stay verbatim.

## Shared types and build order

[types.lsrk](types.lsrk) is frozen. It is the only web definition of shared
records and sums. A sum is a tag in Rust declaration order from zero, with
its payload in a named row or a checked owner table. Use u8 flags (0 or 1),
u32 indexes and lengths, u64 byte totals and raw IEEE bits. A u32 naming a
string, map, vector, resource or sibling descriptor is an index in the
current owner's table. Optional handles start at 1. Zero is absent there,
but remains a valid plan index. Strings cross the boundary as validated
UTF-8 Slice[u8]. Tables of strings use WebSpan rows over one byte store.
WebHandle pairs slot and generation for access beyond one call. Validate
ownership, generation, type, range and presence before lookup. Keep private
state and checked constructors local. Submit shared additions to the lead.
Dependency types retain their original definitions in unchanged vendor copies.

Use Web names for records, web_ for functions, WEB_ for constants and
test_web_ for tests. Include the group name in private helper names.
Stage types.lsrk unchanged beside sibling sources under scratch and use
`from "types.lsrk" import WebEmbedBuild`. On 3214567e, `./check.sh interfaces`
imports every record into two sibling files, passes a value into the
provider and checks each returned field. All 119 records and 587 fields
work unmodified in native-o3, ASan/UBSan, Pilot and wasm32. shared/'s
WebFile and WebStyleCss are imported from their one file the same way.
No shared record requires a source join. Rust and host boundaries still use scalars
and slices. Use the same imports when checking each group in isolation.

Records: import each shared record from its one defining file. Never
declare it again, even privately under the same name, and never vendor
its file under a second name. Both are refused across modules
(BLOCKERS.md, Friction, E2 and E5). Private functions, constants and
records of different modules may share names (E3, E4, E6).

For the combined build, follow [LEAD-NOTES.md](LEAD-NOTES.md).
`./check.sh build` (oracle/build.py) is that build alone: it verifies the
joined unit with Lean and builds it for native64 and wasm32, with no test
and no Rust build. Stage
one copy of types.lsrk and each imported dependency beside the generated
webjoined.lsrk. Assemble production bodies in GROUPS.tsv order, removing
only local imports resolved by the assembled declarations and coalescing
external imports by name. This exposes all consumer entry points from one
release artifact. The embed files must share one module for private
constants. Neither private functions nor private constants are exported,
and the parser rejects pub const. Keep private implementation details
inside their owner's module in standalone checks. An unused import
cannot re-export a group's public symbols (LSR0202). The plan reader
also needs the unchanged base text implementation in its module because
its no_alloc proof fails across the base_validate import. A vendored
module joined whole keeps its private names: when another copy of the
same dependency in the unit declares one with a different body, the join
renames it inside that module (oracle/join.py `private_names`). Bodies,
not records, are what the join still concatenates. The reasons are under
`## Friction` in BLOCKERS.md.

Each group keeps its own README, oracle, check, evidence and coverage rows.
The lead table covers embed. Facts has a separate group ledger. GROUPS is the inventory for
unstarted lanes. A ready production group can start on its own vectors
with frozen inputs now. Needs orders the integrated implementation and
indicates whose outputs to consume. A test-only group waits for the build
adapter. Preserve one definition of each function, even for mutual Rust
module calls. Break cycles by passing immutable facts, collecting deltas
and letting the publication owner call the next phase. List any temporary
dependency implementations in research.md and delete them on adoption.

## State and release

* The publication owner retains WebBuild, optional WebRecording, the
  compiled plan and input identities. DevSession retains compiler and
  asset cache across builds and releases them on close. A build borrows
  these under one generation. Facts owns the plan indexes and router
  cache. Data owns the ordered bake reads and transient folded plan.
  Freeze both before settlement. Never store a Rust borrow in a row.
* Each attempt has a fresh WebCensus. Only census commits expected and
  emitted sets, counters, ordered diagnostics and feature selections.
  Producers in the table below own their intermediate rows, scratch
  arenas and candidate output. They return immutable results or deltas to
  the caller. Transfer each accepted result to its parent once, release
  intermediates and discard rejected drafts. Keep the first cause with
  source range and additional refusals. Preserve Rust diagnostic ordering.
* Projection owns each WebPage until its region, styles, handlers, script
  and resource references are all admitted. Transaction owns the activation
  cache and replays its fact changes with the bytes. Regions owns cold
  drafts and split modules. On deferred failure discard the trial and
  restart full preparation with a fresh census, preserving the compiler,
  reusable assets and manifest option. Add the fallback warning only on
  success. Publication owns the final WebPrepared set and the build receipt.
* Output owns the staging directory, artifact order, measurement and
  reference release. Reserve before linking, keep the old destination
  intact, publish by successful rename only, then release the draft.
  A completed rename stays visible. On refusal clean up pending resources
  in dependency order. A check never publishes. Design pins launch and
  accepted generations. Edits owns paint deltas. Only design promotes a
  checked candidate against its matching base, and retires the replaced
  tables after the last reader. A refused, dropped or stale candidate
  leaves the accepted version unchanged.
* Each resumable operation returns WebProgress with status 0 success,
  1 capacity, 2 invalid input, 3 pending, 4 cancelled, 5 domain refusal.
  Detail indexes diagnostics. Charge attempts, preserve remaining credit
  and committed prefix on refusal. Retry at the first unpublished item.
  A trap aborts the private job with unknown charge. For a synchronous
  byte writer return i64 byte length or -1 capacity, -2 malformed UTF-8,
  -3 invalid tag. Negative results publish nothing. Scratch bytes have
  no meaning on refusal. A successful empty result has length zero.
* Follow filesystem and delivery request/completion practice. The current
  owner issues one WebRequest per effect, with fresh serial, epoch, opcode,
  handle, payload and capacity. The host executes the requested file,
  process, clock or thread operation only. Match WebCompletion to the
  outstanding request, check counts, and consume once. Keep completed
  effects across retries. Cancel by invalidating the epoch, drain late
  handles and close all retained resources. Only K decides whether to
  continue, retry or fail. No slice crosses a suspension. Browser code is
  emitted data. K owns its selection and exact bytes.

## Group interfaces in dependency order

Function names omit web_. The last column identifies the writer's inputs
and the state it alone creates and transfers. Descriptors follow types.lsrk.
The two oracle groups call the listed entry points and add no production API.

| Group | Lines | Needs | K entry points | Inputs and owned result |
|---|---:|---|---|---|
| embed | 963 | - | `embed_adapter`, `shadow_css`, `light_scope_css` | History tag, URL and stylesheet bytes to independent JS or CSS buffers |
| chunks | 913 | - | `check_chunk_ratchets`, `close_templates`, `build_document_csp_v2` | Function spans and UTF-8 modules to closure, integrity and policy tables |
| sanitize | 3947 | - | `escape_inline_script`, `escape_inline_style`, `admit_dynamic_svg_attr` | Sink, custom schemes and raw text to escaped bytes or first refusal |
| facts | 2894 | - | `plan_new`, `snapshot_read`, `list_maximum` | Compiled plan, address and input handles to indexed facts, guards and row hints |
| images | 2934 | - | `img_dims_decode`, `assets_collect`, `media_read` | Asset reads and style axes to dimensions, fingerprints and cached blobs |
| styles | 3769 | - | `styles_print`, `keyframes_emit` | Style rows and layout defaults to declarations and omissions |
| draw | 2425 | - | `layout_from_contract`, `layout_rust`, `drawing_emit` | Surface calls and module bytes to layout, checked writers and transport |
| records | 1241 | - | `usage`, `why`, `build_record_why` | Input identities, ranges and receipts to ordered diagnostic or origin |
| modes | 3934 | - | `mode_read`, `window_mode_emit` | Pinned environment and authored alternatives to mode declarations, ink and scripts |
| edits | 2808 | - | `paint_record`, `paint_finish`, `paint_delta` | Base publication, sites and shifted ranges to reversible candidate paint update |
| timers | 1164 | - | `clock_emit`, `wall_time_emit`, `turn_work_emit` | Timer tables and reachable clocks to ordered tick and turn functions |
| data | 4861 | facts | `rust_bake_entry_new`, `rust_bake_entry_evaluate`, `rust_bake_entry_fold` | Resolved inputs and compiled source reads to typed bake plan and ESM or refusal |
| census | 3025 | facts, records | `census_record`, `census_finish`, `check_source`, `check_session` | Emission facts and source spans to wanted, emitted, and sorted rejection sets |
| lower | 2529 | facts | `lower`, `lower_parameters`, `build_witness`, `validate_witness` | Code, input scope and files to lowered values, finite evidence, helper bits and witness |
| expressions | 3959 | lower | `expr_read`, `expr_print`, `dataset_emit` | Bytecode and lexical arguments to checked expression, dataset words, JS and scope errors |
| derives | 2514 | expressions | `derive_emit`, `leaf_updates_emit`, `visit_writes` | Slot and body facts to derive order, affected leaves, writes and excluded visits |
| routespec | 4228 | sanitize, facts | `route_codec_read`, `route_codec_emit`, `url_inputs_read` | Route rows and typed parameters to codecs, checked locations and URL guards |
| history | 3709 | routespec | `route_kept_emit`, `route_scroll_emit`, `route_split_emit`, `web_keep_emit` | Visit keys, split parameters and persistence slots to window, scroll and retention scripts |
| routing | 5012 | history, expressions | `routes_emit`, `route_requests_emit` | Codec, template selection and session inputs to router, request transports and launch |
| pages | 4220 | routespec, records | `native_route_prove`, `static_pages_read`, `head_emit` | Settled visits, known URLs and metadata to native proof, page paths and head bytes |
| events | 3675 | census | `events_lower`, `commands_emit`, `focus_emit` | Handlers and attachment sites to command checks, focus and event scripts |
| controls | 4329 | events | `control_admit`, `control_needs`, `control_text` | Control facts and handlers to ordered decisions, reader and restoration needs |
| hooks | 3760 | controls | `control_hooks`, `control_emit` | Admitted controls and row hooks to cold controls, DOM hooks and form state |
| windows | 4925 | facts, expressions | `list_window_select`, `grouped_emit`, `height_drag_read` | List facts and measured rows to selection, grouped keys, reach and drag policies |
| viewport | 3377 | windows | `viewport_list_emit`, `viewport_pointer_emit` | Window topology and field watches to pointer sheet, row copies and lazy list script |
| bindings | 3633 | derives, windows | `bindings_emit`, `binding_members_read`, `binding_stops_read` | Bindings and slot changes to elisions, membership and style stops |
| shapes | 3160 | bindings, chunks | `shapes_read`, `component_factories_emit`, `markup_row` | Rows, views and mounted shapes to shared factories, markup and readers |
| css | 3270 | styles, modes | `css_sheet_emit`, `motion_emit` | Mode alternatives and paint to deduplicated sheet, keyframes and motion hooks |
| nodes | 4671 | styles, images, hooks | `nodes_emit`, `props_print`, `idref_read` | Node and mounted ID scopes to elements, attributes and validated references |
| active | 2597 | bindings, events, draw, timers | `active_node`, `active_script`, `live_replies_emit` | Reachable node and action sets to active JS, identity and live reader work |
| resources | 3617 | expressions, routing | `resource_emit`, `resource_heading_emit` | Resource rows and request scope to fetch, retry, heading and result scripts |
| sources | 5488 | resources | `sources_emit`, `sources_pages_emit` | Input carriers and keyed request metadata to source, page and status scripts |
| modules | 2781 | sanitize, expressions | `modules_read`, `preview_admit`, `world_bundle_emit` | Imports, previews and world declarations to verified module assets and message bindings |
| surfaces | 3163 | chunks, sanitize | `emit_module_js`, `emit_streaming_document_head`, `emit_deferred_slot_template` | Remote slots, import map and stream config to SDUI assets, headers and templates |
| mutation | 4313 | active, shapes, sources, modules | `mutation_emit`, `mutation_host_emit` | Mutation gates, keyed templates and admitted operations to host effects and patch scripts |
| regions | 4141 | chunks, routing, pages | `regions_read`, `region_draft`, `region_cold_emit` | Cold eligibility and page drafts to region documents, loader and continuation |
| split | 2464 | regions, data | `regions_data_split`, `regions_data_library` | Data uses, arms and document drafts to deduplicated module dispatch and integrity |
| transaction | 5849 | regions, mutation | `activation_cache_get`, `region_tx_emit`, `tx_opt` | Activation keys and route facts to cached documents, optimized transactions, wake and patch |
| projection | 4071 | nodes, css, viewport, surfaces, transaction, split | `projection_page`, `projection_document` | Admitted plan, census and settlement to page tree, HTML, CSS and scripts |
| output | 2370 | images, records, chunks | `output_write`, `measure_brotli_parallel`, `build_with_agent_manifest` | Prepared files and measurement policy to deduplicated sizes, staged delivery and receipt |
| publication | 4348 | projection, output, embed | `build`, `check`, `build_embed`, `build_recorded`, `build_dev` | Build options and session to draft, full fallback, diagnostics or published envelope |
| design | 1691 | edits, publication | `design_read`, `design_prepare_token_edit`, `design_accept_source` | Accepted design and overlays to checked edit candidates and replacement session |
| oracle_turns | 3733 | publication | `build`, `check` | Drive integrated turn, navigation and differential fixtures through the adapter |
| oracle_scope | 4766 | publication | `build`, `check_source` | Drive standalone scope and refusal fixtures through the adapter |
