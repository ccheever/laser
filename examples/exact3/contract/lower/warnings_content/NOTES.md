# Calling the visitors

In the standalone build, join sources.txt after base 007 fields, text,
radix and number. Stage ../shared/occurrences.lsrk unchanged beside
the consumer, with its import before declarations. The parent join
already includes that service once.
A synchronous projection borrows one generation. Each preorder row starts
with five little-endian u32s and a byte. They give exclusive subtree end,
parent byte offset, coordinate equality class, payload byte length, occurrence
handle and kind. The spelling follows immediately. The zero root also serves
as the absent reference. The adapter retains the actual Span for
publication. Live count rows use the third word for a sparse native loan.
Only the independent capture fills coordinate classes on those rows.
K checks nesting, parent, extent, sequential occurrence and text at admission.
The producer supplies the typed tree invariant, including arity. See
[tree.rs](oracle/adapter/tree.rs) for the variant projection.

Kinds 1 through 5 are element, use, children, branch and component.
6 through 9 carry bindings, unconditional expressions, assignments and
sound declarations. 10 and 11 mark written and synthesized attributes,
12 a prop. Expression tags start at 20. The caller supplies children
in source order. K chooses traversal order and every reported site.

cl_warnings_content selects an operation from dispatch.lsrk. The result
is an initialized byte count. 0xfffffffe requests more space and 0xffffffff
rejects the projection. Neither publishes output. Each diagnostic carries
an exclusive end, source row offset and diagnostic code, then UTF-8 message
bytes. Resolve the row against this generation before building the shared
nine-word diagnostic. See the adapter for ID spellings. Drop the complete
unpublished buffer on a trap. Retry a capacity refusal with fresh storage.

## For the lead

No shared record changes requested. The dispatcher must supply unexpanded
components to the three parts checks and the expanded root for the controls
view. The coordinate key deliberately excludes expression occurrence as
Rust Span::eq does. Keep the occurrence separately for publication.

The occurrence service covers visit identity and memo lifetime for
counts.rs. The remaining dependency is the contract-types driver in
../../types/PLAN.md. Please expose these operations or supply their
results in a sealed checked job with matching visit and scope handles.

* Construct the component scope from the expanded root and component
  zero (`ct_types_component_scope`). The job needs original function
  parameters and Shapes signatures, action parameter types, binding
  names, Ref kinds and indices, and parent links for action, each,
  region, arrow and let frames.
* Resolve an expression in that active scope against Shapes
  (`ct_infer(expr, scope, shapes)`). Provide a Ty handle or failure.
  Bindings require the inner types of Option, List and BoundedList and
  the Unknown fallback. A hole needs the exact Ok(Number) predicate.
* Map each expanded syntax visit to the checked generation, expression
  and scope IDs. The existing `ct_scope_resolve` and `ct_checked_lookup`
  read populated stores. They cannot construct the component scope or
  infer a missing entry. The count projection currently has neither
  those stores nor their job-specific mapping.

Until those calls are available, oracle/adapter/count_driver.inc
materializes the native typed arguments and invokes contract-types.
Keep the row partial. The occurrence layout needs no change.

The parent inventory now accepts all ten paths. At e8e8008207 the
full join reports an unreviewed difference between the controls and
root copies of vendor/color/common.lsrk. Please review that alias.
The foundation, occurrence service and this group check together.

## Count visits and inference

Each invocation creates an empty ClOccurrence arena and ClInference
chain after type replies arrive. Generation zero is private to that
call. No arena loan crosses a host request. The preorder ordinal names
the visit, its byte offset names the syntax and the first visit inside
a lexical frame names its scope. Scope zero is the outer frame. Index
all rows, even in skipped branches, so IDs stay aligned with the input.
A qualifying hole must match the generation, template scope and parent.
The cached proof uses local type handle zero for Number. A failed proof
covers both a different type and an inference error, just as Rust tests
`matches!(infer(...), Ok(Ty::Number))`. No reply leaves the entry
unrecorded. Literal tests use the syntax. Drain the chain on success,
a missing required proof or short storage. Only coordinates determine
duplicate warnings and order.

* 51 starts with the raw condition before both branches. 52 is a match
  with explicit arms. The subject and optional gate precede the blocks.
* 53 stores the template's source ID, line, column and end column as
  four big-endian u32 words. 54 stores the hole's position and a reply
  byte (0 pending, 1 number, 2 other). Its child is the expression.
  The producer supplies no coordinate class for count decisions. K uses
  all four template words for equality and the first three hole words
  for stable ordering. A count literal at 56 holds eight little-endian
  binary64 bytes, including the original NaN payload.
* Call cl_warnings_count_plan with u32 output storage. It emits pairs
  of operation and syntax byte offset. 1 opens the component, 2 pops,
  3 leaves an action and 4 enters an empty region. 58, 59 and 60 enter
  a node, expression and statement let respectively. 61 enters an each
  body. 62 and 63 enter the some region of a node or expression/statement.
  65 binds arrow parameters, 66 starts a function and 67 an action.
  54 requests a hole type. The terminal pair is (0,0).
* Apply replies at offset + 37 and run cl_warnings_counts. Missing a
  required reply refuses publication. Discard partial output on either
  refusal. Replay the plans in oracle/scopes.tsv by occurrence index,
  including every pop, with exact and one-word-short output buffers.

## Style keys

Style keys consist of line, column, end, source, instance, tag length
and tag bytes. Each u32 offset and slot pair in rows maps one sorted
key to the job's stable optional ClTextStyle. Provide room for another
pair before inserting a new key. Aggregation across reused styles is
the elements group's entry callback. Lookup uses the returned lower
bound for range scans as well as the slot for exact matches.

Each style slot also has four u32 words in separate storage, in the order
of ClTextStyle. Native and parent are 0 for unknown, 1 for false and 2 for
true. Zero font means absent, zero layout means no effective style.
Use a nonzero handle for a known empty layout. The two zero states
must remain distinct for the width visitor. After the producer callback,
publish all four words with cl_warnings_style_store before exposing the
insertion. Discard unpublished work on any failure. Use cl_warnings_style_value
for ABI projection. The typed K consumer can read cl_wc_style_row directly.
