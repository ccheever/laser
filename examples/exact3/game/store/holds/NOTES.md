## For the lead

No shared type changes. Keep the existing owner build and the import of
shared/loan.lsrk. Import shared/slot.lsrk for the private offset. The group adds presence.lsrk, location.lsrk and notice.lsrk to portable sources and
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
run additionally includes the wide shape comparison, four failure controls
per adapter call and the generated receipts.

The shared vendor/data files all match game/data at 51cdc1130d. At the
a04b82624 pin named in LEAD-NOTES.md only codec.lsrk differs. Please
record 51cdc1130d for the shared vendor directory. The difference is the
extracted gd_limit helper for oversized lengths. The group uses the
existing shared directory unchanged.

The root Rust integration needs the extra overlay and twelve probe rows
above before it can attribute the new entries. The group-local adapter
covers all 17 independently. The shared graph at 31a620780c passed
555 declarations and 63 replay families on each native arm with the group sources included.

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

### guard.rs after STEER

gs_guard_watch now issues open, close or skip from GsWatching.bits.
The typed watch API in watch.rs exposes only bits and watch_write.
Please publish an observation operation for GsWatching with borrowed
GsWatchedRow storage, duplicate selection, poison and fault handling,
and a way to publish GsWrote with retained before/after spans and GsAt
index. The private watch codec, vector and observe method are inaccessible
from guard.rs. They belong to the watch group. Do not duplicate the event
in the guard. Typed comparison, Debug, Drop and reference projection
still need a host operation beyond GsRowLoan.

### refusal.rs after STEER

The group now uses GsAt and GsConflict for all native locations and
prior flags. Apply locate in oracle/adapter.py after the root advice
overlay and install the new probes. gs_at_text borrows one file window.
An indexed GsAt file bank and a typed Location resolver are still missing.
A host completion for panic delivery and for web trap publication is also
required to replace through completely.

### Owner probe after compiler Update 7

Use holds.gs_probe in place of the adapter's gs_next and separate
column lookup. It returns the next request and the checked column ID
in a single owner call. Keep gs_next for the original session oracle.
Static Location and live column roots require a provenance-preserving
registry. Numeric records cannot retain a Rust borrow.


### Guard and message delivery after compiler Update 7

The adapter no longer caches a mutable address. gs_guard_offset uses
gs_slot_address on the published loan. Retain the page while the host
projects the checked offset with the original column pointer. Install
store.gs_guard_offset and store.gs_notice from oracle/probes.tsv. The
latter replaces direct calls to gs_at_text, gs_conflict_flags and
gs_through_text in the adapter. K still calls all three. Names and paths
are unbounded native strings referenced by ID, so the adapter needs no
u32 conversion for a whole string. The group check adds two portable
tests and two targeted mutations beyond the shared replay families.
All eight mutation results now have verified input hashes.


### Independent audit follow-up

The [audit response](AUDIT-RESPONSE.md) describes G1 through G4. The
group now checks a fixed inventory of 17 entries and refuses a missing
call before integration. The extra owner tests in oracle/review/lending.lsrk
exercise a one-term writer and the whole-column writer with check disabled.
Please include these boundaries when updating the shared owner suite.
The ledger also checks that no other store ledger claims these paths.

The shared vendor/data files codec.lsrk and types.lsrk predate
GDReader.absolute and gd_advance in game/data. Please refresh them together
at the next shared update. The group only calls the unchanged text and
refusal functions. The three vendor/base files still match snapshot 007.
