# Clock integration

Use join.txt after the schema and the same base and num providers as
oracle/combined.py. The standalone check now includes text from 004,
integral and remainder from 005 and the three num files. The first
standalone join omitted base_floor and base_validate. Both symbols now
resolve. No schema edit is needed.

## For the lead

Use a separate candidate for each turn. The slot buffers, keys and
snapshots belong to CpSession. Timer flags in bits 0 through 4 are
frame, once, change, gated and keyed. The seven u64 words of a slot
are armed, key kind, key bits, next bits, frame origin bits, frame k
and rearmed. String bytes are held separately. Gate and key code handles
stay with the plan. Call cp_clocks_requests before lowering and again
after gate evaluation. Status 4 from cp_gate_step means no update,
2 and 3 indicate NonFiniteKey and Return type mismatch. Eval errors
stop the batch. Publish through cp_clocks_apply. Use the advanced slot
and its old key in cp_clocks_finish. The session lends the nominal
change key to invoke and restores it on either outcome.

Begin with rows=[0] and an empty byte store. Reserve 13 u64 words per
candidate node plus one count, 320 bytes per node and a separate effects
loan. cp_live_times_begin copies the retained prefix. Supply writes in
turn order, including removals for the ids that fail Turn.is_live.
Keep the last staged context separate from the next proposed context.
Compare those with cp_clocks_context_changed. Apply returned effects
to the candidate turn and names. Discard both on any refusal.
