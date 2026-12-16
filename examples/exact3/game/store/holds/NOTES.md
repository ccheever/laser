## For the lead

### Mut::set_if_neq on 2eb275736a

The held u64 path now imports gs_set_if_neq from shared/groups/callbacks.lsrk.
Include holds/conditional.lsrk with guard.lsrk. The new store.gs_guard_set_u64
probe uses lib and guard::conditional::held_scalar. The overlay includes
this supplemental unit test for the aggregate. The group runner builds it
separately for stock and adapted store so the unmodified suite totals stay
comparable. None of the stock store tests calls this method directly.

The shared function accepts only u64. A generic guard still needs a way
to call the registered C::ne with both borrowed operands, preserve a panic
before any mark, and move or drop the typed value exactly once. A width or
byte comparison cannot implement that contract. The guard also needs typed
row projections, Debug and Drop hooks, watch observation and publication,
and release of held roots during unwinding. Keep guard.rs partial.

In oracle/records.py, stage computes field imports while the provider
bodies are still present. After extracting callbacks.lsrk the store join
failed with LSR0202 for GsHandle. The smaller group client also had an
unused GsProjection. Please compute client imports after removing provider
bodies, including any types inferred through called signatures. The local
check removes just these two imports when unused in the staged client.
All provider files stay unchanged. The corrected join passed 66 families
on all three native arms across 577 declarations.

### Earlier integration notes

Keep the existing owner build and the import of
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

Before the scalar addition the group-local adapter covered 17 entries independently. The shared graph at 31a620780c passed
555 declarations and 63 replay families on each native arm with the group sources included.

### holds.rs after STEER

The new gs_held(slot, field) reads the row, mutable flag, term count,
exclusion and fallback masks, and column IDs directly in the owner.
The adapter now retains only static Location, via and store roots per
slot. Include holds.gs_held in the combined probes and use the extra
session check in oracle/slot_check.py during owner mutation testing.
The lead has since published gs_at_intern, gs_at_resolve, the witness
table and scoped ColumnRoots. The persistent stack still needs a typed
owner that lives for the entire hold. ColumnRoots requires a live Store
borrow at the caller. Keep the original root where only a pointer exists.

### guard.rs after STEER

gs_guard_watch now issues open, close or skip from GsWatching.bits.
The typed watch API in watch.rs exposes only bits and watch_write.
Delegate gs_watch_select and gs_wrote_publish to watch.rs as directed.
The private watch codec, vector and observe method belong to that group.
Typed comparison, Debug, Drop and reference projection
still need a host operation beyond GsRowLoan.

### refusal.rs after STEER

The group now uses GsAt and GsConflict for all native locations and
prior flags. Apply locate in oracle/adapter.py after the root advice
overlay and install the new probes. gs_at_text borrows one file window.
The lead now supplies the location operations and witness table.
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
group checked a fixed inventory of 17 entries and refuses a missing
call before integration. The extra owner tests in oracle/review/lending.lsrk
exercise a one-term writer and the whole-column writer with check disabled.
Please include these boundaries when updating the shared owner suite.
The ledger also checks that no other store ledger claims these paths.

The shared vendor/data files codec.lsrk and types.lsrk predate
GDReader.absolute and gd_advance in game/data. Please refresh them together
at the next shared update. The group only calls the unchanged text and
refusal functions. The three vendor/base files still match snapshot 007.
