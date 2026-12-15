# Shared flex interfaces

Stage the files named below as siblings. Keep one copy of each
declaration, including the [frozen records](shared.lsrk). Imported
types come directly from their defining module. Use the files in
[shared/SOURCES](shared/SOURCES) for production. Tests and their C and
Node callers are separate. Record names and layouts are fixed.

## Distribution targets

Import `FxTarget` from `shared.lsrk` and `FxTargetTable` and the six
functions below from [targets.lsrk](shared/targets.lsrk). The table
contains the u32 live length `used`. Each row keeps its u64 prefix,
i32 sign, base, low, high, u32 grow and shrink bits, i32 result and
u32 frozen flag. Widths and order are identical on both targets.

| Function | Contract |
| --- | --- |
| `fx_targets_new` | Return an empty table, including when reusing storage. |
| `fx_targets_need` | Pass capacity ≥ used and extra ≤ u32::MAX − used. Supply the returned capacity and preserve the live prefix. |
| `fx_targets_append` | Lend the table and a disjoint initialized span with a spare slot. Supply raw sizes, factor bits and the binary64 prefix bits. |
| `fx_targets_at` | Borrow a live slice and an in-range index. Return a row by value. |
| `fx_targets_min` | Lend a live slice, in-range index and new minimum. |
| `fx_targets_finish` | Lend a live line, in-range index and final size. The reverse pass finishes at index zero. |

Release each loan when the call returns. Keep the table and storage
together across a pause. Discard a trapped draft. The test borrower
in [test_targets.lsrk](shared/test_targets.lsrk) exercises the import
and edit contracts directly.
