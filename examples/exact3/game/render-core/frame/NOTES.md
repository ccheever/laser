## For the lead

The group manifest counts terminal empty rows as required by PLAN.md.
The new brief gives physical counts without them, 5652 lines versus
5670 in inventory.csv. The frame ledger follows BRIEF.md like keys and values. The shared
join.manifest currently aborts at faults.rs (237 vs 238). Please update
inventory and the manifest total to use physical counts.

shared/sources.order currently omits contracts/writer.lsrk,
contracts/passes.lsrk and contracts/seats.lsrk. Include these once in
the production join when consumers can use them. The frame needs
rc_writer_buffer, rc_writer_append, rc_plan_draws, rc_post_actions and
rc_seat_visible. Please expose the actual published RcSeatSlot and
RcPassHooks on the renderer through the sync and passes adapters.

The scratch overlay now links the unchanged writer and passes bodies
in a separate archive with their own types import. It uses
rc_writer_append, rc_writer_buffer, rc_plan_draws, rc_post_install and
rc_post_actions. For a common archive, import RcWriter, RcPlan and
RcCheckedBatch from types once, resolve writer and passes after types,
point the frame_contract alias at the joined ABI and retire the
companion build. Shared payload, registration and callback operations
are already in the main graph.

The sync adapter needs to lend the published slot plus expected view,
generation and serial for rc_seat_visible before frame consumers use
the view. The current frame checks actual lifetime, tick and serial
and reconstructs hook availability from the installed callbacks.
Inventing a synchronized slot from those fields would hide stale
generation errors. Keep the missing generation check open.
