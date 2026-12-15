# Calling the visitors

Join sources.txt in order after base 006 fields, text, radix and number.
A synchronous projection borrows one generation. Each preorder row starts
with five little-endian u32s and a byte. They give exclusive subtree end,
parent byte offset, coordinate equality class, payload byte length, occurrence
handle and kind. The spelling follows immediately. The zero root also serves
as the absent reference. The adapter retains the actual Span per occurrence.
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

Counts need the contract-types driver. Once ct_infer and
ct_types_component_scope land, replace the temporary Rust Scope
conversion in count_driver.inc. An identifier requires its scope and
the job's Shapes. A literal can be decided directly. K holds the frame
stack in a private arena and validates these extra payloads.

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

The parent inventory projector accepts all ten paths, including the
assignment line counts. At b6a8643bd its separate completion audit stops
at contract/lower/src/termination.rs. The term group is marked done,
while that path's ledger says partial at rung 2. Please reconcile the
two records at integration. No shared files changed here.
