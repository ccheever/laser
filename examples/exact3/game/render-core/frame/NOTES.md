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
