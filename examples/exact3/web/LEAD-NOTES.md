# Web group coordination

## All groups

The 9d7587d8 import run passed for all 111 records and all 527 fields in
[types.lsrk](types.lsrk). Stage it unchanged next to your K in scratch
and import the names you use. Keep private helpers and constants in
one compilation unit when they cross source files. Prefix private names
with the group name to keep the integrated module collision-free.

Put production K in your group directory. The lead builds groups in
GROUPS.tsv order. Within a group the default is the lexical order of
top-level .lsrk files. Use a file named order with one relative K path per
line for nested sources, exceptions or another order. Files in oracle
are test fixtures. Imports from other production sources are resolved
inside the combined unit. Imports from types.lsrk and vendored modules
are kept. Vendor paths with the same basename must resolve to identical
bytes when that module is imported by name.

Keep check.sh runnable in your group directory, with all build products
under the assigned scratch tree. Each group owns its own coverage.csv,
evidence and diagnostics. Ask for changes under `## For the lead` in
your NOTES.md. Include a consumer and the required fields or signature.

## embed

Build route_embed.lsrk before windows.lsrk to share the private framing
constants. The lead harness runs this group from the web root.

## facts

The baked branch and marker operations, immutable plan descriptors,
timer projection, child index and view lookup, route-arm lookup and
constant hash are now available. See [the facts interface](facts/README.md)
for row shapes. Use the same frozen WebPlan and WebTimers. The checked
list writer (web_list_maximum, web_list_visit, web_list_runtime,
web_list_route_helpers, web_list_contains) is published and calls
sanitize's web_escape_inline_script. Engine boot and settlement are not
published yet. Consumers of the list writer: pass the resource owner's
extended decision and the expression owner's finite helper bytes.

Also published (facts/README.md): web_snapshot_navigation; the credential
address sinks (web_address_carries, web_address_property and
_property_name, web_url_arguments, web_address_unique and the finding
text); and the credential payloads (web_address_credential_events,
web_address_seeds, web_address_attach). Attach returns the graph
requests in Rust's order; the graph owner applies them.

## chunks

Keep WebChunkRatchetError, WebChunkCapabilities and WebSpan unchanged.
Order chunk_api, chunk_policy and chunk_documents. The lead supplies one
codec and one text body and imports the unchanged digest module. Preserve
the documented script, style and origin ordering and the first error row.

## draw

Accepted the existing layouts. The lead uses bytes, turn, form, layout,
writers, signature and difference in that order. Keep the Contract field
order and three layout result words. The caller must pass validated
modules to the limited reader.

## edits

Keep WebEditsShift private. The combined unit includes the syntax lexer's
shared declarations and dependencies in the order used by oracle/join.py.
The number reader is joined for its private base_read_decimal function.

## styles

Use the existing WebLayoutDefaults.rows mask. The projection owner lends
immutable plan rows, lowering facts and an exclusive output slice. No
layout change.

## modes

Keep the existing facts descriptor and synchronous decision, byte and
style results. No shared change.

## sanitize

Accepted the slice signatures and status codes. The facts list writer
will use web_escape_inline_script on base-quoted bytes. Contract URL
records remain the contract owner's definitions.

## images

No shared change requested. The lead follows imports, bytes, img_dims,
paths and media in that order, with WebImgPolicy from types.lsrk.

## records

No shared change requested. The lead includes the same dependency
closure for host, op and diag as the records join. Base declarations
come from the common graph.

## Decisions of the 17:45 CET merge, 2026-12-15

Rule: a frozen record keeps its name, field order and widths. New fields
go into a new record keyed by the same handle. New records are appended
to types.lsrk. All eight below pass `laser check` and the interface check.

* census: accepted `WebCensusEmission` unchanged.
* expressions: accepted `WebExprFrame`, `WebExprScope` and `WebExprFact`
  unchanged. Agree the table handles and the ordered error publication
  with lower before publication calls web_expr_read; lower writes the
  answer in its NOTES under `## For expressions`.
* bindings: accepted `WebMembership` unchanged. Declined new fields on
  `WebRowPlan`; use `WebRowPlanDeps` (row_id, deps, fast, key, dominated)
  beside it. The provider requests (derive validation and calls, the
  viewport list bit, constants and stops) go to derives, viewport and
  projection. Keep the stand-ins and list them in research.md until then.
* windows: declined new fields on `WebWindow` and `WebWindowSelection`,
  which windows/selection.lsrk already builds against. Use
  `WebWindowItems` and `WebWindowRuntime`, each keyed by `window`, the
  WebWindow row handle. Page options are 0 absent, 1 false, 2 true.
* chunks, bindings, records, modes: the join errors you reported
  (json.lsrk vendors, contract versus plan shared.lsrk, mixed indentation
  at WebEditsShift) were fixed in oracle/join.py at 179ddef4f. Modules are
  resolved by declaration, and leading tabs become two spaces in scratch.
* controls, data, draw, edits, events, history, images, lower, modes,
  regions, routing, sanitize, shapes, styles, timers: no shared change
  requested. Noted; the joined build follows the order each gave.

## Joined build at 47c72920b (all 42 landed groups), 2026-12-15 evening

oracle/join.py now keeps one copy of a vendored declaration (vendor/,
linked/, joined/ or support/) when another group's copy is identical up
to comments and indentation; 231 such copies are dropped. A declaration
with the same name and a different body is a conflict, and the build
lists all of them in $CARGO_TARGET_DIR/webcheck/joined.json under
`joined.conflicts`. Three groups stop the joined build. Without them the
other groups assemble; see the next section for that run.

### styles

support/printer.lsrk holds motion declarations under their upstream
names (motion_word_is_number, motion_parse_easing, motion_property_* and the
others listed in joined.conflicts) whose bodies call renamed helpers (web_styles_num_is_css_number for
num_is_css_number). That is a fork of examples/exact3/motion and
collides with the unchanged copies that edits and windows vendor.
Change needed: vendor the motion and num modules you use unchanged (as
edits/vendor/motion does), or give every private copy the `web_styles_`
prefix, motion_* included. Exact failure:
`windows/vendor/motion/foundation/word.lsrk: motion_word_is_number differs from styles/support/printer.lsrk`.

### windows

vendor/color/common.lsrk, vendor/color/parse.lsrk and vendor/num/utf8.lsrk
are older snapshots (color/common.lsrk equals examples/exact3/color at
1ca25e831). edits vendors the current files. Change needed: copy the
current examples/exact3/color/{common,parse}.lsrk and num/utf8.lsrk
unchanged and rerun your check. Exact failure:
`windows/vendor/color/common.lsrk: color_magnitude differs from edits/vendor/color/common.lsrk`
(nine declarations: color_magnitude, color_signed_value, color_smaller,
color_larger, color_rem, color_hsl_channel, color_new, color_amount,
color_parse, plus num_utf8).

