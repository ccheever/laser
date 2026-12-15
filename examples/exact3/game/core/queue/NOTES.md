## For the lead

No change to the shared declarations. Append queue/join after events and
content. Recording guards and the packed log layout are private to queue.

`gc_sim_input` takes one canonical event and, for Pressed, the concatenation
of counted buffered presses and pending events. Status 1 means before
now, 2 means press limit, 760/761 are development refusals. Status 4
requests argument decode and 6 requests a content edit. Run
`gc_queue_finish` with that result before publishing. Status 3 means
arguments refused, 10 means the debug ignore fault, and all ones means
an invalid loan. `gc_queue_position` returns the Events insertion word
unchanged. Use the high word for the decoded handle. Events owns tick
admission and the consumer must use its successful argument count.
The check uses Events and Content through the lead data join.

History should retain an independent pin on the published log for a
checkpoint and call `gc_queue_may_restore` before applying anything.
An active recording reinstalls that log filtered by `gc_queue_retain`
at the confirmed tick. Keep live serial and next_generation. Open and
load start with zeroed GcQueueOwner. Actions 1 and 2 move the pin between
guard and owner, action 3 drops the attached pin and action 0 leaves
the live root alone. Action 4 means busy and 5 means exhausted. A
detached guard owns its parked pin through drop.
