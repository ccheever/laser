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

## Joined build at a83fc42a5e (compiler 335a4d45), 2026-12-16

Five groups are held (oracle/held.tsv): styles, windows, modules and
history as before, and css, which now imports styles/escape.lsrk. The
other 37 landed groups join with shared/ (a peer through facts' import)
into one unit. It verifies and builds with Lean on native64 and wasm32:
25,219 approved sites and 15,578 residual run-time checks on each.
1,088 `pub fn web_*` are exported, and the 189 embed calls pass on the
3,030,278-byte Wasm module. `./check.sh joined` exits 1 only for the
five holds.