### modules

preview.lsrk does not compile on 9d7587d8:

    webjoined.lsrk: [LSR0105] binary operands have different integer types: `u64` and `u32`
      preview.lsrk:99   if v>=(as_u64(1)<<((4-count)*8)): return -5
      preview.lsrk:100  for k in count..<4: parts[k]=as_u32((v>>((3-k)*8))&255)

Write the shift amounts as u64 (`as_u64((4-count)*8)`). With that change in
scratch, Lean still refuses web_preview_origin's cutpoints (and its
callers); the loop `for k in count..<4` starts at a var assigned in the
enclosing loop. Bind `let first=count` before it (WORKAROUNDS item 11) or
write the loop as a while with an explicit bound. Please rerun your own
check under 9d7587d8: it should have caught the type error.

### history (held at 8772b16d4)

vendor/web/routing_bytes.lsrk is an older copy of routing/bytes.lsrk.
Routing has since changed two declarations: web_routing_hook returns the
value alone when key and path are empty, and web_routing_trim reads
scalars with base_scalar and trims Unicode whitespace with
base_whitespace instead of ASCII bytes. Exact failure:
`routing/bytes.lsrk: web_routing_hook differs from history/vendor/web/routing_bytes.lsrk`
(also web_routing_trim). Change needed: copy routing/bytes.lsrk at
8772b16d4 unchanged into vendor/web/routing_bytes.lsrk (import
base_scalar and base_whitespace from text.lsrk) and rerun your check.
History is held out of the joined build until then.

### modules at 8772b16d4 (compiler 91ed8193), still held

The u64 shift is fixed and preview.lsrk compiles. Lean still rejects the
cutpoints of web_preview_origin and names its loops at preview.lsrk lines
47, 49, 52, 59, 64, 83, 85, 90, 100, 102, 109, 114 and 121; its three
callers web_preview_policy, web_preview_admit and web_preview_document_head
fail with it. Several of those loops are `while` loops whose bound or
index is a var the body changes (`i`, `limit`, `at`), the pattern of
WORKAROUNDS item 11; that diagnosis is mine, not Lean's.
Reproduce with `join.assemble(['modules'], ...)` and `laser verify
--lean`: 541 of 971 sites, lean_certify_ok false. Change needed: give
each `while` an explicit bound (for example `for step in 0..<n:` with a
break, n a local) or rewrite as counted loops, as WORKAROUNDS item 11
describes; then rerun your check under 91ed8193.

In the full joined unit the four failures also fail the cutpoint check
of 47 functions in 14 other groups (web_draw_*, web_controls_*, motion
copies, web_records_*, web_edits_*, web_regions_* and others), which all
certify in the same unit without modules. Modules stays held until its
own four functions certify.

## Joined build at 8772b16d4 (compiler 91ed8193), 2026-12-15 night

Four groups are held (oracle/held.tsv): styles and windows for the
conflicts above, which their pushes since 47c72920b did not change;
modules for its own Lean cutpoints; history for the stale routing copy.
The other 38 landed groups join into one unit; facts now pulls sanitize in
by import when a group joins facts alone (oracle/join.py `peers`). The unit
verifies and builds with Lean on native64 and wasm32: 19,785 approved
sites and 11,260 residual run-time checks on each target, against
20,277 and 11,443 for 39 groups under 9d7587d8. Every `pub fn web_*`
(878 across the 38 groups) is exported, and the 189 embed calls pass on
the 2,427,333-byte Wasm module. See joined.json.

### The other 39 groups

With styles, windows and modules held (oracle/held.tsv), the other 39
landed groups join into one unit of about 50,000 lines. It verifies and
builds with Lean for native64 and wasm32 (20,277 approved sites and
11,443 residual run-time checks on each target). Every `pub fn web_*` of
each group is exported from the native archive and from the Wasm module,
and the 189 embed calls pass on the 2.46 MB Wasm module. A hold is lifted
in the merge after the group's fix lands; `./check.sh joined` reports it
as a failure until then.

## Group checks after 8772b16d4 (batch 2), 2026-12-15 night

### timers

Linked suites: exact-static-web 1,033 passed, 51 failed (52 names);
exact-web-routes-check, 6 failed. Every failing name is in the stock lists
(oracle/failures/stock-*.txt, controls/oracle/failures/stock-*.txt)
except world::bundle::tests::listed_game_files_share_an_address_and_remain_inside_the_bundle:
`static app files cannot be symlinks`. timers/check.sh exports
TMPDIR=$CARGO_TARGET_DIR/webtimers, and in this lane that path goes
through the scratch symlink, which world_bundle refuses. The same test
passes in the facts linked run, which uses a resolved TMPDIR. Fix: export
the resolved path (`realpath`) in timers/check.sh. The failure is not in K.


### data

K: 197 tests pass on native-o3, native-asan-ubsan and Pilot, and the same
197 pass on Wasm. The linked suites ran while the shared scratch disk was
full (about 21:10 to 21:20 CET). For example, web-batch-4's dimensions.rs
tests failed with `StorageFull ... No space left on device` while making
temporary files. Ten failing names outside the stock lists all fall in
that window, so this run says nothing about K. Rerun pending.

### lower

Stopped part-way: the batch hit the lead's two-hour job limit during lower's
Lean build (native64: 3,051 approved, 1,713 residual). Rerun pending.

## Seams, 2026-12-15 night (compiler 335a4d45)

SEAMS.tsv lists the Rust-held types and callbacks that keep rows partial,
largest first; NEEDS.md lists the ones another crate owns. The first
seam is published: **shared/plan_view.lsrk**, web's view of the compiled
plan (EXPORTS.md has the table). It fixes one flat layout for the plan's
node, region, arm, binding, handler and action rows and the string table,
and answers web's queries over them in K. Copy it unchanged into your
`vendor/` (or list `../shared/plan_view.lsrk` among your sources) and
`from "plan_view.lsrk" import ...`. The host side is one function,
shared/adapter/plan_view.rs `view(&exact_plan::Plan) -> View`. It converts
rows and decides nothing; drop your own table builders for it. Pass
`view.nodes, view.regions, ...` in that order. facts/payloads.lsrk is the
worked example: it walks, looks up and reads literals only through these
functions.

