# Power-cut checks

K reads the decimal edit grammar as a byte stream. Each field accepts
one optional leading plus and at least one digit. A delete uses a
single minus in place of length and word. State 12 refuses a malformed
token, a key above u32::MAX, a length above 8192 or a word above
u64::MAX. The adapter stores three running field values and returns
the Rust Edit with K's chosen shape. This interface does not depend
on the total string length fitting u32.

K selects findings for each matching prefix and compares the two
readers' verdicts. Rust supplies map equality and error classification,
matches the durable prefix, maps results to the public strings and
performs the actual guest I/O. The integration includes the pinned
guest as a test module so its original ledger and reader cases run
without a power cut. It leaves the deliberately failing ignored seed
ignored. There is no claim of hardware power-loss testing.

The remaining rows cover host measurements, profiling, SQLite sync
and benchmark drivers without an all-case replay.

## Checks

Run `./check.sh` in this directory. The shared runner records the Rust
fragments in oracle/adapter/cases.py, replaces them in a scratch copy,
and checks the file-host and SQLite suites. Read coverage.csv for the
scope of each claim. The other groups retain their Rust implementations
during this check.

* Lean approved 5 sites and retained 5 checks.
* All three arms replayed 848 fixed and seeded vectors and 6 distinct observations. The generated comparison ran 1,000,000 inputs.
* The check rejected 27 targeted changes and 3 skipped calls.
* The independent kmutate sweep rejected 40 of 40 changes.
* File-host passed 1013 tests and SQLite passed 56.
  Together they skipped 125 by default.

## For the lead

No change to the frozen shared declarations.
