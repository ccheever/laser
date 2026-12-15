# Stable K interfaces

Copy the listed sibling modules unchanged. The defining file owns each
record layout. Import a record directly from that file in every module
that names it. A replacement layout will have a new name.

## shared/lease.lsrk

`XtcFileLease` is a Copy row with `slot`, `generation` and `role`, in that
order, all u32. It identifies one initialized backing slot. Role zero
means free. A caller assigns nonzero roles within its own job. The row
does not contain an OS file descriptor.

| Operation | Caller contract and result |
|---|---|
| `xtc_lease_new(slot)` | A nonzero slot yields an empty row at generation zero. |
| `xtc_lease_acquire(edit lease, role)` | The slot and role must be nonzero. Returns the next generation, or zero without an edit if busy or exhausted. |
| `xtc_lease_find(lease, slot, generation, role)` | Requires a nonzero row slot and role argument. Checks all three values and rejects generation zero. |
| `xtc_lease_release(edit lease, slot, generation, role)` | Same requirements. Only a live match clears the role. The generation survives release. |

Retain the row with the operation. Use one generation per acquisition
and preserve the last generation when the slot is free. A completion
must also match the operation's outstanding ticket. On exhaustion
retire the slot. A descriptor remains in host storage while K decides
whether to read, close, transfer or discard it.

The publication example is in [stage.lsrk](publish/stage.lsrk).
Run `./shared/check.sh` for native, sanitizer, Pilot and Wasm checks.
The probe and its ABI entries are test code.
