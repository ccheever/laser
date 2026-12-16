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

## shared/plan_view_more.lsrk (plan view, version 2)

Further plan columns in tables beside plan_view.lsrk's, whose layouts do
not change (word layout at the top of the file). Host side:
shared/adapter/plan_view.rs `more(plan) -> More`. `route_arm` is web's
`Plan::route_arm` per region: build it with `baked(regions, ...)` as for
baked arms. It imports `web_view_baked_arm` from plan_view.lsrk, so
stage or vendor both files.

| Function | Answers |
| --- | --- |
| `web_view_surfaces_valid(nodes, surface, surfaces, surface_args) -> bool` | One surface word per node, each a surface row or NONE; modes and argument ranges in range. |
| `web_view_routes_valid(routes, regions, route_arm) -> bool` | Route parents, flags and policy tags; one route arm per region, an ordinal of that region's arms or NONE. |
| `web_view_derives_valid(derives, arms, count) -> bool` | Per derive an owner arm or NONE and the unsettled flag. |
| `web_view_timers_valid(timers, actions, code) -> bool` | Timer actions; gate and key spans inside the code pool. |
| `web_view_uses_valid(uses, use_frames, use_actions, nodes, arms, defs, actions, args) -> bool` | Component uses, their frames and the frames' curried actions. |
| `web_view_mutations_valid(mutations, slots, actions, refreshes) -> bool` | Slot, optional then action, refresh range and mode. |
| `web_view_next_region(regions, arms, baked, component, parent, arm, after) -> u32` | The region children of `Plan::children(parent, arm)` one at a time: start with `after` = NONE. |
| `web_view_next_use(uses, regions, arms, baked, parent, arm, after) -> u32` | `Plan::uses_at(parent, arm)` one at a time. |
| `web_view_route_named(routes, strs, text, name) -> u32` | The first route whose name is exactly `name`. |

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

## shared/style_parts.lsrk

Web's style `Parts` (web/src/binding-styles.rs) held in K. resource.rs
(the resources group) creates it and reads it back, and
binding-styles.rs (the bindings group) fills it. The root that owns the
storage declares four arenas and lends them to each call:
`var css: Arena[WebStyleCss]=arena_new()`, `var bytes: Arena[u8]`,
`var tokens: Arena[WebFile]` and `var paint: Arena[u32]`. It also passes
the StyleMask words as `edit declared: Slice[u64]`.

`css` keeps one row per string in push order. `id` is
`web_style_static()` (65536) for a `static_css` entry, `web_style_link()`
(65537) for `link_ink`, and otherwise the `live_css` style id. Static and
live strings each keep their own order. `tokens` is file_map.lsrk's map
over the same byte pool. Like file_map.lsrk, this file joins as a side
module, and a root crosses the host boundary with flat lists:
`web_style_load` and `web_style_store` for css, `web_files_load` and
`web_files_store` for tokens. shared/adapter/style_parts.rs provides
`flat`, `unflat`, `split`, `paint_words` and `paint_pairs`.

| Record or function | Rust |
| --- | --- |
| `pub record WebStyleCss: id, text, len: u32` | One CSS string: its kind or live style id, and its span in the pool. |
| `web_style_add_static(edit css, edit bytes, text) -> bool` | `static_css.push(text)` |
| `web_style_add_live(edit css, edit bytes, style, text) -> bool` | `live_css.push((style, text))`; refuses a style above 65535 |
| `web_style_set_link(edit css, edit bytes, text) -> bool` | `link_ink = Some(text)` (the static push beside it is a separate call) |
| `web_style_static_count(css)`, `web_style_live_count(css) -> u32` | `static_css.len()`, `live_css.len()` |
| `web_style_static_row(css, k)`, `web_style_live_row(css, k)`, `web_style_link_row(css) -> u32` | the row of `static_css[k]`, `live_css[k]`, `link_ink`; 4294967295 when absent |
| `web_style_id(css, r)`, `web_style_len(css, r) -> u32`, `web_style_text_is(css, bytes, r, want) -> bool` | read a row |
| `web_style_token(edit tokens, edit bytes, name, value) -> bool` | `tokens.insert(name, value)` |
| `web_style_declare(edit declared, style) -> bool`, `web_style_declared(declared, style) -> bool` | `declared.set(style)`, `declared.has(style)`: bit `style%64` of word `style/64` |
| `web_style_paint(edit paint, css, site) -> bool` | `paint_parts.push((site, static_css.len()))` |
| `web_style_paint_count(paint)`, `web_style_paint_at(paint, k, part) -> u32` | `paint_parts.len()`, `paint_parts[k].0` (part 0) and `.1` (part 1) |
| `web_style_load(edit css, edit bytes, flat) -> bool`, `web_style_store(css, bytes, edit dst) -> i64`, `web_style_stored_len(css) -> u64` | the host crossing: per row, the id and length as u32 LE, then the text; store returns -1 when dst is short and -2 for a span outside the pool |

Every append returns false when storage refuses or the pool would pass
4 GiB. The rows are then as they were before the call.
