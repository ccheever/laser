# Gateway C ceiling — work in progress, 2026-11-10 UTC

[observed] Design (`DESIGN.md`, `inflate_msg.c`) in ten lines:
1. One whole nonfinal sync-flush message per call, exact input/output extents.
2. Explicit connection state, advertised window, poison-until-reset refusal.
3. A carried 32 KiB ring; output-local matches skip ring logic.
4. Scalar 64-bit reservoir, guarded eight-byte overlapping refill, byte tail.
5. Nine-bit literal / six-bit distance dynamic roots and two-level tables.
6. Immutable nine/five-bit fixed tables; seven-bit precode root.
7. Bounded canonical dynamic builder, complete-tree/one-symbol checks.
8. Fast loop needs eight input bytes and 272 remaining output bytes.
9. Sequential 16/8-byte matches, recurrence seeds, exact fallback tails.
10. Header/tree/distance/cap/extent checks and history update are inside timing.

[observed] Initial frozen replay: all 102 messages on six connections agree with
an independent bit grammar, zlib-ng and system zlib on output and logical history.
The expanded malformed/generated run and exact guard-page tests are in progress.
Commands: `python3 showcase/inflate/proto/differential.py`, `.../guard.py`.

[observed] Parity pilots only have been timed; heldout was used only for correctness.
The current pilot meets 1.10× in all six cells; two final sessions, current-image
profiling and the final repository check remain. No words/proof work has started.
[inferred] No gate verdict is final until those deliveries complete.
