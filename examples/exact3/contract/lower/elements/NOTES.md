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