| Rust | Shared K |
| --- | --- |
| `bindings::containing_node(plan, parent, arm)` | `web_view_containing_node(regions, arms, parent, arm)` |
| a node's path step (`containing_node(node.parent, node.arm)`) | `web_view_up(nodes, regions, arms, site)` |
| `props::binding(plan, site, id)` | `web_view_binding(nodes, bindings, site, 0, id)` |
| `plan.handler(id).event` (route inputs read as presses) | `web_view_event(handlers, inputs, id)` |
| first handler of a node for an event | `web_view_handler(nodes, handlers, inputs, site, event)` |
| `handler.args.len + k < actions[a].params.len` | `web_view_parameter(handlers, actions, h, k)` |
| `routes::split::literal_value` / `props::literal(..) == Some("x")` | `web_view_literal`, `web_view_prop_is` |
| `Plan::baked_arm`, `Plan::regions_at(..).next()` | `web_view_baked_arm`, `web_view_first_region` (baked ordinals and component flags from the host) |

Under each waiting group: the rows the plan view frees once the Rust
named in the row's notes is replaced by these calls, and the queries
that row makes today. No group is complete through this seam alone
unless its other seams (SEAMS.tsv) are closed too.

### facts

Adopted. payloads.lsrk reads only the shared view, and
address_payloads.rs is complete at rung 3 (cc64e6f6f7): the adapter fills
the view, passes event dispositions, list windows, baked arms and
component flags, and applies K's requests to the graph. The linked web
and routes-check suites fail only where stock fails, and skipping K at
any of its four entries fails routes-check (facts/research.md).
plan.rs (7 children and 7 baked-arm queries) and list_hint.rs (bindings
and literals) are next.

### derives

visit_writes.rs: 3 binding lookups, 2 handler reads, parameter counts and
a literal map onto web_view_binding, web_view_event, web_view_parameter
and web_view_literal. leaf_updates.rs: one children query
(web_view_first_region). derive.rs waits on expr-eval and
publication-files first.

### events

events.rs: the adapter's handler walks (`form`, `layout_pan`, `kinds`,
`menu_record`, `key_record`) read `p.handler(h).event` and
`p.action(a).params.len`. Pass the view and walk in K with
web_view_event and web_view_parameter. destructive.rs: one binding
lookup. focus.rs: one literal.

### nodes

idref.rs: the path walk (web_view_up) and 3 binding lookups. nodes.rs:
handler reads and a literal. props.rs: 5 binding lookups and a literal;
`props::binding` itself is web_view_binding.

### windows

list_window.rs: 7 binding lookups, 4 handler reads, 3 children queries
and a parameter count. height_drag.rs: containing_node and the path
walk, 2 binding lookups. grouped.rs: literals and a children query.
list_window_lazy.rs: one handler read. (windows is also held out of the
joined build for its stale vendor snapshots.)

### regions

regions.rs: handler reads and a baked arm. eligibility.rs: a baked arm.
name_guards.rs: a children query. literal_regions.rs: parameter counts.

### shapes, viewport, resources, records

shapes.rs: a handler read, a children query, a parameter count.
viewport_pointer.rs: a children query. resource_heading.rs: a children
query and a baked arm. provenance.rs: a baked arm.

### css (held from 335a4d45)

css/attributes.lsrk now imports `escape.lsrk` from styles, so joining
css pulls styles in as a peer, and styles is held
(support/printer.lsrk forks the motion declarations of
edits/vendor/motion/linked.lsrk: 9 conflicts at this merge). Css stays
out of the joined build until styles is lifted. Fix in styles: import
the motion declarations from the vendored motion module instead of
redeclaring them in printer.lsrk.

## Seams 2 and 3, 2026-12-16 (compiler 335a4d45, merge 7c0eb90c38)

SEAMS.tsv no longer lists rows that groups have since made complete
(route_locations.rs, styles.rs, diagnostic.rs, tx_patch.rs). Lines
waiting changed for json-value, census-maps, host-io, diagnostic and
style-parts.

### expr-eval (open): the body is web's expression printer

This seam is not a type to declare. It is one function family that 14
rows reach only through Rust. `expr::constant`, `expr::finite`,
`expr::collect`/`collect_with_sites`, `expr::lower`, `expr::expr` and
`expr::navigation_hints` all run `lower_checked` (expr.rs, about 950
lines of the 1,478). The submodules are expr_print, expr_calls,
expr_helpers, expr_alternatives, expr_finite and dataset.

`constant` returns the Entry value that `lower_checked` tracks alongside
the JavaScript it prints, and it returns `None` whenever lowering fails
anywhere in the code. That includes a LoadItem without a frame, an
unreached slot or a refused call. A K `constant` that matches Rust must
therefore reproduce the printer's refusals, not only its literal folding.
Only a full port of the printer can supply that: the expressions group
owns expr.rs, expr_print.rs and expr_script.rs, and lower owns the rest.
The lead does not publish a partial evaluator, because any case sent
back to Rust leaves each caller partial (R10). The value type belongs to
exact-plan (NEEDS.md, `Value`).

When expressions and lower publish the evaluator, its shared form is:
- `web_expr_constant(view..., code, frames, edit dst: Slice[u8]) -> i64`
  returning the value in exact-plan's canonical encoding (-1 for no
  constant);
- `web_expr_finite(..., edit dst)` returning the alternatives as
  consecutive encoded values. A K function parameter cannot cross a
  module (Update 6), so the `&mut FnMut(Value)` visitor becomes rows
  that the caller loops over;
- `web_expr_collect(..., edit js: Slice[u8], edit errors: Slice[u32])`.

The lead will move these into shared/ unchanged. The callers that wait
are listed by seam rows in SEAMS.tsv. Their uses today are:

| Caller | Rust call | Uses the answer as |
| --- | --- | --- |
| events destructive.rs | `constant(region.subject)`, `constant(binding.expr)` | When arm selection; `Bool(false)` test |
| events focus.rs | `constant(region.subject)` | When arm selection |
| windows grouped.rs | `constant` x5, `finite` x1 | arm selection (When Bool, Match Option), `"unset"`, display text |
| facts list_hint.rs | `constant` x2 | When arm selection, list length |
| windows height_drag.rs, bindings binding-styles.rs | `finite` | alternative CSS values |
| regions, lower, shapes, viewport, pages, bindings (12 rows) | `collect`/`lower`/`expr` | printed JavaScript and refusals |

Five of these callers share one arm-selection rule: a When subject
constant `Bool(b)` selects arm `!b`, and a Match subject constant
`Option(o)` selects arm `o.is_none()`. When the evaluator lands it
becomes one shared function over the encoded value.

### json-value (published by base): use base/006 json

