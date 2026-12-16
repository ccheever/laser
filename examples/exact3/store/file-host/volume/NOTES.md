# Volume decisions

K caps the initial read at the format size. It keeps a failed version
check ahead of any length error and calls the web provider's
sw_slots_length to distinguish the old three-head layout from damage.
The adapter preserves the exact version error. On successful decode K
selects a requested epoch or the saturating successor of the recorded
one. A requested epoch can equal the recorded value. The implicit
successor still goes through the web validate_epoch operation.

K checks the log and run filename grammar, including canonical decimal
notation and u32 bounds. The caller supplies one Unix leaf. The
volume check imports the core decimal helper. The joined build has one
definition.

K checks membership and measured entries, rounds the live log's end,
keeps floor space with saturation, and chooses Busy, Full, success or
a resize before admission. It chooses the first byte to reserve for a
run, propagates an absorbed error on success, and gives a recorded stop
priority over unwinding a failed operation. Only failed calls without a
stop roll back newly made paths.

Rust still computes the web reservation and owns the volume, maps,
leases, manifest decoding, file I/O, error payloads and unwind loop.

## Checks

Run `./check.sh` in this directory. The shared runner records the Rust
fragments in oracle/adapter/cases.py, replaces them in a scratch copy,
and checks the file-host and SQLite suites. Read coverage.csv for the
scope of each claim. The other groups retain their Rust implementations
during this check.

* Lean approved 14 sites and retained 5 checks.
* All three arms replayed 977 fixed and seeded vectors and 591 distinct observations. The generated comparison ran 1,000,000 inputs.
* The check rejected 36 targeted changes and 13 skipped calls.
* The independent kmutate sweep rejected 70 of 72 changes. Both
  surviving comparisons return the cap at equality. A further sweep
  of the provider fragment refused all 18 edits.
* File-host passed 1007 tests and SQLite passed 56.
  Together they skipped 124 by default.

## For the lead

No change to the frozen shared declarations.
