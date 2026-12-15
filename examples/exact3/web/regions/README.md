# Static web regions

The interface below is the implementation target for the regions row of
[PLAN](../PLAN.md). See [coverage](coverage.csv) for implemented portions.
Names in the middle column omit the web_ prefix on functions and WEB_ on
constants. Internal rows live only during a call. Projection lends the plan,
settled views, frozen facts, input spans and caller capacity. Regions owns
its temporary indexes and candidate bytes. A successful count transfers
only that prefix to the caller. On failure discard scratch and retry from
the beginning. Publication alone commits files and census changes.

| Rust item | K target | State and result |
|---|---|---|
| regions::Document, remap_ranges | WebDocument, regions_remap | projection owns activation, view, edit and site tables |
| Draft, settled | WebDraft, region_draft | regions owns name, selected arms and live timers |
| Edit, at, covering, route_url, template, shift | WebRegionEdit, regions_edit, regions_template, regions_shift | projection owns source and replacement spans, regions checks locations |
| split, record_policies | regions_split, regions_record_policies | regions stages documents, chunks supplies policy deltas |
| forwards_link, redirects, continues | regions_forward, regions_redirects, regions_continues | borrow navigation facts, compute session requirements |
| top, evaluate | regions_top, regions_evaluate | snapshot retains values and evaluation failures |
| included, handlers, handler_count, codes | regions_included, regions_handlers, regions_codes | regions filters plan order and counts the selected sites |
| guarded_frames_pub, has_multi_route_guards, route_guard_regions | regions_guarded_frames, regions_multi, regions_guards | regions indexes reachable markers and guards |
| sri_of, import_map_markup | regions_sri, regions_map | regions writes import data and borrows chunk digest service |
| eligibility::can_defer, own_selection, guarded_frames | regions_can_defer, regions_own, regions_guarded_frames | selected graph and reachable operations |
| REPEATED_MANIFEST, share_url, eligible, data_eligible, supports_deferred_regions | REGIONS_REPEATED_MANIFEST, regions_share_url, regions_read | immutable limit and plan predicates |
| stack_views, admit_stack_entry, reads_entry_fragment | regions_stack, regions_admit_stack, regions_fragment | regions collects selected stack views and selects refusal |
| needs_router, uses_router_value, router_operation, writes_router | regions_needs_router, regions_router | regions scans operations, access and writes |
| name_guards::NameGuards, Site, SPARSE_NAME_GUARDS, name_guards | private WebRegionsGuard rows, REGIONS_SPARSE, regions_index | plan owns cached index by site and name |
| direct_name_guard, route_name_guard | regions_direct, regions_name_guard | borrowed bytecode and transitive walk |
| route_candidates, unmatched_name_guard, template_selection, selection | regions_candidates, regions_unmatched, regions_selection | regions filters and merges ordered arm rows |
| loader::LOADER, PRESS_LOADER, CONTINUATION, GUARD | REGIONS_LOADER, REGIONS_PRESS_LOADER, REGIONS_CONTINUATION, REGIONS_GUARD | immutable module text |
| quote_rows, continuation_declaration, loader_from, loader, loader_template | regions_rows, regions_declaration, regions_loader_from, regions_loader, regions_loader_template | regions selects template and substitutes only original slots |
| drafts::split_drafts | region_draft, regions_split | regions owns per-document choice, shell rewrites and staged modules |
| cold::digest, sri, verified, VERIFY, PRESS, REFUSED | regions_digest, regions_sri, regions_verified, REGIONS_VERIFY, REGIONS_PRESS, REGIONS_REFUSED | path slice and boot constants |
| module, Map, new, attach | regions_module, regions_map, WebSpan | regions emits URL module, markup and digest positions |
| ColdScript, inline, install, attach_stack | WebColdRegion, region_cold_emit, regions_install, regions_attach_stack | staged script, stack and splice range |
| capture, cold_entry, Prelude, dynamic | regions_capture, regions_entry, regions_prelude, region_cold_emit | regions owns cold prelude, slot bridge and retirement |
| literal::admitted, opening, DOOR_GUARD, PREPARE_CONTINUATION, continuation_view, overlaps | regions_literal, regions_opening, REGIONS_GUARD, REGIONS_PREPARE, regions_view, regions_overlap | regions proves admission and checks authored paths |
| scalar::script | regions_scalar | regions owns local read/write sets, render and click script |
| route_test, data_split, press, local_delivery | sibling interfaces | split, routing and chunks retain their respective services |

The five Rust test files stay unchanged. Use ./check.sh with RUST_TREE set
to the pinned source and the lane tools loaded. ./check.sh replay needs no
Rust source. ./check.sh bench prints raw pairs.

First slice scaffolding comprises 37 Rust oracle lines, 32 Rust benchmark
lines and 130 Python and JS driver lines. No adapter at this checkpoint.
