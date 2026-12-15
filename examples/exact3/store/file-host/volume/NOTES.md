# Volume decisions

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

* Lean approved 14 sites and retained 4 checks.
* All three arms replayed 742 fixed and seeded vectors and 555 distinct observations. The generated comparison ran 1,000,000 inputs.
* The check rejected 27 targeted changes and 9 skipped calls.
* The independent kmutate sweep rejected 40 of 40 changes.
* File-host passed 1007 tests and SQLite passed 56.
  Together they skipped 124 by default.

## For the lead

No change to the frozen shared declarations.
