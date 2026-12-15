# Calling the visitors

Join sources.txt in order after base 006 fields, text, radix and number.
A synchronous projection borrows one generation. Each preorder row starts
with five little-endian u32s and a byte. They give exclusive subtree end,
parent byte offset, coordinate equality class, UTF-8 byte length, occurrence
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

The types driver is still required for counts. Keep the producer's
binding and scope projection until ct_infer and ct_types_component_scope
land. A type 51 condition row starts with the raw condition and continues
with both typed branches. 52 denotes explicitly selected match arms.
53 is a template, 54 a numeric interpolation and 55 another type.
Interpolation order keys are fixed-width source, line and column hex.
The template's coordinate key includes its end. See counts.inc.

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
