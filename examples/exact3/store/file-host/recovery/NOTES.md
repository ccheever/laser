# Head selection and reopen

The slot scan protects the first, durable and retained heads. It picks
the first vacancy or the lowest generation with stable tie-breaking.
Slot 4 denotes no slot. The checked generation step reserves the
all-ones result for StorageFull. A sync can reuse its former durable
slot as witness only if it is outside the anchor. K compares durable
coverage against the current root and both named ends.

K derives certification ends for shared and separate logs, clamps
the newer head by the chain, accepts only the named zero-tailed
chain without a cut, checks space for a deferred floor and chooses
which copy to resume. A clean chain needs no resume. A retry cannot
re-admit the same covered group.

Rust owns slot storage and encoding, lease and log maps, the durable
publication sequence, observed failures, directory sweep and physical
repair. The adapter projects Option tags and scalar values from the
current Rust owners. A single K result selects the next branch.
## Checks

Run `./check.sh` in this directory. The shared runner records the Rust
fragments in oracle/adapter/cases.py, replaces them in a scratch copy,
and checks the file-host and SQLite suites. Read coverage.csv for the
scope of each claim. The other groups retain their Rust implementations
during this check.

* Lean approved 1 sites and retained 1 checks.
* All three arms replayed 960 fixed and seeded vectors and 166 distinct observations.
* The check rejected 30 targeted changes and 8 skipped calls.
* The independent kmutate sweep rejected 76 of 80 changes.
* File-host passed 1007 tests and SQLite passed 56.
  Together they skipped 124 by default.

## For the lead

No change to the frozen shared declarations.
