# Worker holds and post-slice control

K decides whether a debt-only probe waits and whether a bulk offer
must consult run space. It evaluates the log and space thresholds and
the reserved replay room. The maintenance controller counts held
turns, recognizes the transition out of service and chooses the flush
path. After a slice it requests the due probe, idle work, or a fresh
due result in order. A refused rest settles its original failure
without another probe.

The log, service cells and web handle remain in Rust. The adapter
performs each callback, stores the updated cells and propagates error
payloads. The browser debt path is external to this crate.

## Checks

Run `./check.sh` in this directory. The shared runner records the Rust
fragments in oracle/adapter/cases.py, replaces them in a scratch copy,
and checks the file-host and SQLite suites. Read coverage.csv for the
scope of each claim. The other groups retain their Rust implementations
during this check.

* Lean approved 1 site and retained 0 checks.
* All three arms replayed 752 fixed and seeded vectors and 202 distinct observations.
* The check rejected 31 targeted changes and 9 skipped calls.
* The independent kmutate sweep rejected 39 of 40 changes.
* File-host passed 1007 tests and SQLite passed 56.
  Together they skipped 124 by default.

## For the lead

No change to the frozen shared declarations.
