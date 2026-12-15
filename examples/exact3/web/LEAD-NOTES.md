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
