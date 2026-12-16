# Pending update storage checkpoint

## Shared pending row checkpoint

GmPacingCell now owns the pending payload. The group replay passed 527
observations in 57 tests and caught 33 seeded changes and 18 bypasses.
The first integrated run failed one boundary test. The unchanged joined
and stock boundary reruns each passed 7 of 7. The resumed suites passed
247 Metal and 60 painter cases. The pending-row window instrument passed. Its output is in oracle/window-pending.txt.


The group now imports GmPending and GmUpdate. A K exchange under the
existing mutex owns the entire pending payload. Weak SDK handles and
the surface presentation producer require the owner operations in NOTES.md.
Both source files remain partial.
All six files (2,695 lines) passed rung 3.

See research.md for the baseline window failure and oracle/boundaries-failure.txt for the exact failing assertion.
