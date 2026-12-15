## For the lead

No shared type changes requested. The evaluator and engine both declare CeSpan.
oracle/join.py gives the former a private name in scratch. Use the same
dependency closure once when joining. The queue loan uses CePostedInputs.items
as a handle to a carrier whose first word is the item count. CeClockArm.present
bits 0 and 1 mark last_arrival and turn_sample respectively.

The current lead assembler reads join.list, including a checked selection
of vendor declarations. Two private evaluator names would collide with
the engine and paint. The selection spells them CeEvalSpan and ce_state_utf8.
No root type change is needed.

Keep the lead's ce_queue_* ring as the FIFO authority. For take, lend
metadata and payload grants in ce_queue_at order, then pop those grants
after successful transfer. On restore, synchronize the fence, check the
empty ring and epoch, then assign fresh ce_queue_push grants in returned
order. The carrier tracks relative fence positions, independent of the
ring cursor. The current Rust adapter supplies logical positions and
actual payloads. It still needs the joined lifecycle owner to exchange
grants at run time.
