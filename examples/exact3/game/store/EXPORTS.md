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
