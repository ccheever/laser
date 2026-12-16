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

## shared/file_map.lsrk

Web's publication file map (`BTreeMap<String, Vec<u8>>`) held in K. The
root that owns the storage declares `var index: Arena[WebFile]=arena_new()`
and `var bytes: Arena[u8]=arena_new()` and lends both to each call. Rows
stay in ascending byte order of path and a path occurs once. Contents are
opaque bytes, and the byte arena only grows. A Wasm export cannot take an
arena, so a group's exported root converts a flat list at its boundary
(`web_files_load` and `web_files_store`; shared/adapter/file_map.rs
`flat` and `unflat` on the host). This file joins as a side module, as a
vendored module does, never as part of a root.

| Record or function | Answers |
| --- | --- |
| `pub record WebFile: path, path_len, body, body_len: u32` | One file's path and content spans in the byte arena. |
| `web_files_none() -> u32` | The absent row. |
| `web_files_count(index) -> u32` | `len`. |
| `web_files_valid(index, bytes) -> bool` | Every span is inside the byte arena and paths strictly ascend. |
| `web_files_lower(index, bytes, path) -> u32` | The first row whose path is not below `path`. |
| `web_files_find(index, bytes, path) -> u32` | `get` and `contains_key`: the row for `path`, or none. |
| `web_files_insert(edit index, edit bytes, path, content) -> u32` | `insert`, replacing earlier content. Returns the row, or none when storage refuses; the rows are then unchanged. |
| `web_files_remove(edit index, bytes, path) -> bool` | `remove`. |
| `web_files_splice(edit index, edit bytes, r, at, remove, insert) -> bool` | An edit through `get_mut`: `content[at..at+remove]` becomes `insert`. |
| `web_files_path_len`, `web_files_content_len(index, r) -> u32` | Span lengths, or none for no row. |
| `web_files_path_ends_with(index, bytes, r, suffix) -> bool` | `name.ends_with(suffix)`. |
| `web_files_content_is(index, bytes, r, want) -> bool` | The content equals `want`. |
| `web_files_content_rfind(index, bytes, r, needle) -> u32` | `str::rfind` on the content, or none. |
| `web_files_load(edit index, edit bytes, flat) -> bool` | Inserts a flat list in order, so a later path wins (`extend`, `append`). |
| `web_files_store(index, bytes, edit dst) -> i64` | Writes the flat list in map order: the byte count, -1 when `dst` is short, -2 for a span outside the arena. |
| `web_files_stored_len(index) -> u64` | The size `web_files_store` needs. |
