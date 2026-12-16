## For the lead

No shared type changes. Keep the existing owner build and the import of
shared/loan.lsrk. The group adds presence.lsrk to portable sources and
presence to the observed families. The scratch patch in oracle/adapter.py
runs after oracle/adapter/holds.py and before registration. It installs
guard loans and replaces the presence and conflict branches of that overlay.
Use the revised probes.tsv. The group keeps the original gs_guard_action
signature as a K helper. Rust now calls gs_guard_read, gs_guard_write and
gs_guard_drop. Run the group audit separately from the aggregate. Its
equivalences are in holds/mutation-survivors.tsv and must be folded into
the lead's list when running the aggregate audit.

The independent check reads all shared modules from the store tree. It
writes only this group's evidence. The --joined entry remains available
to the lead. Its evidence describes the combined run. The independent
run additionally includes the wide shape comparison, two failure controls
per adapter call and the generated receipts.

The shared vendor/data files all match game/data at 51cdc1130d. At the
a04b82624 pin named in LEAD-NOTES.md only codec.lsrk differs. Please
record 51cdc1130d for the shared vendor directory. The difference is the
extracted gd_limit helper for oversized lengths. The group uses the
existing shared directory unchanged.

The root Rust integration needs the extra overlay and seven probe rows
above before it can attribute the new entries. The group-local adapter
covers all 14 independently. The new shared graph at aa4e82d684 passed
58 native replay families with the group sources included.

### holds.rs after STEER

The new gs_held(slot, field) reads the row, mutable flag, term count,
exclusion and fallback masks, and column IDs directly in the owner.
The adapter now retains only static Location, via and store roots per
slot. Include holds.gs_held in the combined probes and use the extra
session check in oracle/slot_check.py during owner mutation testing.
The published GsAt has no intern or lookup operation. Please supply
gs_at_intern(file, line, column) and gs_at_resolve(id) with a stable
bank and a typed host mapping for a Rust static Location. The store
also needs a typed root resolver for a live via or term column. A
column ID alone cannot give the caller a Rust reference with provenance.
