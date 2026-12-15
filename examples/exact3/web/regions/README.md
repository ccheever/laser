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
| guarded_frames_pub, has_multi_route_guards, route_guard_regions | regions_frames, regions_multi, regions_guards | regions indexes reachable markers and guards |
| sri_of, import_map_markup | regions_sri, regions_map | regions writes import data and borrows chunk digest service |
| eligibility::can_defer, own_selection, guarded_frames | regions_can_defer, regions_own, regions_frames | selected graph and reachable operations |
| REPEATED_MANIFEST, share_url, eligible, data_eligible, supports_deferred_regions | REGIONS_REPEATED_MANIFEST, regions_share_url, regions_read | immutable limit and plan predicates |
| stack_views, admit_stack_entry, reads_entry_fragment | regions_views, regions_admit_stack, regions_fragment | regions collects selected stack views and selects refusal |
| needs_router, uses_router_value, router_operation, writes_router | regions_needs, regions_router | regions scans operations, access and writes |
| name_guards::NameGuards, Site, SPARSE_NAME_GUARDS, name_guards | tag and span columns, REGIONS_SPARSE, regions_guard_step | plan owns cached index by site and name |
| direct_name_guard, route_name_guard | regions_direct, regions_name_guard | borrowed bytecode and transitive walk |
| route_candidates, unmatched_name_guard, template_selection, selection | regions_site, regions_unmatched, regions_guard_test, regions_requests, regions_complete_guard | regions filters and merges ordered arm rows |
| loader::LOADER, PRESS_LOADER, CONTINUATION, GUARD | REGIONS_LOADER, REGIONS_PRESS_LOADER, REGIONS_CONTINUATION, REGIONS_GUARD | immutable module text |
| quote_rows, continuation_declaration, loader_from, loader, loader_template | regions_quote_rows, regions_declaration, regions_loader_from, regions_loader, regions_alternatives | regions selects template and substitutes only original slots |
| drafts::split_drafts | regions_preflight, regions_press_targets, region_draft, regions_split | regions owns per-document choice, shell rewrites and staged modules |
| cold::digest, sri, verified, VERIFY, PRESS, REFUSED | regions_digest, regions_sri, regions_verified, REGIONS_VERIFY, REGIONS_PRESS, REGIONS_REFUSED | path slice and boot constants |
| module, Map, new, attach | regions_pairs, regions_module, regions_map, WebSpan | regions emits URL module, markup and digest positions |
| ColdScript, inline, install, attach_stack | WebColdRegion, region_cold_emit, regions_install, regions_attach_stack | staged script, stack and splice range |
| capture, cold_entry, Prelude, dynamic | regions_capture, regions_entry, regions_prelude, region_cold_emit | regions owns cold prelude, slot bridge and retirement |
| literal::admitted, opening, DOOR_GUARD, PREPARE_CONTINUATION, continuation_view, overlaps | regions_literal_plan, regions_literal, regions_opening, REGIONS_GUARD, REGIONS_PREPARE, regions_view, regions_overlap | regions proves admission and checks authored paths |
| scalar::script | regions_visit_request, regions_visit, regions_scalar | regions owns local read/write sets, render and click script |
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
The session tests append a socket, PID and timestamp. Set REGIONS_TEST_TMP
to a short scratch directory on macOS if the default CARGO_TARGET_DIR
is long. The recorded retry used a directory with a 54-byte path.

| Command | Scope |
|---|---|
| `./check.sh` | Reharvest stock observations, compare committed inputs, verify builds and replay, then run the partial adapter, ignored fixtures, crate and dependents. Any failed suite makes the command fail. |
| `./check.sh verify` | Use committed private observations. Recreate loader vectors from Rust, build native and wasm32, run the generator, replay and seeded faults. Writes evidence.json. |
| `./check.sh combined` | Assemble embed, chunks, sanitize, routing, pages and regions with the lead harness in GROUPS order. Write combined.json. |
| `./check.sh replay` | Run the three laser test arms without a Rust tree. |
| `./check.sh harvest` | Intentionally regenerate both vector sets from the pinned Rust tree. |
| `./oracle/mutate.sh` | Sample up to 12 faults per file with seed 41. Pass bytes.lsrk loader.lsrk loader_values.lsrk templates.lsrk for the complete row. |
| `./check.sh paths` | Compare the two route predicates with pinned Rust. Write paths.json. Also runs inside check and verify. |
| `./check.sh boundaries` | Run the seven [dependency examples](BLOCKERS.md) on production K with no Rust tree. |
| `./check.sh session` | Run the session dependent with a shorter socket directory and record session.json. |
| `./check.sh bypass` | Rebuild the private comparisons, test each early return, run the typed value stream and record bypass.json. |
| `./check.sh bench` | Compare loader-five and save paired raw samples to baseline.csv. |

The five Rust test files remain unchanged. A replayed test row records
that its publication or library inputs reached the partial adapter.
Browser outcomes remain at rung zero when the driver failed. Rung two
on a partial source applies to the named differentials only.

## Ownership and audit

The cached guard representation is a byte tag per region, four u32
words per site and a UTF-8 name store. Zero means ordinary, one
indexed, two indirect, three short-circuit and four quiet indexed.
The host supplies bytecode and VM completions, and retains the plan
cache. K chooses the next request. The complete arm map returned to
the host is distinct from the sparse selection. Candidate order is
plan order. The compact representation scans all rows at a site query,
which can cost more than Rust's map lookup.

The pinned compiler checks calls during both Lean builds. Staging
rejects duplicate top-level declarations, dynamic eq_at in group
bodies, f32, i64 slices and fixed local arrays. The escape and loader
buffers are arenas. The immutable script constants stay literal.
The sibling dependencies are copied unchanged. See [mutation samples](oracle/mutation)
and [equivalent changes](mutation-survivors.tsv). Replay runs with
only its vectors, shared types and vendored sources, including in a
kmutate copy. The full check compares private adapter observations with
stock Rust, then tests each skipped binding. For paths outside that
harvest it compares a literal form publication, alias, guard, stack and
timer fixtures with stock Rust and runs untouched region tests. The
covering decision uses the original statement extracted in each build.
An unchanged or unreached binding keeps that check red.
[The focused rerun](bypass.json) includes the additional fixtures and
three million generated comparisons that postdate the broad run.

Scaffolding excludes K production, generated bindings and data files.
There are 436 Rust oracle and generator lines, 32 Rust benchmark lines,
537 Rust adapter lines, 939 Python lines including the adapter installer,
23 shell and JavaScript lines in oracle, 462 K test lines and 65 K
reproduction lines including the standalone compiler case. See [research.md](research.md) for limitations.
