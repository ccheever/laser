# Shared store interface

Copy the provider unchanged beside the importing K file. Import each function and record by name. The provider files have no crate-local imports. Their tests use the same import graph as a downstream caller. New layouts will have new names.

## Table row loans

The provider is [shared/loan.lsrk](shared/loan.lsrk). [The client](shared/loan_test.lsrk) exercises read and write lifetimes. The caller retains the table for the entire loan and excludes other writers. The record contains no host address.

| Public symbol | Contract |
|---|---|
| GsRowLoan | Five u32 fields in order. start is absolute, first is page relative, count is the length, width is the page size, ready indicates an already prepared writer. |
| gs_loan_contains | Check start against the exclusive logical end before looking up a leaf. |
| gs_loan_open | Compute the suffix ending at the earlier of the page end and logical end. Width must be 64 or 512. |
| gs_loan_find | Edit an unprepared loan against width / 64 presence words. Success confirms every row. On failure count is zero for absence or u32 maximum for a gap or malformed mask. |
| gs_loan_write | On a resolved loan return 1 to request private backing or 2 to reuse it. Zero rejects invalid fields. This call leaves state intact if the preparation later unwinds. |
| gs_loan_publish | After private backing is acquired, edit the unprepared loan and stamp every covered row from the first when track is true. A false result leaves the loan unprepared. With tracking off, the caller may supply an empty slice. |

A successful find is required before a typed view can be formed. Keep the address in the language that owns the borrow and use only the range returned by K. Never reuse a loan after its table has been released.

## Initialized byte slots

[shared/slot.lsrk](shared/slot.lsrk) operates on a caller-owned K byte arena. The first 64 bytes of each slot hold presence bits. The remaining bytes store fixed-width, initialized row values. This interface accepts empty values. Do not pass raw Rust objects containing padding, references or destructors. Retain the arena until the last user releases its slot. An offset stays valid across growth. Discard descriptors before clearing the arena.

| Public symbol | Contract |
|---|---|
| GsByteSlot | u32 fields id, base, rows, stride and end. The id comes from the slot owner. The extent includes the header, with end exclusive. |
| gs_slot_claim | Append a 64-row or 512-row page subject to a byte limit. A failed claim returns zero rows and rolls back every appended byte. |
| gs_slot_find | Check the extent and row, then read the presence bit. |
| gs_slot_write | Check the exact input width, copy the bytes and publish presence. Failed writes keep the previous value. |
| gs_slot_read | Copy a present row to an exact-width destination. No write on failure. |
| gs_slot_erase | Clear a present bit and return whether the row existed. |
| gs_slot_address | Check a row against a native page layout. Return its byte offset or u64 maximum. A zero-sized row can begin at the allocation end. |

The [slot client](shared/slot_test.lsrk) checks rollback, adjacent pages, corrupt descriptors and page limits. The integrated page address operation also uses this provider. Generic Rust pages retain native alignment and pointer provenance.

## Component registration

Import [shared/kind.lsrk](shared/kind.lsrk). The [standalone client](shared/kind_test.lsrk) checks the two lookup modes, transfer tags and installation failures. GsRegistration holds numeric ownership metadata. The host binds each installed descriptor to its matching concrete type and supplies the static name and typed operations.

| Public symbol | Contract |
|---|---|
| GsRegistration | Fields in order are id (u64), class and rows (u32), stride, alignment, offset and size (u64), then owned, drops and codec (u32). |
| gs_kind_empty | Create the unregistered value with zero rows. |
| gs_kind_install | Edit a descriptor using the three-word result from gs_page_layout. Require 64 or 512 rows, a saved or derived class, a matching codec flag, and an owned component if a destructor is needed. Failure leaves the prior descriptor intact. |
| gs_kind_find | Search the caller's K arena in declaration order for the first matching id. The saved flag selects only persistent components. The missing result is u32 maximum. |
| gs_kind_copy | A registered descriptor selects 1 for an allocation copy or 2 for an element-wise clone. Zero rejects an unregistered descriptor or invalid policy. |