serde_json's `Value`, its compact writer, its pretty writer and its
slice reader are already in K, in examples/exact3/base (json.lsrk, pull.lsrk,
number.lsrk, text.lsrk, radix.lsrk, fields.lsrk). base/README.md
reports 1,015,754 compact and pretty pairs against serde_json 1.0.157.
Web builds serde_json without `preserve_order` (`cargo tree -e features
-i serde_json` shows only default, std and raw_value), so a `Value`
object writes its keys sorted, as base_json does. Vendor those six files
unchanged; facts/vendor/base/006 equals base's current files. Then:

| Rust | K (base 006) |
| --- | --- |
| `serde_json::to_string(&json!({..}))`, `to_vec(&Value)` | write the document in any key order, then `base_json(s, edit tape, edit dst)` (sorted keys, last duplicate wins, serde's compact form) |
| `to_string_pretty(&Value)` | `base_json_pretty` |
| a string inside a document | `base_quote(s, edit dst)` |
| an f64 `Number` | `base_display(bits, single: false, json: true, edit dst)` |
| an integer `Number` | `base_digits(bits, is_signed, edit dst)` |
| `from_slice`/`from_str` into `Value` | `base_accept(s)`, then `base_pull(s, edit state)` events (JSON.md) |
| `#[derive(Serialize)]` struct to a string | write the fields in declaration order with base_quote and base_display; do not pass it through base_json, which sorts |

Rows and the serde they hold:
- records provenance.rs: the Provenance serde output (derive order).
- shapes shapes.rs: `groups: Vec<Vec<Value>>`, then `to_string`. Its
  `literal` parses `expr::expr` output, so it also waits on expr-eval.
- regions region_cold.rs: the settled stack value JSON.
- head.rs, region_drafts.rs, routes.rs, drawing.rs, drawing_layout.rs,
  binding-stops.rs, app_data_rust.rs: `from_slice` of host bytes and
  `json!` documents.
- shapes markup-row.rs: holds exact_plan `Value` projections, not serde.
  It waits on the `Value` entry in NEEDS.md, not on this seam.

No row becomes complete through this seam alone. Each still names other
Rust in its notes.

### active-walk (published by active): active/walk.lsrk and the code tables

`active::walk`, `active::access` and `active::resource_inputs` are the
active group's Rust. Its K, active/walk.lsrk, already replaces them in
active's own adapter, and the names are stable:
`web_active_walk(mode, wanted, router, data, roots, derives, resources,
ends, init, seeds, edit stack, edit dst)`,
`web_active_resource_inputs(row, args, pages, edit dst)` and
`web_active_handler_codes(body, args, edit dst)`. Mode 0 yields
instructions as 6 u64 words each (pc, op, three args, number bits).
Mode 1 yields the sorted first operands of one opcode (`access`). Mode
2 follows slot initializers.

What other groups lacked was the input tables in one form. The host
side is now shared/adapter/plan_view.rs `code(plan) -> Code`: `derives`,
`args`, `pages`, `resources` (7 words a row), `init` and `router`, with
spans packed by `pack(code)`. It converts rows only. To walk in K:
1. Call `web_active_resource_inputs` once per resource row and
   concatenate its spans into `resources`, with the running end in
   `ends`. active/oracle/adapter/walk.rs `run_walk` does this today in
   Rust, and it belongs in your K.
2. Call `web_active_walk` with `data` set to the plan's code bytes.

Importing `walk.lsrk` joins active as a peer. In a group check, list
`../active/walk.lsrk` and active's `vendor/plan/{types,entry,reader}.lsrk`
and `vendor/plan/code/{layout,decode}.lsrk` among your sources, as
facts lists ../shared.

| Group | Row | Rust replaced |
| --- | --- | --- |
| regions | regions/name_guards.rs | `active::walk(plan, vec![code])` |
| regions | regions/eligibility.rs | 4 walks, `access(LoadSlot)` and `resource_inputs` |
| expressions | dataset.rs | 2 walks |
| events | commands.rs | 2 walks and `access(StoreSlot)` |
| derives | leaf_updates.rs | the active reads it receives |

No row is complete through this seam alone. eligibility still takes
derive eligibility, URL, stack and control facts, and name_guards
still needs VM evaluation (the engine entry in NEEDS.md).

### publication-files (published): shared/file_map.lsrk

The publication file map, `BTreeMap<String, Vec<u8>>` (`Files` in
regions.rs and world_bundle.rs), now has a K form. The rows waiting are
the 22 partial rows whose Rust holds that map; SEAMS.tsv lists them. The
earlier keyword match also listed derive.rs, commands.rs, routes.rs and
admission.rs, but their `inputs` are sets of names or route inputs, not
files. EXPORTS.md has the functions. The storage is two borrowed arenas,
`Arena[WebFile]` rows in path order plus an `Arena[u8]` byte pool. Only
the root that owns them can lend them, and a Wasm export cannot take
them. A group therefore exports one root per operation that does three
things: it loads the host's flat list (`web_files_load`), edits the map
through the functions below, and stores it back (`web_files_store`,
sized by `web_files_stored_len`). The host converts with
shared/adapter/file_map.rs `flat` and `unflat`. To import:
`from "file_map.lsrk" import WebFile, web_files_...`. The join stages
shared/file_map.lsrk as a side module (oracle/join.py), so no group
copies it.

| Rust on `files` | K |
| --- | --- |
| `files.insert(path, bytes)` | `web_files_insert(edit index, edit bytes, path, content)` |
| `files.get(path)`, `contains_key` | `web_files_find` (then `web_files_content_is`, `_content_len`) |
| `files.get_mut(path)` + a string edit | `web_files_find`, then `web_files_splice(r, at, remove, insert)` |
| `files.remove(path)` | `web_files_remove` |
| `files.append(&mut other)`, `extend` | store `other` with `web_files_store`, then `web_files_load` |
| `name.ends_with(".html")`, `html.rfind("</body>")` | `web_files_path_ends_with`, `web_files_content_rfind` |
| iteration in key order | rows 0..`web_files_count` |

Per group:
- output: delivery.rs `attach_prepared` becomes one K root, given
  `web_delivery_attach_prepared`, which already edits one file. It
  inserts delivery.json and delivery.js, then for each row whose path
  ends with ".html" finds the last `</body>` and splices the tag. It
  still waits on exact-delivery's `DeliveryBootstrap` for `prepare`.
  output.rs and agent_manifest.rs also hold the map.
- regions: region_drafts.rs (3 inserts, `get_mut`, `append`) and
  regions.rs (`type Files`).
- split: regions/data_split.rs (`get_mut` of the split document,
  `append` of region files).
- draw: drawing.rs (`inputs` and `assets` maps, 3 inserts).
- modules: world_bundle.rs, modules.rs, modules/local.rs, world.rs and
  preview.rs.
- transaction: region_tx.rs and tx_lazy.rs. css: css_sheet.rs and
  motion.rs. pages: head.rs. records: build_record.rs. data:
  app_data_esm.rs. lower: witness.rs. facts: snapshot.rs. publication:
  lib.rs.

The map frees no row by itself. Each of these rows names other Rust as
well: delivery.rs names the bootstrap, and region_drafts.rs names
expression lowering.

### route-table and diagnostic (published by their owners)

Both seams are other crates' types, and each owner's K now exists
(NEEDS.md has the entries):
- route-table: examples/exact3/route, `route_run` and `route_again`
  (table.rs and lib.rs complete at rung 3). routing should replace
  `exact_route::Table` with `param_names` and `matches` x5 in
  route_requests.rs. regions should replace `matches_pattern` in
  literal_regions.rs. pages should replace `exact_route::canonical` x4
  in static_pages.rs, from route's location.lsrk. Vendor the files
  unchanged.
- diagnostic: examples/exact3/diag (`dg_new`, `dg_set`, `dg_append`,
  `dg_render`, `dg_range`). census, data, lower, pages and chunks build
  diagnostics through `diagnostic::refusal` and `Diagnostic::new`; the
  rows are listed in SEAMS.tsv.

### The remaining seams

| Seam | Owner of the K form | State |
| --- | --- | --- |
| census-maps | Not one type (8 rows, 5,979 lines). `Census` aggregates 92 fields owned across groups (drawings, worlds, modules, motion, media, list windows, route selectors, the compile session and others). Each moves with its owning group, and the session part with contract. | open |
| host-io | The host: file reads, tool runs and process status stay host primitives. K should only request them, as active/build.lsrk does for Cargo. | open, boundary |
| js-ast, brotli, wasm-parse | External crates (Oxc, Brotli, wasmparser) with no Exact3 owner. NEEDS.md, External crates. | open |
| engine | exact-core-engine (core-engine is partial at rung 2). exact-core-eval is complete at rung 3. | open, owner partial |
| contract-session | contract (`SourceMap` via contract/cli `cli_source_map_*`; `CompileSession` not yet). | open |
| version-sets, world-state | Group-internal storage (bindings.rs; world.rs and preview.rs). One group reads it, so it is the group's own K, not a shared type. | open |
| write-graph, style-parts | Web types that cross two groups: visit_writes' `Graph` (derives with facts' address_check.rs) and the `Parts` of styles (bindings with viewport). They are next for shared/. derives' graph.lsrk already holds the Graph in K, but visit_writes.rs also takes finite values from Rust (`expr::finite`, the expr-eval seam). Moving the Graph into shared/ alone would therefore free neither row. | open |

