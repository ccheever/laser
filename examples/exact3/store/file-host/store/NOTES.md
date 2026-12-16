# Worker holds and post-slice control

K decides whether a debt-only probe waits and whether a bulk offer
must consult run space. It evaluates the log and space thresholds and
the reserved replay room. The maintenance controller counts held
turns, recognizes the transition out of service and chooses the flush
path. After a slice it requests the due probe, idle work, or a fresh
due result in order. A refused rest settles its original failure
without another probe.

K uses the web-host provider's wh_rate for numbered stores. For the
observe API it combines that rate with the peak size and pressure
limit to bound the number of held slices. K rounds up the final
partial slice and saturates the result at the u64 limit.

The log, service cells and web handle remain in Rust. The adapter
performs each callback, stores the updated cells and propagates error
payloads. The remaining browser debt state and transitions stay in
web-host Rust included by path.

## Checks

Run `./check.sh` in this directory. The shared runner records the Rust
fragments in oracle/adapter/cases.py, replaces them in a scratch copy,
and checks the file-host and SQLite suites. Read coverage.csv for the
scope of each claim. The other groups retain their Rust implementations
during this check.

* Lean approved 5 sites and retained 7 checks.
* All three arms replayed 911 fixed and seeded vectors and 265 distinct observations.
  The generated comparison ran 1,000,000 inputs.
* The check rejected 38 targeted changes and 10 skipped calls.
* The independent kmutate sweep rejected 65 of 67 changes. The two
  equivalent changes are in mutation-survivors.tsv. The same replay
  rejected all five changes to the imported rate.
* File-host passed 1007 tests and SQLite passed 56.
  Together they skipped 124 by default.

## For the lead

No change to the frozen shared declarations.
