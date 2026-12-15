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

## Combined build at 95645d51d

The lead's unmodified assembly accepts the state source list and finds
no duplicate declarations. Its first native64 verification fails with
14 LSR0102 diagnostics beyond the end of state. The missing dependencies
are listed below. The `--vendors` diagnostic in our combined check looks
them up in the corresponding sibling snapshots and adds the reachable
declarations in scratch. It preserves the original assembly in normal mode.

| Group | Missing name | Vendor source |
| --- | --- | --- |
| windows | base_fnv64 | vendor/base/checksum.lsrk |
| fields | base_sha256 | vendor/base/004/digest.lsrk |
| native | base_padded | vendor/base/radix.lsrk |
| native | sc_rel_has | vendor/schema/bars.lsrk |
| native | SC_SHORT | vendor/schema/common.lsrk |
| native | sc_symbol | vendor/schema/symbols.lsrk |

Please include these prerequisites through the owning groups' lists,
deduplicating schema declarations shared with paint. The original
diagnostics are in oracle/combined-errors.txt.

### Audit follow-up

At d45a2a5d3 the lead coverage.csv still has four placeholder rows for
the paths in state/coverage.csv. Please remove those placeholders in
the lead table under R6. State counts newline bytes per the lane brief
and owns only those four rows.
