# Store web B

All three assigned files reached rung 3 in the rows-only overlay.
Rows is complete and both Rust test files are replayed. That is
392 source lines and 627 test lines, 1,019 physical lines in total.
There are no files at rungs 0, 1, 2 or 4 as their highest rung.
The inventory retains the lead's extra empty field per file.

The group join passed Lean on native64 and wasm32 with 677 approvals
and 506 residual checks each. All 42 tests passed on optimized native,
checked native, Pilot and Wasm. All 34 directed faults, 80 sampled faults and 22 adapter
bypasses were refused. All 55 deterministic output lines agree across
the ten assigned cases. Stock and adapted suites passed 347 unit,
three allocation and 106 dependent tests each. The hourly replay also
passed with K. npm run check passed, including 22 caps regressions.

K owns the memtable algorithm and storage decisions over borrowed
arenas. Rust supplies backing storage, physical allocation and release,
borrowed slices and the test-only allocation defects. The original log
and the rest of the store stay in the overlay. Tests do not establish
behavior past the ABI word limit or on allocator failure. No compiler
or integration blocker. See B/NOTES.md for lead adoption.

The nine sample paired baseline measured 9.932 ms median for Rust and
16.033 ms for K, with 36 measured allocations and 1,712,976 peak live
bytes for both. The machine was shared. Keep shipping Rust.

Intermediate failures and fixes appear in B/research.md. Seven exact
probe counts disagreed at first. The first fault sweep accepted the
one-run allocation and ignored return mutations, and a later sweep
accepted deletion of the malformed-row guard. The final sweep had
zero survivors and zero timeouts. The obsolete check was stopped
and rerun after isolating the malformed loan.

The aggregate K join passed native64 and wasm32 Lean verification
with 4,571 approvals out of 7,172 sites. The inventory matched the
parent's 97 rows. The first npm check triggered an unintended npm
version metadata lookup (GET 200 for registry.npmjs.org/npm) outside
the brief's network allowance. No package was installed.
The offline rerun with the update notifier disabled passed all
repository checks in 14.85 seconds. Its npm log contained no fetch.
