# Derives handoff

## For the lead

**derive.rs (767 lines).** The shared Code tables now feed resource
expansion and active walks in K. The node view has no derive body
closure. For expr-eval we still need a generation-scoped resolver for
(plan, derive id, lexical scope) yielding either the first diagnostic
or the owner, shift, argument spans, captured route locals, lowered
expression and call class. For publication we need to look up and
insert a definition by owner and derive id and record its helper
dependencies in the same generation. The published file map holds
output paths and contents. It has no operation on those definition
cells or on the BodyChecks read and candidate cells.


**visit_writes.rs (733 lines).** The published view resolves the property
and literal, handler and parameter queries. Its code pool does not
evaluate a binding under a live site scope. Please expose a finite
alternative visitor that accepts a site and binding, preserves the
first lowering error and can stop on one match. The write-graph seam
still needs per-action capture vertices, the mapping from a lexical
site to its parent frame, and ordered application of expression
attachment requests. Those remain Rust.

The pinned file returns plain String errors. It creates no Diagnostic
object. The listed dg_new, dg_set, dg_append, dg_render and dg_range in
diag are private functions, and dg_run renders a different wire format.
For a shared diagnostic import we need a public byte-preserving plain
message operation that returns the unformatted Result text, with no
source label or trailing newline. In the meantime web_derives_failure
emits the three literal refusals, including the facts attachment failure.
Rust still forwards the other providers' error strings.

**leaf_updates.rs (338 lines).** The K join now derives resource spans
and end offsets with web_active_resource_inputs, consumes the packed
code in web_active_walk, and selects child nodes, virtualized bindings
and regions using the shared view. For the remaining row, please expose
a publication-scoped owner for the writable and selected masks, a walk
of the expanded binding and drawing codes keyed by site, the release's
component-use and reply action roots, and the control provider's
needs_control result for each site. The current raw tables omit
those publication facts.

Use the published order file. The standalone core imports WebSpan, base_validate
and base_compare. The linked sources also use the published plan view. The expressions join in oracle/join.py includes the
same base comparison declaration when the byte reader already provides
the other text routines. Keep one copy in the combined module.

The bindings repro asks for a call by opaque plan and scope indexes.
WebPlan and WebScope expose no backing owner to resolve either index.
Please add the following parallel record for a frozen call site once the
publication owner can lend its table. The site key is (plan, id, scope)
in a single publication generation. values names a WebSpan over the
comma-separated lexical values, or zero when the site has none.
The first refusal stays with the expression owner.

```
pub record WebDeriveCall:
	plan: u32
	id: u32
	scope: u32
	flags: u32
	shift: u32
	field: u32
	values: u32
	diagnostic: u32
```

No existing row changes. Until then bindings can call the actual writer
with the resolved fields as shown below. A shared record alone cannot
resolve a handle or supply a missing body.

## For bindings

* web_derives_call(id, flags, shift, field, values, edit dst) writes the
  invocation. Bit values are 1 arm owner, 2 joined routes, 4 indexed,
  8 root constant, 16 page projection. Pass owner.shift as shift,
  or the resource id for a projection. Resolve the lexical owner first
  and propagate its refusal. Page projections bypass that lookup.
* web_derives_resource(op, id, paged, edit dst) takes opcode 8 for a
  version input. The other admitted opcodes are 43, 44, 45, 50, 51, 52.
  The expression provider owns current and more-page fields.
* web_derives_checks(1, flags, ops) tests string checks over the active
  walk. Each triple is opcode, operand or number bits, call class
  (0 total, 1 refuses, 2 list work). Flag values 16 and 32 indicate
  lower failure and nonempty checks. web_derives_validates takes the
  route and body facts specified in checks.lsrk.
* web_derives_pending takes one scheduling operation at a time. Lend
  zeroed storage with three header words, three words per bucket and
  two per stack entry. Allow one bucket per distinct body including
  the root, with spare buckets for fast lookup. Keep bucket count fixed.
  On -1 grow only the tail and retry. On -3 discard the walk. Do not
  retain it after an error or across plan generations.
* web_derives_leaf_reads accepts duplicate or unordered reads from
  multiple access rows. Lend the slot mask and ascending resource
  ids. K returns the count of unique resource positions in slot order.
  Short output gives -1 and a selected read missing from resources gives -3.
* web_derives_indices returns a count over strictly ascending unique
  slot reads and the reached table. Disable the caller on an empty
  selected set, disabled binding scopes or viewport list mode.
  See selection.lsrk for packing. The result is a resource index.

## For facts and active

The combined module now takes web_active_walk, web_active_numeric,
web_active_depends and web_active_resource_inputs from active. It uses
web_address_control, web_address_credential_events, web_address_seeds
and web_address_attach from facts. Rust lends the plan rows and maps
each returned attachment request to the graph with the live lexical
scope. The expression callback still belongs to Rust. It returns
string bytes or a typed non-string tag to web_derives_first_sensitive.

For fields longer than the ABI limit, call web_derives_field_part
with complete UTF-8 chunks and a zeroed 22-byte state. Reuse the state
only within one field and keep both flags fixed. Set last on the final
chunk. Stop on a match or error. No caller needs to carry an entire
token into the next chunk.

The graph ABI is in graph.lsrk. Edge rows borrow the slot, derive,
resource, arm, clean, parameter, frame and sink vertex numbers assigned
by the plan projection. Each call consumes one seed set. URL argument
positions and control attachments need the address provider. The caller
must deny publication on -4 (expression stack), -3 (bad row) or -1
(capacity). No graph state survives a failure. See oracle/adapter/graph.rs
for the conversion from the pinned instruction layout.


For exclusion, web_derives_seeds consumes handler action ids and
(params, frame, first write, write count) rows. It marks direct slot
writes and parameter vertices in the same namespace as the graph.
For addresses, pass sites once each in ascending order. For each site
web_derives_sinks selects and orders distinct sinks from (tag, a, b, c,
vertex) rows and its closure mask. Tags 0 through 3 follow Route,
Resource, Mutation and Property. Zero unused payload words.
The missing immutable inputs and [probes](repro/README.md) are tracked
separately from the successful projected calls.
