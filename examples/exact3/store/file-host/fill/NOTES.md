# Written room and witness windows

K selects room, aligns the fill start, checks the half-room threshold
and tracks witness debt identity, request counts and maintenance bytes.
The request that first observes debt leaves the count at zero. Request
eight and a write past 4 MiB are different deadlines. The reference
sets AHEAD to zero on Apple. The differential suite also passes the
Linux and Android room size and both seeded and ordinary minima.

Rust still owns the mutable log, the window storage, the stream and
barriers, selection of candidate maintenance writes, fill scheduling
and the writes and allocation themselves.

## Checks

Run `./check.sh` in this directory. The shared runner records the Rust
fragments in oracle/adapter/cases.py, replaces them in a scratch copy,
and checks the file-host and SQLite suites. Read coverage.csv for the
scope of each claim. The other groups retain their Rust implementations
during this check.

* Lean approved 4 sites and retained 1 check.
* All three arms replayed 759 fixed and seeded vectors and 220 distinct observations.
* The check rejected 27 targeted changes and 8 skipped calls.
* The independent kmutate sweep rejected 36 of 40 changes.
* File-host passed 1007 tests and SQLite passed 56.
  Together they skipped 124 by default.

## For the lead

No change to the frozen shared declarations.
