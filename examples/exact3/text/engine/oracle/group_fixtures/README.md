# Isolated group runners

These two files are unchanged copies from the engine oracle at
31a620780c. Itemize binds its fixed fault records and its eight
mutation samples to both files. Flow binds the directed cases to
run.py. The group runner stages those inputs only for the corresponding
isolated checks. No installed runner is rewritten. The shared,
combined, fault and build checks run the current lead code.

Retire a copy when the corresponding group publishes its own updated
harness inputs. A mismatch must fail the isolated check. Do not change
the recorded fingerprints to accept a different test program.
