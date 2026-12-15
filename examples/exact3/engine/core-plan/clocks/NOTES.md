# Clock integration

Use join.txt after the frozen schema and the same base and num providers
as oracle/combined.py. The standalone join includes text from 004,
integral and remainder from 005, and the num records, writer and date.
The missing base_floor and base_validate calls now resolve.

## For the lead

No schema changes are requested. CpSession lends the candidate and
retained buffers synchronously and publishes only after the core accepts.
A failed action can advance a timer. A failed stage cannot publish a
candidate. The adapter shows the order of the calls in a Rust session.

### Timer requests

Timer flags in bits 0 through 4 are frame, once, change, gated and keyed.
The seven u64 words of a slot are armed, key kind, key bits, next bits,
frame origin bits, frame k and rearmed. String bytes live beside the
slot. Gate and key code handles stay with the plan. Call cp_clocks_batch
for boot and gate passes. It returns 0 for an empty batch, 1 to proceed
and 6 for MissingRouter. cp_clocks_requests gives the lowering mask.

Start cp_clocks_eval at phase 0. Commands 1 and 2 request the gate and
key program. Resume with that phase, the gate tag and payload and any
failure. Command 4 skips the slot. Command 5 propagates the trap and
discards pending updates. Command 3 in the low byte runs cp_gate_step
with bit 8 as its gate input. Status 4 means unchanged, 2 and 3 indicate
NonFiniteKey and Return type mismatch. Publish with cp_clocks_apply.
Keep the five-word cp_clocks_invoke frame through the action. Its last
two words project change_key presence and bits on both entry and return.
Call it on success and refusal. Finish with the advanced slot and old key.

### Live presentation

Begin with rows=[0] and an empty byte store. Pass the write count to
cp_clocks_layout for the three required loan lengths. cp_live_times_begin
copies the retained prefix. Supply writes in turn order via
cp_live_times_observe with the result of is_live. Retired generations
cannot consume new storage, even if a turn has millions of writes.
The largest request is the retained prefix plus 65,536 new slots.
Start a zeroed
three-word cp_clocks_prune cursor and answer each status 1 with is_live
for the slot in word 2. Compare the retained and proposed contexts with
cp_clocks_context_changed and call cp_live_times_stage.

Use a separate zeroed five-word cp_clocks_advance cursor. Commands 1
through 8 are core and name effects in oracle/adapter/live_time.rs.
Word 2 is the slot id. Words 3 and 4 delimit the byte loan for a write.
Command 9 asks whether the id has a role. Resume with failure on a
refused effect. Status 10 aborts the candidate. Status 0 or 11 completes
the stage with unchanged or changed presentation. Ask cp_clocks_layout
for the retained lengths with zero additional writes.

### Census

The unmodified reference and overlay both enumerate frame and
web-fixture/routes/appearance beyond the stored list. Keep rung 3 open
until the upstream census passes.

### Ledger discrepancy at aa1a78cb3

The merged parent ledger still lists live_time.rs as partial at rung 0
and state/timers.rs as partial at rung 1. Both clocks rows now record
the complete group implementation at rung 2. The parent renderer
reproduces our rows and both physical lengths. The parent comparison
finds 15 differing rows across the crate. Please regenerate the shared
ledger in the lead lane. No second group claims either file.
