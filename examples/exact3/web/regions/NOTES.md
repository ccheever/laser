## For the lead

At aa4e82d684 the regions dependency build passes. The 42-group join
stops on 10 conflicting declarations. Removing regions gives the same
10 conflicts. bindings/vendor/engine/core-eval/vendor/route needs to
align rtQuoted, rtParse, rtComponent, rtSegment, rtSearch, rtFragment,
rtCanonical, rtIncoming and rtProtocol with routing/vendor/route.
The route source used by regions is byte-identical to routing_route.lsrk.
Please also disambiguate web_split_stack between split/selector.lsrk
and history/route_split_cold.lsrk.

* regions/name_guards.rs now uses the active decoder and walk plus
  web_view_first_region, component flags and baked arm selection.
  Please expose the view-handle and root guard evaluators, including
  the distinction between VM error, non-Boolean and Boolean results,
  and a per-plan cache lifetime. Host Plan::facts still owns OnceCell.

* regions/eligibility.rs now consumes shared plan_view::code and
  web_active_walk. K concatenates resource inputs and inspects derive
  loads for write conflicts. Please add type and field names and spans,
  derive owner and validation flags, entry-frame and URL-read facts to
  the view. Route admission also needs synchronous commands, height drag
  and static-page decisions. The isolated walk needs web_active_index
  from active/auth.lsrk and local base validation for plan_utf8's proof.

* literal_regions.rs reads shared action, handler and binding columns.
  Plan view lacks parameter type IDs, write ranges, node surface,
  route render/paint/activation policy and pages arguments. The bridge
  supplies parameter kinds and writes. Please publish these columns,
  markup link spans and repeated-site flags. The literal walk still
  requires projection::boot and constant expression values.

* region_cold.rs now serializes both the settled stack and route entry
  in K. These are positional exact_plan values. The base writer alone
  cannot express transparent options, nonfinite nulls or the plan's
  control escapes. The adapter lends tagged nodes to K. Please expose
  selected_stack and top from the VM snapshot, plus ordered resource
  slots, activation, timer handoff and control spans from pages.

* region_drafts.rs uses the K route owner, file_map and base JSON.
  Please expose one shared published route image and initialization
  state on Plan. The adapter republishes the image for this crossing.
  The Plan counter counts the original index construction once and all
  lookups. Test output records warm image conversion work separately.
  The JSON reader needs serde_json's line, column and error string for
  malformed Vec<Value> input. The adapter consults serde only on failure
  for that diagnostic. K writes the census JSON including the test counters. Census
  still owns the destination Value and the counter sources. The page projection,
  expression lowering and script closure interfaces remain open.

* regions.rs now imports plan_view and file_map for arm visibility,
  route-input handler events and chunk insertion. The shared view has no
  component-use, curried-action, timer gate/key or tracked-read rows.
  Please expose use parent, arm and argument spans, optional frame
  target and curry spans, and per-timer gate, key and action codes with
  the VM read trace. Navigation also needs expr::navigation_hints.
  Files still cross the sibling split and local-delivery APIs in host form.


Keep WebDocument, WebDraft, WebRegionEdit and WebColdRegion as declared.
Follow regions/order for the base readers, then the lexical order of group files. The regions directory is the
only writer for its 13 paths. Routing and pages now participate in the combined build.

The standalone build stages sanitize.lsrk, shared.lsrk and url.lsrk from
vendor/sanitize, with the unchanged base files. Resolve the sanitize import
against the assembled group when joining. bytes.lsrk imports shared WebSpan.
The group joins the base readers first to avoid a collision with Markdown JSON. See coverage for the
current limits on the entry points.

The import of web_inline_digest and web_digest from chunk_policy.lsrk
uses the unchanged chunks policy implementation with base 007 in the
isolated build. Resolve the import in the combined unit. Both names
belong to chunks. No addition to types.lsrk is needed for these calls.

The unchanged vendor/routing/bytes.lsrk is staged as routing_bytes.lsrk
only for the isolated build. Resolve web_routing_select against the routing
group in the combined unit. Pages now supplies route proofs, enumeration
helpers and head handling. The joined graph still lacks a settled
activation with view and control spans.

The draft name index now lives in K. The adapter lends name bytes, offsets
and storage to web_regions_route_table and borrows the table for lookup.
Pattern matching now runs through route_run and route_again.

Regions needs three upstream interfaces before a complete split can run.
Please publish the following in the owning groups or supply equivalents.
All spans refer to a frozen byte store for the current plan generation.

* Routing should expose ordered prelude, href helper and canonical
  pattern bytes for cold scripts.
* Pages should expose web_page_region_facts(page: u32, generation: u32,
  edit sites: Slice[u32], edit activation: Slice[u32]) -> i64 for scalar
  admission and activation edits. Sites need visible node, view, parent,
  arm, uniqueness, inactive and control flags. Activation needs opening,
  end, view start, view end and recorded control spans. Snapshot and
  VM owners must supply selected arms and timer gates.
* Chunks supplies a fragment implementation of web_close_templates.
  Keep the current row interface and supply the missing Oxc-compatible
  scope and refusal behavior before the full draft owner switches over.
  This follows the rollout note in chunks/NOTES.md.

Keep Rust active for all 13 rows. A passing isolated operation gives no
authorization to replace the shared build adapter.
