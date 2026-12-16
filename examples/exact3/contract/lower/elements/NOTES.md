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
