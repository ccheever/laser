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

The web-host K provider also owns the 14 ledger words. K processes
open, charge, refusal, read and payment, answers both queries and
prices the final entries of a batch. The adapter borrows lengths,
supplies Pace and lends the backing array. The log, service cells,
web handle, callbacks and error payloads remain in Rust.

The comparison runs the pinned web-host debt.rs and the adapter on
separate state. After each operation it checks every ledger word,
the owed flag and state at 0, 4096 and 4097 bytes. It also checks
batch pricing after replacement and deletion. File-host always
uses seed zero. Provider-only test modes are outside this contract.

## Checks

Run `./check.sh` in this directory. The shared runner records the Rust
fragments in oracle/adapter/cases.py, replaces them in a scratch copy,
and checks the file-host and SQLite suites. Read coverage.csv for the
scope of each claim. The other groups retain their Rust implementations
during this check.

* Lean approved 73 sites and retained 74 checks with zero counterexamples.
* Native O3, ASan/UBSan and Pilot each passed 173 tests. They replayed
  911 fixed scalar examples, 528 fixed ledger snapshots and 208 distinct
  scalar observations. The generated comparison covered 1,000,000
  scalar inputs and 1,000,016 transitions in 62,501 histories.
* The check rejected 56 targeted changes. Skipping each of ten
  scalar and four ledger bindings caused a discrepancy. Corrupting
  each returned value or edited word also failed the comparison.
* File-host passed 1,007 tests and SQLite passed 56.
  Together they skipped 124 by default. The strict fill test with
  observe enabled reached the charge bound. The trace recorded
  open, charge, read, pay and both queries. The comparison driver
  supplies the evidence for refusal, entry accumulation and pricing.

The independent ledger sweep initially missed a change to payments
ahead of a charge. The last fixed history earns 2048 units on a
maintenance call, then spends them. The same change now fails. The
four provider test seeds that still survive are documented in
[the equivalence table](mutation-survivors.tsv).

## For the lead

No change to the frozen shared declarations.
