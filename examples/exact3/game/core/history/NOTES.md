# History integration

Use the shared capture, lifetime, fork, identity and refusal declarations.
All history-specific records are private to the ordered join.

## For the lead

No shared declaration changes requested.

## Joining History

Read join after the base and dependency manifests. The group driver
selects unchanged declarations from base, Delivery, Events and Queue
for isolated builds. No local declaration of a shared record is needed.
Queue supplies gc_queue_may_restore, gc_queue_retain and log usage.
Delivery supplies gc_outbox_take, gc_outbox_discard and gc_delivery_plan.

A session owns the exclusive serial and the slot table. Transfer one
reference per populated field at construction, including each alias.
Use gc_sim_checkpoint to retain them. Open and fork take vacant outputs.
Restore installs a pinned capture. Apply the provider changes, complete
the boundary and drain job.old with gc_history_next_release and
gc_history_released before gc_history_restore_done. Pass a failed
completion immediately on interruption. Never release a quarantined
suffix. Only the provider that owns a root touches its payload.

The native overlay drives gc_history_apply_next for capture installation
and retirement and gc_history_effect for setup, tick, edit and rebuild.
A normal return advances the phase. Unwinding ends the sequence. K also
issues and compares stamps and formats typed errors. It cannot bind an arbitrary Rust Game to the private
specialized owner. A complete join still needs closed games that wire
the world, input and frame calls to the same roots and service the
release and advance protocols.

The assigned six files contain 3,004 newline-terminated lines,
matching BRIEF and wc -l. PLAN and the aggregate ledger count the
terminal empty line in each file too, giving 3,010. Preserve the
aggregate convention when importing the group statuses.

History now uses game/data/wire.lsrk unchanged for typed diagnostic
details. Its reader, codec and shape inputs come from base/data.join.
If another writer needs wire, move its manifest entry into the shared
prelude once. R6 assigns the six history rows only to this group.
The lead aggregate still contains six planning rows at the current
merge. Please handle aggregate deduplication at the lead level.
