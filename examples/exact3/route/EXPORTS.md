# Shared K route interfaces

## Consumer index

Vendor the single `route.lsrk` produced by [shared/join.sh](shared/join.sh).
It includes [shared/route_table.lsrk](shared/route_table.lsrk). The public
record layouts and operation names below are fixed.

| Consumer | Interface | Where to start |
|---|---|---|
| [web](../web/NEEDS.md) · `route-table` | `Table` and `PatternIndex` | [Publish once and match URLs](#table-and-patternindex-for-web) |
| [engine/core-engine](../engine/core-engine/NEEDS.md) · `exact-core-plan` | Navigation, restore validation and route projection for the session owner | [Engine integration](#engine-integration) |
| contract/types | Checked `RouteTable` and `RouteDeclaration` loans | [Typed builder and read operations](#checked-table-for-contracttypes) |

## Checked Table for contract/types

Vendor [shared/route_table.lsrk](shared/route_table.lsrk) unchanged with the
route implementation. This file adds two public records and read operations
to the existing arena. It uses the same declaration rows, name index and
parameter lists as the matcher. The names, field order, field types and ID
conventions below are fixed.

**Existing typed builder.** In the route graph that already supplies
`rtTable` and `rtCheck`, append the shared file with the graph's indentation.
In `contract/types`, keep the result of `ct_routes_build` after checking its
status. Call `route_table_check(t: t, edit h: h)` in place of the final
`rtCheck`. Zero publishes that table, a nonzero error offset preserves
the ordinary check error, and `0xffffffff` means no publication is possible
with this loan. Use a fresh region for another build. Complete any domain
edits before constructing the table. Never change published rows.

**New consumers.** Run the following in the route crate. The output
`route.lsrk` is a self-contained K module, including the public records,
the runner and both matching entry points. Copy it next to the importer.
No Rust checkout is needed.

```bash
ROUTE_WORK="$CARGO_TARGET_DIR/route-shared" bash shared/join.sh
```

The join uses [oracle/join.sh](oracle/join.sh) and the checked-in K sources.
An example importer is [oracle/shared_import.lsrk](oracle/shared_import.lsrk).
For a JSON caller, use `route_run` with `op="publish"` and `checked=true`
or `indexed=true`. Require a nonzero byte count and a successful borrow.
An unchecked `pattern_index` alone does not certify the table.

### Borrow and lifetime

Call `route_table_borrow(h)`. A zero handle indicates no checked table.
Keep the returned record and the immutable prefix `h[0..<table.words]`
together across shape construction and publication. The caller owns this
storage. Reads take a shared slice, never allocate and never increment
work counters. Drop all views and text offsets before releasing or reusing
the region. The image must come from the same successful publication.
Offsets and records are process-local loans, unsuitable for untrusted
input or persistence.

| Record | Fields in order |
|---|---|
| `RouteTable` | `handle, words, routes, params, pattern_index, fallback` all u32 |
| `RouteDeclaration` | `id, name, pattern, parent` u32, `tab, notfound` bool, `params` u32 |

A route ID is its zero-based declaration position. A parameter ID is the
zero-based position of its first occurrence in declaration and pattern
order, excluding fallback rows. Repeated parameters share an ID. Missing
IDs, absent parent and absent fallback use `0xffffffff`. Text offsets and
the optional index handle use zero for absence. A valid empty string has
a nonzero offset and length zero.

| Operation | Result |
|---|---|
| `route_table_declaration(table, id, h)` | Iterate from zero to `table.routes` exclusive. Invalid rows return a declaration with a missing ID. The row's `params` is its local count. |
| `route_table_route_id(table, name, h)` | Search the existing sorted name index by UTF-8 bytes. Returns the declaration ID, including for a named fallback. |
| `route_table_param_id(table, name, h)` | Find a global parameter ID by exact UTF-8 name without the colon. |
| `route_table_param_name(table, id, h)` | Iterate to `table.params` exclusive to get name offsets in first-use order. |
| `route_table_param_at(table, route, position, h)` | Map a zero-based local parameter position to a global ID. An invalid row or position returns the missing ID. |
| `route_table_text_len(table, text, h)` | UTF-8 byte length of a borrowed name or pattern. |
| `route_table_text(table, text, h, edit dst)` | Copy exactly that many bytes. Missing text or short output returns `0xffffffff` and writes nothing. |

## Table and PatternIndex for web

Vendor the same joined `route.lsrk`. [api.lsrk](api.lsrk) exports
`route_run` and [runner.lsrk](runner.lsrk) exports `route_again`. Publish
once with `indexed=true` for a checked index or `pattern_index=true` for
an unchecked one. Retain the successful prefix through `h[4]` exclusive.
Lend a fresh writable copy with spare space to each `route_again` call.
The published index is reused.

| Web call | K entry | Request |
|---|---|---|
| `Table::param_names` | `route_again` | `{"op":"names"}` |
| `Table::matches` | `route_again` | `{"op":"match","arg":"/p/7"}` |
| `Table::matches_pattern` | `route_again` | `{"op":"pattern","arg":"/p/7"}` |
| `PatternIndex::lookup` | `route_again` | `{"op":"lookup","arg":"/p/7"}` |
| `canonical` | `route_run` with a separate workspace | `{"op":"canonical","arg":"/p/../p/7?x=1#part"}` |

For a single call, `route_run` accepts
`op="lookup"`, a table and a URL in `arg`. It builds the same pattern index
even when the table has not been checked. For example, a second route
with pattern `/x/../a` matches `/a` at row 1. A checked publication would
reject this declaration. `lookup` returns a row ID or null, excluding
fallback. `pattern` returns a name and decoded parameters or null. `match`
includes fallback. `names` lists parameters, and `canonical` runs through
`route_run`. The publication result is the fallback ID or null. See the
[call protocol](README.md#call-protocol) for ownership and failures.

## Engine integration

The [engine request](../engine/core-engine/NEEDS.md) names
`exact-core-plan::Session`. Its action dispatch, journal, measurement,
settlement and ordered reader rows belong to
[core-plan](../engine/core-plan/EXPORTS.md). This crate supplies the route
part through the same joined `route.lsrk`. Publish with `indexed=true`.
Pass a fresh copy of the published prefix to `route_again` for each call.
The prefix holds the table and index. Carry the router separately.

1. Send `run` with `steps` and an optional starting `router`. Each step
   returns a pair of router and optional refusal. The session owner
   decides when to commit the returned router.
2. Send `validate` with a restored `router`. A JSON null means success.
3. Send `project` with that router, viewport and presentation inputs.
   To reuse its visit rows, pass result element zero as `projected` in
   a `layout` request. See [the tuple definitions](oracle/projection.rs).

The engine and session owner supply data, input, publication and drawing.
The separate `exact-core-route::Routes` boot and reply loans belong to
[core-route](../engine/core-route/).
