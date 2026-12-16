# Web shapes handoff

Use the lead's lexical assembly, the frozen WebSpan and the unchanged
base JSON modules from web/vendor/base/006, verified against snapshot 007. Import web/shared/plan_view.lsrk
and include its published host converter. web_shapes_emit is the main ABI. It dispatches to web_shapes_read, web_component_factories_emit,
web_markup_row and the other writers described in [README](README.md).
The host retains no K pointer. K Markdown shares one native library and text module
with web. Its Piece adapter also links the published mw and mx K archives
for wide inputs. The lead's assembler joins chunks, controls, hooks,
events, active, bindings, sanitize and shapes. Active brings in part
of Markdown. Append only modules whose bytes are absent from that join. The sanitizer supplies ct_admit_url_scheme. The linked adapter uses web_bindings_style
for the numeric style bit. Plain relative paths, fragments, queries and lowercase contact paths
without an authority resolve in K. The URL parser handles possible schemes, authorities and preprocessing. The joined test feeds K declarations into
web_check_chunk_ratchets. The binding-group reader does not currently
export runtime_id or fixed_value. The derives group now exports web_derives_indices. The caller must
provide the matching selection, sorted read set and reached slots. The
shapes join still lacks those plan projections and full expression scopes.

## For the lead

* A shared URL join must accept userinfo for markup links. In particular,
  Rust admits `mailto://user@example.com/` at the markup base. The fetch
  parser assumes a stricter authority check before opaque URL parsing.
  See [the comparison](repro/fetch/authority.lsrk) and [the Rust
  control](repro/url.rs).

* The group join must include controls, hooks, events and active.
  The binding walker depends on them through private helpers. The
  first missing helper on aa4e82d684 was web_events_put. The projection
  still needs a separate plan module, as described below.

* shapes.rs now takes the shared plan view. It uses baked ordinals and
  component flags for children, authored Press handlers, dialog exclusions
  and exact arity. The shared parameter query detects missing arguments.
  The K caller checks excess arguments against the shared action row.
  JSON literals, signature bytes, column records and the nested group array
  are K-owned. The test-only index view does not feed publication.
* Still needed for shapes.rs are the same-generation outputs of
  bytecode::is_literal and expr::expr (including refusal), binding_graph,
  regions::eligible/included, bindings::runtime_id, resource::slots and
  leaf_updates::indices. The shared view lacks node surface flags, census
  selections, the router and type/field rows used by in_list. Until those
  rows are shared, oracle/adapter/ancestry.rs appends the router slot
  and type, each type's field range and element, the field type and
  field name bytes. K reads them in ancestry.lsrk. A shared declaration
  should also expose the instruction tag and both halves of operand 0.
  The remaining action check needs derive and slot owners for each
  instruction visited by active::walk. A handler count or text literal
  query alone cannot recover those facts.
* markup-row.rs consumes exact_plan::Value. The plan owner has now
  published shared/records.lsrk and shared/values.lsrk. We use both
  unchanged in row/project.lsrk. The bindings vendor declares PlanBytes
  privately. Importing plan records into webjoined.lsrk currently fails
  with a duplicate PlanBytes. The adapter links a second native K module.
  Please unify the bindings plan records, or support this second module
  in the web assembly. A live Value loan is needed for a runner answer
  deeper than the cache reader's 64-level limit. The shared reader
  rejects non-finite numbers. This group maps the rejected leaf to Unit
  only for this projection, where both yield null.
* The row reader needs authored node and region source spans, paths,
  per-node property and child ranges, ordered field instructions,
  resource answers, activation handles and writes. Keep the original
  diagnostic range and the first rejection on a failed bake.
* Factories send requests for the emitted-definition set and scope operations for
  declaration, action, slot and key expressions. Commit accepted bodies
  in order and exactly once. Web shapes borrows data for one call.
* The HTML data sink in shapes.rs must still invoke the shared script
  escaper. The unchanged publisher lint mutates that specific source
  call. See oracle/failures/first-lint.txt for the failed replacement.
  Keep this guard until the sink and its source audit can move together.
* The binding and route adapters are provisional. Readers of the plan
  and committed census state remain Rust. This group requests no change
  to another group's files and makes no adoption claim.
