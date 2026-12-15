# Web's shared K for other crates

These files under `shared/` are stable: a published function keeps its
name, parameters and meaning, and a table layout keeps its width and
word order. A change is a new function or a new layout. Copy the files
unchanged into your `vendor/` and import by name. `shared/check.sh`
checks each one under Lean on native64 and wasm32, runs the tests beside
it on every native arm and on Wasm, and refuses its seeded faults
(evidence in shared/evidence.json).

## shared/plan_view.lsrk

Web's view of a compiled plan as flat u32 tables (layout at the top of
the file; absent references are `web_view_none()`, the plan's
PLAN_NONE). The plan crate owns the rows themselves (NEEDS.md); these
are web's queries over them.

| Function | Answers |
| --- | --- |
| `web_view_none() -> u32` | The absent reference. |
| `web_view_nodes`, `web_view_regions`, `web_view_handlers` | Row counts. |
| `web_view_valid(nodes, regions, arms, bindings, handlers, actions) -> bool` | Whole rows and every reference inside its table. |
| `web_view_containing_node(regions, arms, parent, arm) -> u32` | `bindings::containing_node`. |
| `web_view_up(nodes, regions, arms, site) -> u32` | The next site on a node's path to the root. |
| `web_view_binding(nodes, bindings, site, kind, id) -> u32` | The node's first binding of that kind and id (`props::binding` with kind 0). |
| `web_view_event(handlers, inputs, h) -> u32` | `Plan::handler(h).event`: a route input reads as a press. |
| `web_view_handler(nodes, handlers, inputs, site, event) -> u32` | The node's first handler for an event. |
| `web_view_parameter(handlers, actions, h, offset) -> u32` | The action parameter after the handler's authored arguments. |
| `web_view_literal(bindings, code, b) -> u32` | `routes::split::literal_value`: the string id of an exact Str, Return. |
| `web_view_str_is(strs, text, id, want) -> bool` | A plan string equals `want`. |
| `web_view_prop_is(nodes, bindings, strs, code, text, site, id, want) -> bool` | A node's property literal equals `want`. |
| `web_view_baked_arm(regions, arms, baked, arm) -> bool` | `Plan::baked_arm` given each region's baked ordinal. |
| `web_view_first_region(regions, arms, baked, component, parent, arm) -> u32` | The first region of `Plan::children(parent, arm)`. |
