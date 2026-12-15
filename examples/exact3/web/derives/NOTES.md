# Derives handoff

## For the lead

Use lexical order. The only imported names are WebSpan, base_validate
and base_compare. The expressions join in oracle/join.py includes the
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
* web_derives_indices returns a count over strictly ascending unique
  slot reads and the reached table. Disable the caller on an empty
  selected set, disabled binding scopes or viewport list mode.
  See selection.lsrk for packing. The result is a resource index.

## For facts and active

The graph ABI is in graph.lsrk. Edge rows borrow the slot, derive,
resource, arm, clean, parameter, frame and sink vertex numbers assigned
by the plan projection. Each call consumes one seed set. URL argument
positions and control attachments need the address provider. The caller
must deny publication on -4 (expression stack), -3 (bad row) or -1
(capacity). No graph state survives a failure. See oracle/adapter/graph.rs
for the conversion from the pinned instruction layout.
