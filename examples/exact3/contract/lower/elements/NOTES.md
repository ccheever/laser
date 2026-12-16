# Element integration

The driver borrows the frozen types and joins only referenced helpers
for the standalone build. The group registers production sources in
sources.txt. No changes to shared layouts are required.

## For the lead

Use cl_nodes to poll a private ClElementsWalk over sealed ClViewRow
lists, using the active ClCheckedJob. Status 3 carries the row to serve.
The row kind distinguishes element, component, slot and region requests.
The returned serial and generation belong to one pending visit. Return
its next ordinal plus any replacement child list with cl_elements_reply.
On fatal refusal or cancellation cl_elements_abort restores the enclosing
region. The walk is tested in K. The Rust suite still uses the caller
in lib.rs and its own scopes.

The missing connections are the live occurrence and scope producer,
attribute and handler compilation under those scopes, folded class and
state payloads, and admission of the resulting code, look and site rows
to the same builder. Shared admission and CLI result encoding accept
already produced rows. See ../NEEDS.md. Keep the entry path open until
the issuing jobs supply those rows. This group cannot edit their owners.

Use cl_elements_step_reply for a published element. Its child frame
borrows the step's children, node ID and the inherited arm. The parent
frame owns the restore point. For an if or match with multiple arms
the first request takes the first list after the node. Subsequent
requests for the same node carry a fresh serial and read next_arm on
the active frame. Each reply supplies its own arm and assembler.
Advance sibling order once. Polling without a reply is idempotent.
A service reply to the wrong generation, serial, row or arm fails.

At the original call sites, checks 1 through 23 refer to the ordered
calls at nodes.rs 217–226, 259–261, 340–345, 411–412 and 892–893.
After folding, cl_elements_dispatch returns 0 to ask for a compiled
attribute. A positional action 3 requests code for the first prop.
The provider must return the actual code and handler ranges or its
error before advancing. cl_elements_publish orders the node, looks,
choice, binding, node-site and pending operations. Only the builder's
actual node ID is valid in cl_element_step. Never publish a request
index in its place.

Combined build request on 3214567e49a7c269f30b969994aa3e2fde1541a2 with
integration revision 31a620780c. The lead's groups.assemble() joined
645 paths including all nine elements files. Applying join.import_records,
staging types.lsrk and running `laser verify combined.lsrk --lean` exited
1. The first call is `var b=plan_builder_empty()` in collections/session.lsrk
87. Output was `[LSR0102] Error line 36774:3 (4869039..4869065): unknown K function
plan_builder_empty`. The same join lacks plan_builder_new, plan_bindings_of,
ks_scale_lookup at two calls, ks_style_value_new, ks_style_value_set and
ks_style_validate in collections/session.lsrk and collections/metrics.lsrk.
Please stage those collection dependencies in the aggregate or use the
collection group's separate linked build. No elements symbol was missing.

For the live job, pass the checked occurrence for each expanded attribute
at nodes.rs 719 to the scope and inference owner. The reply must provide
its resolved target and type, followed by code and handler ranges in
that same job or the original diagnostic. The two visits in
`repro/occurrence.lsrk` share a syntax node and a scope. Resolving the
first leaves the second unresolved. The occurrence table records a
reply, and cannot derive it from either index. See the scope and
inference request in ../NEEDS.md. No OS or foreign call intervenes.

On compiler 3214567e49a7c269f30b969994aa3e2fde1541a2 the local ABI
uses ClElementsRow because a bool in PlanBindingsRow prevents a portable
record slice. It embeds the shared ClOrigin and keeps offset, length and
written together. Feed cl_elements_resolve ordered ClElementsOffer
ranges from attribute responses. Omit derived rows from those ranges.
Use the returned prefix lengths only on success. Its private scratch
and pending outputs can change on refusal. Supply the actual node ID
and live scope to cl_elements_attach before publishing pending choices.
The overlay reserves scope index 0 for the one borrowed active scope.
The output key covers all 16 bits of the style ID.

The new groups.assemble() source inventory contains 647 paths including
all 11 elements files once. This is a source inventory only. The earlier
combined verification failure above remains open.