### Rows outside the seams (recount at 7602c1a53b)

The merge freed no SEAMS row. All 85 rows it listed are still partial.
A recount found 28 partial rows in no seam. The notes of five of them
name a seam's type, so SEAMS.tsv now lists them under it:

| Row | Lines | Seams |
| --- | ---: | --- |
| web/src/active.rs | 1,029 | census-maps |
| web/src/mutation.rs | 1,500 | census-maps |
| web/src/live_replies.rs | 183 | census-maps, contract-session |
| web/src/tokens.rs | 1,110 | contract-session, host-io, json-value |
| web/src/output_measure.rs | 116 | host-io, brotli |

With these, 90 of the 113 partial rows (50,595 lines) wait on at least
one seam, and census-maps moved ahead of active-walk.

The other 23 rows (14,857 lines) wait on no type that crosses groups:
- 17 are test rows: control_differential, form, omitted, shadow, draft,
  events, nodes_tests, regressions_tests, pinned_modules, products,
  app_imports, llp1184_web_p2, the three saves files, output_tests and
  delivery. They are partial because of missing browser recordings,
  stock failures, or candidate runs that have not finished.
- 6 are source rows: projection, app_data_rust_plan, build_entry,
  embed_build, activation_cache and tx_opt. They keep settlement,
  producer orchestration or provider outputs in Rust inside their own
  group.

The owning groups finish these rows. No shared form frees them.

## Joined build at a83fc42a5e (compiler 335a4d45), 2026-12-16

