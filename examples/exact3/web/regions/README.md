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
| quote_rows, continuation_declaration, loader_from, loader, loader_template | regions_quote_rows, regions_declaration, regions_loader_from, regions_loader, regions_alternatives | regions selects template and substitutes only original slots |
| drafts::split_drafts | region_draft, regions_split | regions owns per-document choice, shell rewrites and staged modules |
| cold::digest, sri, verified, VERIFY, PRESS, REFUSED | regions_digest, regions_sri, regions_verified, REGIONS_VERIFY, REGIONS_PRESS, REGIONS_REFUSED | path slice and boot constants |
| module, Map, new, attach | regions_module, regions_map, WebSpan | regions emits URL module, markup and digest positions |
| ColdScript, inline, install, attach_stack | WebColdRegion, region_cold_emit, regions_install, regions_attach_stack | staged script, stack and splice range |
| capture, cold_entry, Prelude, dynamic | regions_capture, regions_entry, regions_prelude, region_cold_emit | regions owns cold prelude, slot bridge and retirement |
| literal::admitted, opening, DOOR_GUARD, PREPARE_CONTINUATION, continuation_view, overlaps | regions_literal, regions_opening, REGIONS_GUARD, REGIONS_PREPARE, regions_view, regions_overlap | regions proves admission and checks authored paths |
| scalar::script | regions_scalar | regions owns local read/write sets, render and click script |
| route_test, data_split, press, local_delivery | sibling interfaces | split, routing and chunks retain their respective services |

## Actual boundary

Use [coverage.csv](coverage.csv) for the implemented extent of each row.
Only production files at the top level enter the combined web build.
[NOTES.md](NOTES.md) lists the dependency imports. Concatenate the
production bodies in lexical order. Staging copies shared types without
modification. K owns temporary buffers, the ordering of edits, route
sample selection, ancestor walks, guard decisions, timer closure, scalar
admission and emission, script selection and substitution, JSON output,
hashing and import map and boot splices. The region group does not hold
pointers between calls.

The scratch Rust workspace still compiles the contract and plan, supplies
the active code walk, performs VM settlement, expression lowering, query
rewrites, control and route helper generation, omitted-identifier checks,
policy recording and publication. It owns the file map and plan caches.
Individual Rust bodies and sections are replaced under
[oracle/integrate.py](oracle/integrate.py). This is a partial build.
No file is eligible to replace its shipping counterpart on this evidence.

The synchronous writer convention returns a nonnegative prefix length.
Discard scratch on -1 (capacity), -2 (bad text) and -3 (invalid input
or refused operation). A caller may retry capacity failures in a larger
buffer. Predicate APIs return a Boolean, bit set or index as documented
at their definitions. The template diagnostic writer accepts detail
numbers 1 through 5 in data, source, kernel, redirects and hints order.
The general alternative pass retains Rust's selection order. The compact
boot path selects only the two embedded templates.

The JSON writer takes a string store and triples in preorder. The first
word tags null, false, true, string, unsigned integer, signed integer,
binary64, array or object in that order starting at zero. The last words
are a string span, low and high bits of a number or child count and zero.
Object counts refer to pairs. The owner supplies keys in map order.
Rows contain exactly three root values. The writer checks nesting,
formats numbers, quotes text and escapes inline script delimiters.

## Reproduction

Source the lane environment. Set RUST_TREE to the pinned Exact3 checkout.
Run from this directory. All compiled output belongs to scratch.

| Command | Scope |
|---|---|
| `./check.sh` | Reharvest stock observations, compare committed inputs, verify builds and replay, then run the partial adapter, ignored fixtures, crate and dependents. Any failed suite makes the command fail. |
| `./check.sh verify` | Use committed private observations. Recreate loader vectors from Rust, build native and wasm32, run the generator, replay and seeded faults. Writes evidence.json. |
| `./check.sh combined` | Assemble embed, chunks, sanitize, routing, pages and regions with the lead harness in GROUPS order. Write combined.json. |
| `./check.sh replay` | Run the three laser test arms without a Rust tree. |
| `./check.sh harvest` | Intentionally regenerate both vector sets from the pinned Rust tree. |
| `./oracle/mutate.sh` | Sample two source mutations per implementation file with seed 41. |
| `./check.sh bench` | Compare loader-five and save paired raw samples to baseline.csv. |

The five Rust test files remain unchanged. A replayed test row records
that its publication or library inputs reached the partial adapter.
Browser outcomes remain at rung zero when the driver failed. Rung two
on a partial source applies to the named differentials only.

Scaffolding counts exclude K production and generated bindings. There
are 247 Rust oracle and generator lines, 32 Rust benchmark lines, 303
Rust adapter lines, 716 Python lines including the adapter installer,
23 shell and JavaScript lines in oracle and 274 K test lines. Data files
are counted separately. See [research.md](research.md) for limitations.
