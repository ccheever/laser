# Log append and close

K decodes the epoch and first record from the fixed prefix borrowed by
Seg::begun. This loan is internal to a full unit. Rust still slices the
image and owns its backing storage. K computes append ends, allocation
growth, the reserved position after an uncopied group and the record
cutoff when rebuilding a segment.

Close starts by asking whether the group is open. A positive answer
requires cover, barrier and settlement. After either path it asks the
stream for a floor, then orders write, barrier and publication if one
was supplied. K consumes one reply per effect. The adapter preserves
the error and the floor bytes. It never advances the published end
after a failed barrier. The oracle extracts the original close method
and runs it against a recording stream. Failure prefixes are injected
into the resulting operation traces.

Rust retains web Group encoding and replay, image allocation and copy,
repair vectors, file and stream identity, floor payloads and the
remaining methods. The combined build checks K declarations. The
integrated group uses the Rust web stream.

## Checks

Run `./check.sh` in this directory. The shared runner records the Rust
fragments in oracle/adapter/cases.py, replaces them in a scratch copy,
and checks the file-host and SQLite suites. Read coverage.csv for the
scope of each claim. The other groups retain their Rust implementations
during this check.

* Lean approved 1 site and retained 3 checks.
* All three arms replayed 217 fixed and seeded vectors and 50 distinct observations. The generated comparison ran 2,000,000 inputs.
* The check rejected 11 targeted changes and 6 skipped calls.
* The independent kmutate sweep rejected 39 of 40 changes.
* File-host passed 1007 tests and SQLite passed 56.
  Together they skipped 124 by default.

## For the lead

No change to the frozen shared declarations.

The [recovery window](window.json) checks five named observations.
Four tests appended to the log. The image reader opened an existing
fixture, so the volume adapter checked its layout before any append.
Run `python3 -B checks/trace.py log` from the crate root after both
groups. It checks the two suite logs, the call records, and the
omission and wrong-answer controls for both entries.