Five groups are held (oracle/held.tsv): styles, windows, modules and
history as before, and css, which now imports styles/escape.lsrk. The
other 37 landed groups join with shared/ (a peer through facts' import)
into one unit. It verifies and builds with Lean on native64 and wasm32:
25,219 approved sites and 15,578 residual run-time checks on each.
1,088 `pub fn web_*` are exported, and the 189 embed calls pass on the
3,030,278-byte Wasm module. `./check.sh joined` exits 1 only for the
five holds.

## Joined build at 7c0eb90c38 (compiler 335a4d45), 2026-12-16

With styles, windows, modules, history and css held, the other 37 landed
groups joined with shared/. history also joined as a peer, because a
joined group imports one of its files. The unit verified and built with
Lean: native64 had 35,619 approved sites and 16,355 residual; wasm32 had
35,660 and 16,314. 1,453 `pub fn web_*` were exported, and the 189 embed
calls passed on the 4,210,166-byte Wasm module.

The first run after the merge failed. nodes/bytes.lsrk imports
`web_assets_url_for` from "images.lsrk", the name nodes' own check gives
images' bytes.lsrk and paths.lsrk. The join instead found contract's
unrelated images.lsrk under images/vendor, and verify stopped with
LSR0203 and LSR0102. oracle/join.py now treats an import as satisfied
when the unit already declares every imported name.

### Holds after this merge

Assembling each held group with the joined set found:
- styles, modules, history and css now assemble with no conflicting
  declaration. styles qualified its private motion closure, modules
  changed preview.lsrk, and history and css follow from those.
- windows now vendors color/math.lsrk unchanged from
  examples/exact3/color. It conflicts only with **motion**:
  motion/transitions.lsrk declares color_exp, color_log, color_pow,
  color_cbrt, color_atan2 and color_sincos under the color crate's names.
  Their bodies differ: they call base libm (`base_pow` and others).

No landed group is held any more. motion is web/motion, a crate
outside web's 342-file inventory and not a GROUPS.tsv group, so the
motion row that briefly sat in oracle/held.tsv held nothing. The file is
back to its header.

### motion (web/motion, not joined)

The conflict appears only if web/motion is ever joined with windows.
To make that possible, rename the six private functions in transitions.lsrk
with the group's prefix (`web_motion_color_pow` and the others) and call
them by those names, or import color's math.lsrk unchanged, as windows
does. A declaration that uses another crate's name must be that crate's
text. The exact failure was `windows/vendor/color/math.lsrk: color_pow
differs from motion/transitions.lsrk`, 6 conflicts in all.

## Joined build at 7602c1a53b (compiler 3214567e), 2026-12-16

This is the merge of origin/port/exact3 that brought compiler 3214567e
("Run every requested test file and distinguish incomplete batches from
failed cases"). COMPILER.md still ends at Update 6. `./check.sh joined`
exits 0. No group is held. All 42 landed groups and shared/ (a peer
through facts' import) form one unit, which verifies and builds with
Lean. On native64 and on wasm32 that gives 43,325 approved sites and
18,877 residual run-time checks. 1,787 `pub fn web_*` are exported on
both targets, and the 189 embed calls pass on the 5,049,563-byte Wasm
module. The checks are inventory 0, interfaces 0 and joined 0, with no
failures. The log is `$CARGO_TARGET_DIR/logs/joined-7602c1a53b.json`.

shared/file_map.lsrk is not in this unit. No group imports it yet, and
join.py stages a shared file outside shared/order only as a side module
for an importer. Its own check (shared/check.sh) verifies and runs it on
both targets.

## Seams under Update 7 (compiler 3214567e), 2026-12-16

### style-parts (published): shared/style_parts.lsrk

`Parts` now has a K form (EXPORTS.md). Vendor `../shared/style_parts.lsrk`
and `../shared/file_map.lsrk` unchanged, or list them as sources. Then
`from "style_parts.lsrk" import ...`.

**bindings** (web/src/binding-styles.rs, 306 lines, partial). `Site::binding`
fills `Parts`. Replace each field write with its K call:

| Rust in binding-styles.rs | K |
| --- | --- |
| `live_styles.push((b.id, css_expr))` (lines 167, 230, 299) | `web_style_add_live(edit css:, edit bytes:, style: b.id, text:)` |
| `declared.set(style)` (174, 282) | `web_style_declare(edit declared:, style:)` |
| `*link_ink = Some(ink.clone()); styles.push(ink)` (195-196) | `web_style_set_link(...)`, then `web_style_add_static(...)` |
| `tokens.insert(style.name(), value)` (252) | `web_style_token(edit tokens:, edit bytes:, name:, value:)` |
| `paint_parts.push((id, styles.len())); styles.push(css)` (295-297) | `web_style_paint(edit paint:, css:, site: id)`, then `web_style_add_static(...)` |
| `link_color_fallback` reading `link_ink` | `web_style_link_row(css:)` and `web_style_text_is` |

The row stays partial for finite leaf lowering (the expr-eval seam), not
for `Parts`.

**resources** (web/src/resource.rs). Lines 273-360 create `Parts` and
push the default and base CSS (`web_style_add_static`), and line 360
reads `static_css.len()` (`web_style_static_count`). Line 566 takes the
`Parts` apart. Read it through the row functions, or cross to Rust once
with `web_style_store` and shared/adapter/style_parts.rs `unflat` and
`split`. `mark(..., declared)` takes the same mask words.

**viewport** (web/src/viewport_pointer.rs, 515 lines). This row was listed
under style-parts, but its notes name the style patch bridge
(`styles::declaration` and the printer), which the styles group owns,
not `Parts`. `Parts` frees nothing there.

Evidence is in shared/evidence.json (style_parts.lsrk: Lean on both
targets, 8 tests on the three arms and on Wasm, 17 seeded faults). No
row is freed by this seam on its own.

### facts under Update 7

- web/src/baked_arms.rs is complete at rung 3 through
  facts/oracle/adapter/baked_arms.rs, and web/tests/baked_arrangement.rs
  is replayed at rung 3 (facts/research.md, "Baked arms at rung 3").
- list_maximum.rs is served from K in the linked tree, but stays at
  rung 2: skipping K at runtime, helpers, contains or visit fails no
  suite test.
- list_hint.rs still needs its literal pixel parsing in K and the styles
  printer.
- plan.rs and snapshot.rs wait on the engine, and address_check.rs on
  visit_writes and provenance.

facts therefore stays `lead`. Its remaining rows wait on seams other
groups own.

### exact-plan `Value`

`Value` is now marked published by its owner in NEEDS.md (plan/values,
rung 3). expr-eval stays open only for web's printer.

## Decisions of the merge at a870f792e8 (07:49 CET), 2026-12-16

`./check.sh build` now exists (oracle/build.py): it assembles every
landed group as `./check.sh joined` does, verifies with Lean and builds
native64 and wasm32, with no test and no Rust build. At a870f792e8 the
join stopped on ten conflicting declarations, which controls, records,
regions, viewport and projection all reported. Nine are fixed in the
lead's join; one needs history.

### bindings, routing, regions (rt* conflicts): fixed in the join, no change needed

`routing/vendor/route/routing_route.lsrk` (and regions' identical
`region_route.lsrk`) is the route owner's current K. bindings joins
`engine/core-eval` unchanged, and core-eval carries its own older
private copy of route's codec and location (rtQuoted, rtParse,
rtComponent, rtSegment, rtSearch, rtFragment, rtCanonical, rtIncoming,
rtProtocol). Both groups followed the vendor rule. The fault was the
join: it pulls routing's whole module into the unit because the module
imports `text.lsrk`, which bindings joins, and then the two private
helper sets share one namespace. oracle/join.py now renames a private
declaration of such a module (with every private declaration of that
module that reaches it) inside that one file, under a tag of the file's
bytes. In each group's own check that module boundary already makes them
private. Identical modules share the tag and one copy. A `pub` name with
two bodies is still a conflict. Keep vendoring unchanged files.

### history: rename web_split_stack, web_split_columns, web_split_modal

Failure (oracle/join.py at a870f792e8):
`split/selector.lsrk: web_split_stack differs from history/route_split_cold.lsrk`.
`web_split_*` is the split group's name (PLAN.md: include the group
name). history's port of `web/src/route_split.rs` declares
`pub fn web_split_stack`, `web_split_columns` and `web_split_modal` in
route_split_cold.lsrk. Rename the three to `web_history_split_stack`,
`web_history_split_columns` and `web_history_split_modal`, with their
callers in history/oracle/adapter/bodies.rs and history/oracle/extra.lsrk.
The lead built the whole crate with exactly this rename applied in a
scratch copy (see "Joined build" below). split keeps its private helper.

### chunks, lower, derives: rows leave the diagnostic seam (accepted)

web/src/chunk_closure.rs, witness.rs and visit_writes.rs contain no
`Diagnostic`, `diagnostic::` or `exact_diag` (grep of the pin). They
return plain String errors or Oxc's diagnostics. SEAMS.tsv and NEEDS.md
drop them from `diagnostic` (now 5 rows, 1,605 lines). chunk_closure.rs
stays on js-ast. The plain-message operation derives and lower describe
is not a shared type: keep it in your group's K (web_derives_failure,
web_lower_review), byte for byte.

