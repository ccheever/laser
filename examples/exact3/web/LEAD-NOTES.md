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

### The other 39 groups

With styles, windows and modules held (oracle/held.tsv), the other 39
landed groups join into one unit of about 50,000 lines. It verifies and
builds with Lean for native64 and wasm32 (20,277 approved sites and
11,443 residual run-time checks on each target). Every `pub fn web_*` of
each group is exported from the native archive and from the Wasm module,
and the 189 embed calls pass on the 2.46 MB Wasm module. A hold is lifted
in the merge after the group's fix lands; `./check.sh joined` reports it
as a failure until then.
