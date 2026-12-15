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