### active: make walk.lsrk importable on its own

bindings, events, expressions, regions, resources and lower import
`active/walk.lsrk`. Its last two queries call the private
`web_active_index` in auth.lsrk without an import, so walk.lsrk is not a
module on its own, and every importer stages auth.lsrk beside it. Move
`web_active_index` into walk.lsrk as `pub fn web_active_index` and import
it in auth.lsrk (`from "walk.lsrk" import web_active_index`). Same body,
same name. Until active does, the recipe for a partial join is: a group
that imports walk.lsrk takes the whole active group as a peer
(oracle/join.py `peers` already does this). Stage the importer's own
order so `base/007/json.lsrk` precedes active's `vendor/markdown/json.lsrk`.

### events: the active store's cutpoint failures

events reports that web_active_live_binding, web_active_project,
web_active_intersects, web_active_prepare_view and WebActiveStore.project
fail cutpoint checks on 3214567e with active alone. In the whole unit
they certify: the joined build below verifies with Lean on both targets.
The failure is in the partial assembly (active and its peers without the
rest), so it blocks only partial checks. active should reproduce it with
`python3 -B repro/active_control.py` from events and fix it in its own
check. The lead does not edit active's K.

### shapes: PlanBytes declared twice (owner's change, NEEDS.md)

The plan owner's own reader (`plan/types.lsrk`, vendored unchanged by
twelve groups as `vendor/plan/types.lsrk`) declares a private
`record PlanBytes`, and its `plan/shared/records.lsrk` declares
`pub record PlanBytes` with the same two u32 fields. One unit cannot hold
both. The plan owner fixes this by importing PlanBytes in types.lsrk from
shared/records.lsrk. It is recorded in NEEDS.md and in BLOCKERS.md
Friction. Until then shapes keeps its second native module for
row/project.lsrk. Do not fork the vendored types.lsrk.

### census, data: diagnostic transport

Vendor the diag owner's runtime unchanged and import it
(`from "dg_owner.lsrk" import dg_run`). The join stages an imported
vendor file as one side module and refuses two different copies of the
same basename, so every group that imports it must vendor the same
bytes. Chunked transport above u32::MAX is declined (see "Sizes").

### Plan view, version 2: accepted columns

These requests are plain columns of `exact_plan::Plan`, and two or more
groups need each of them. The lead adds them to shared/plan_view.lsrk
and shared/adapter/plan_view.rs as new tables. The existing tables keep
their layouts. EXPORTS.md will give the words.

| Table | Words | Asked by |
| --- | --- | --- |
| node surface | per node: surface id or NONE | draw, viewport, regions, shapes |
| surfaces | name string id, first argument, argument count (argument code spans) | draw |
| routes | name string id, pattern string id, notfound bit, RenderPolicy tag | routing, split, pages, regions |
| derive facts | owner arm or NONE, unsettled bit | split, viewport, css, mutation |
| timers | gate, key and action ids | viewport, mutation, regions |
| component uses | parent, arm, argument start and count, frame use id, action target and curried range | mutation, regions |
| mutation then ids, action argument ranges | per mutation and per action | viewport, mutation |
| route arm | per region: Plan::route_arm or NONE | mutation, resources |

Not plan columns, so not in the view: evaluated values, lowered
expressions, finite alternatives, scoped constants, default-scope
strings (expr-eval: expressions group); census flags, selections and
view functions (census-maps); type, field and variant names (the plan
owner's type tables, NEEDS.md); per-plan caches (keep them inside the
consuming group).

### lower, expressions: expression handles

WebExprArgs (start, count into a one-based WebExpr handle stream),
WebExprEntry and web_expr_lower_checked_owner belong to the expr-eval
seam. The expressions group owns the evaluator and publishes the
operations. The lead adds the WebExprArgs record to shared/ when
expressions confirms the stream layout in its NOTES. types.lsrk stays
frozen.

### design, regions, pages: JSON reader requests

A typed non-recursive event sink with exact f64 bits, serde's line and
column for malformed `Vec<Value>`, and the typed Vec visitor's wrong-root
wording belong to base's json-value (NEEDS.md). The host keeps those
error paths until base publishes them.

### Sizes (pages, output, surfaces, census): declined for now

Slice lengths are u32 on both targets (Update 6). The shared map, spans
and flat carriers stay u32. No test in the pinned suites crosses
4 GiB. Inputs that do keep the host's refusal. Recorded as friction.

### publication, transaction, output: map performance and lifetime

A bulk load for unsorted producers, a suffix append, and an index kept
alive across host calls are performance requests. They are deferred
until a measured workload shows the cost (CLAUDE.md, the optimisation
pass). The receipt, staging and installed-path state of output.rs is
output's own K, not a shared type.

### mutation, resources: baked branch and route ordinal

`web_baked_branch(subject, data, derives)` (facts/baked_arms.lsrk) is
public, and baked_arms.rs is complete at rung 3. Call it for each When
region's subject: -1 is no baked branch (None), 0 the true arm, 1 the false arm. The settled
route arm with the sparse unmatched-name guard is `Plan::route_arm`
(web/src/plan.rs:530). Plan-view version 2 adds it as a per-region word:
the arm, or NONE.

### No request: controls, records, sources, modules, transaction

Nothing to decide beyond the conflicts above.

### Joined build (scratch copy with history's rename), 2026-12-16 08:09 CET

The tree at bbad358c7f, with only the history rename above applied in a
copy under `$CARGO_TARGET_DIR` and an empty Laser cache, ran
`python3 -B oracle/build.py`. All 42 landed groups, none held, joined.
native64 and wasm32 each verified and built with Lean: 49,475 approved
sites and 21,542 residual run-time checks. native64 took 777 s, wasm32
737 s, side by side: 13 min 0 s wall clock at a load average of 100 to
200. On the branch itself `./check.sh build` stops at history's conflict
until history renames.

At 08:31, with oracle_turns (its `order` file) added, the same scratch
copy joined 43 groups, none held. Both targets verified and built with
Lean: 49,701 approved and 21,598 residual each. native64 took 716 s and
wasm32 690 s, for 12 min 1 s wall clock.

### Plan view version 2 (published): shared/plan_view_more.lsrk

