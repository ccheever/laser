## For the lead

The inherited style reader and all fifteen earlier interfaces are in use. All three source rows
are still partial. The ten assigned files have 3,916 physical lines
at fa6a2bcc. The original estimate counted a final empty segment.

* **mod.rs** uses cli_baked_add, find and set for a single session
  loan. The K refresh state issues ordered provider requests, keeps
  successful writes on error and resets derives only after completion.
  The four evaluator columns, derive requests, save and reset use
  bake_eval. BakeScope uses cli_bake_dispatch with live prefixes,
  the slot and component queries and both depth limits. Rust supplies
  Step execution, traps, routes, typed values and provider responses.
* **layout.rs** uses CliLayoutFrame and cli_layout_child with the
  shared per-view set, find and get operations. cli_builder_publish
  clears the old frames only on success. Session frames stay in
  K's table. The two public testing helpers copy the returned boxes
  into the map supplied by the Rust caller.
  The computed style loan uses ks_style_node_ref_set, lend and
  computed_row for direction and font size. The adapter exposes raw
  provider candidates through read-only scratch accessors. K selects
  each supplying ancestor. Monospace measurement uses ks_pt_measure.
* **tree.rs** uses the K frame stack, bindings, cut and component
  lookups. The builder begins in K. cli_view_site_add allocates each
  view and writes its site before evaluation. The style kernel applies
  the graph. Its accepted roots feed cli_builder_root. The publication
  result selects the current roots, sites, frames, tree and journal.
  Rust retains the typed payloads and recursively evaluates bindings.

### Adoption after 03cc742837

* **BakeEval::cached_derives** uses a CliBakeMemo pair for the binary
  memo table and the private list of value IDs. The evaluator's
  cached_derives row travels with a K-managed byte pool. Boot, new
  rounds and completed refreshes reset it. K finds and saves values
  after the shared evaluator checks ownership. No Rust vector of
  cached Values remains.
* **BakedSession::catalog** uses CliCatalogSession. K folds resource
  observations and retains one packed catalog after a successful
  publish. The session lookup checks the catalog handle and the
  resource getter resolves flags by ID.
* **TreeBuilder::ops** uses the style owner's KsStyleOp and the
  shared CliStyleBatch. The adapter serializes events and keeps
  typed property and patch loans. Only the prefix from cli_ops_write
  reaches ks_style_tree_apply. The Rust operation vector is gone
  from TreeBuilder. A typed vector is still needed at the private
  StyleTree constructor boundary.
* The adopted **FixedLeaf**, **TextLeaf**, **key_to_view**,
  **children_by_parent** and **slots_by_owner** paths remain live
  in layout.lsrk, text_leaf.lsrk, fragments.lsrk, view_index.lsrk
  and members.lsrk. Each public writer has independent skip and
  changed-answer controls.

### What the published records still need

1. **Session and evaluator lifetimes.** The current helpers operate on
   caller-supplied arenas. Provide a persistent owner for plan, route,
   full viewport, resources, slot Values, executable Steps and derive
   Values, with a way to resolve the handles in CliBakedSession and
   CliBakeEval after return. Today the adapter carries K's byte tables
   between calls, rebuilds the viewport around K's dimensions and lends
   the opaque typed payloads. A request to execute Steps also needs a
   typed value or trap reply and the program counter.
2. **Builder payloads.** The operation arena stores IDs for typed
   property values and patches. Provide the owning rows, journal
   string operations and a typed tree view after commit. Graph
   application is available. The caller still needs root font
   installation and a consumer for bound theme tables inside
   typed setters. The K theme stack handles restoration by token.
   Rust setters still resolve names from a thread-local Table.
3. **Provider callbacks.** The new data interface dispatches tickets
   and accepts encoded answers. Rust DataSource::answer needs a
   mutable concrete Store. A typed callback must route the driver's
   grant, read and entropy operations to the same store as dispatch.
   The layout job accepts a solver reply and continuation per turn.
   The Rust LayoutJob exposes its final result and shaping batches.
   The missing layer is the per-display solver generating those turns
   from the lowered layout tree and constraints.
4. **Builder index.** Allow the kind 12 child, slot and Each fields to
   share the one packed index described in README.md. The new kind 9
   catalog and the memo pair already cover the other compact tables.

### Joining the group

Run `python3 join.py` and stage the siblings with
`python3 oracle/stage.py DEST`, then copy view_index.lsrk and
vendor/base/text.lsrk beside the entry. This uses the lead's current
shared.lsrk and ten modules unchanged. The lead’s stage_bake.py
writes bake_wire.lsrk from this group. The staged style_tree.lsrk
uses the kernel provider's tree and computed exports. Keep one copy of selected plan,
layout-unit and numeric declarations. Of the 33 exports, the text, batch and computed
writers also need typed scratch as shown in oracle/adapter/bind.py.
The older memo, slot and scope byte APIs retain regression coverage.
The live adapter uses the shared dispatch and evaluator instead.

[The provider probe](repro/check.py) tracks driver and style signatures
and checks the remaining root font caller. See [the report](REPORT.md) for stock and adapted
results and [the ledger](coverage.csv) for file status.
