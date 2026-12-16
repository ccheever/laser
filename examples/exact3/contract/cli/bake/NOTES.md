## For the lead

The seven published bake interfaces are in use. All three source rows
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
  Monospace measurement already calls ks_pt_measure.
* **tree.rs** uses the K frame stack, bindings, cut and component
  lookups. The builder begins in K. cli_view_site_add allocates each
  view and writes its site before evaluation. The style kernel applies
  the graph. Its accepted roots feed cli_builder_root. The publication
  result selects the current roots, sites, frames, tree and journal.
  Rust retains the typed payloads and recursively evaluates bindings.

### What the published records still need

1. **Session and evaluator lifetimes.** The current helpers operate on
   caller-supplied arenas. Provide a persistent owner for plan, route,
   full viewport, resources, slot Values, executable Steps and derive
   Values, with a way to resolve the handles in CliBakedSession and
   CliBakeEval after return. Today the adapter carries K's byte tables
   between calls, rebuilds the viewport around K's dimensions and lends
   the opaque typed payloads. A request to execute Steps also needs a
   typed value or trap reply and the program counter.
2. **Builder payloads.** The ops and journal fields are handles.
   Provide append and read operations for typed StyleOp patches and
   property values and journal strings, including discard of a rejected
   batch. Keep the prior tree and journal available until publication.
   The K kernel now provides graph application. The remaining typed
   dependencies are root font installation, inherited computed rows,
   theme binding and the layout job with its fragment provider.
3. **Compact tables.** The K resource catalog stores names and four
   flags in a single byte row. The K builder index stores ordered
   children, owner slots and Each IDs together. Allow these handles
   in a future schema revision so the join can share the two existing
   tables without splitting them into parallel columns.

### Joining the group

Run `python3 join.py` and stage the siblings with
`python3 oracle/stage.py DEST`, then copy view_index.lsrk and
vendor/base/text.lsrk beside the entry. This uses the lead's current
shared.lsrk and seven modules unchanged. The staged style_api.lsrk
is the kernel provider's tree export. Keep one copy of selected plan,
layout-unit and numeric declarations. Of the 30 exports, the text and
batch writers also need typed scratch as shown in oracle/adapter/bind.py.
The older memo, slot and scope byte APIs retain regression coverage.
The live adapter uses the shared dispatch and evaluator instead.

[Six minimal callers](repro/check.py) track the outstanding style
and CLI providers. See [the report](REPORT.md) for stock and adapted
results and [the ledger](coverage.csv) for file status.