The accepted columns are published. Layouts are at the top of the file,
functions in EXPORTS.md. The host fills them with
shared/adapter/plan_view.rs `more(plan)`. Vendor plan_view.lsrk with it,
because it imports `web_view_baked_arm`. Per group:

| Group | Use |
| --- | --- |
| draw (drawing.rs) | `surface`, `surfaces`, `surface_args`; argument expressions are code spans in the plan's pool. |
| routing, split, pages, regions | `routes` (name and pattern strings, parent, tab, notfound, render, activate, paint) and `web_view_route_named`. |
| split, viewport, css, mutation | `derives`: owner arm and unsettled bit. |
| viewport, mutation, regions | `timers`: action, gate and key spans; `mutations`: slot, then, refreshes, mode. |
| mutation, regions | `uses`, `use_frames`, `use_actions` and `web_view_next_use` (Plan::uses_at). |
| viewport, resources | `web_view_next_region` lists every region child (Plan::children), not only the first. |
| mutation, resources | `route_arm` per region, built with `baked(n, ...)` from web's Plan::route_arm. |

Evidence (shared/evidence.json): Lean 135 approved, 15 residual on each
target; 9 tests on three native arms and on Wasm; 18 seeded faults
refused. The plan owner's typed tables (`plan/shared/tables.lsrk`,
`plan_<t>_read`) hold the same rows. A group may read them instead once
the plan owner's reader imports its shared records (PlanBytes above).

## Decisions of the merge at 7dad70e7d6 (09:49 CET), 2026-12-16

origin/port/exact3 2eb275736a merged cleanly. 18 groups changed their
K, checks or notes: events, bindings, shapes, publication, draw, census,
split, history, chunks, active, nodes, modules, surfaces, viewport,
output, routespec, controls and projection. Assembly of all 43 groups,
none held, stops at one conflict:

    1 conflicting declarations, first: split/selector.lsrk:
    web_split_stack differs from history/route_split_cold.lsrk

### history: rename the three `web_split_*` exports (still open)

history/route_split_cold.lsrk still declares `pub fn web_split_stack`
(line 4), `web_split_columns` (line 58) and `web_split_modal` (line 101),
the split group's names. Rename them `web_history_split_stack`,
`web_history_split_columns` and `web_history_split_modal`, with their
callers in history/oracle/adapter/bodies.rs, history/oracle/extra.lsrk
and history/oracle/generated.rs. This is the only fault left in
`./check.sh build` on the integration branch. The lead's scratch copy
with this rename joins all 43 groups and builds both targets.

### bindings, chunks, events, nodes: the route `rt*` conflicts (resolved)

The nine route helpers (`rtQuoted`, `rtParse`, ...) no longer conflict.
Since 3c4c373070 the join renames a whole-module vendor's private
declarations when another copy differs (oracle/join.py
`private_names`). routing, regions and bindings need not change their
route snapshots for the joined build.

### draw, output, split: shared/file_map.lsrk in the joined unit (done)

The join stages every shared/*.lsrk outside shared/order that a group
imports as a side module, as it does vendored modules (oracle/join.py,
before the importer loop). draw, output and split need nothing more.

### draw: arena write past its length (compiler)

Reproduced on 3214567e with a one-function file. Pilot traps; native -O3
and ASan/UBSan write past the arena and return. It is recorded under
`## Friction` in BLOCKERS.md for the compiler owner. draw changes
nothing.

### census: ordered key spans and a cache by handle (stays in census)

`web_census_heads` and `web_census_entries` are census's own functions
and already give the order. A shared K cache that holds rows by handle
for a publication's lifetime waits for a second group to need it. That
lifetime is publication's to define. There is no shared change now.

### events, records: one `base_quote`

events reports that records' staging (`stage_records`) writes a
names.lsrk that inlines `base_quote`, which records/vendor/base/json.lsrk
already exports. records: import `base_quote` from the vendored json.lsrk
in the staged module instead of inlining it. The join drops identical
declarations, so this is not a build fault today, only a duplicate each
consumer must check.

### nodes: id_text, finite and origin chains (expressions, lower)

`id_text` on the unselected plan, `finite` on the selected scope, and an
authored origin chain per site are the expression evaluator's outputs
(the expr-eval seam: expressions and lower). They are not shared types.
nodes waits on those groups.

### publication: compiler session and frame helpers

The generation-bound compiler, cache and output completion belong to
the contract crate's `CompileSession` (NEEDS.md, contract) and the
engine. They are not a web shared type. Shared exports for indexing
borrowed frames and merging sorted spans will be published when a second
group asks, as publication suggests.

### shapes: userinfo in the URL join (base)

Rust admits `mailto://user@example.com/` at the markup base, and the
fetch parser's authority check refuses it. The URL parser is base's;
this goes to the base owner with shapes' repro (repro/fetch/authority.lsrk,
repro/url.rs). The group-check join note (controls, hooks, events and
active with shapes) needs nothing from the lead: the combined join
includes every group.

### split, projection: no request

split's extra dependencies (events, controls, hooks) are in the full
join already. GROUPS.tsv `needs` stays as published. projection reports
a checked subset only.

### oracle_turns (lead), 2026-12-16

The lead took oracle_turns (cabfd6eedb) after a fetch showed no
directory or lane for it. Its commit message overstated the users: an
exact count of the pinned tests finds support/core_engine.rs in 24 test
files (not 30) and support/collections.rs in 1 (not 27). The first count
also matched `exact_core_engine::` and `std::collections::`. oracle_scope's
modules have at most two users, so the choice stands.

First slice: oracle_turns/support.lsrk ports script_bytes.rs (inline
script bodies and `script_failures`; Brotli stays with the host) and
collections.rs (`unpublished` with `Path` equality by components, and
`port`). No group needs to change anything for it. Its names are
`web_turns_*`.

Second slice (2026-12-16, 09:00 CET): routes.rs `sensitive` (with `prop`
and `ops`) is oracle_turns/sensitive.lsrk, and `visit_frame` and
`kept_controls` are oracle_turns/kept.lsrk. Both read shared/plan_view.lsrk's
tables. kept.lsrk also takes each slot's owner arm and the router slot
as host inputs, because plan view has no slot table. No group needs to
change anything. A group that needs the visit-owned editors (history)
can import `web_turns_kept_controls` and `web_turns_visit_frame` from
kept.lsrk instead of porting them again. derives/visit.lsrk already
ports the same password and autofill-token test for visit_writes.rs,
which the Rust also keeps twice. Both stay as they are: the derives copy
also validates UTF-8, and plan strings need no such check.
