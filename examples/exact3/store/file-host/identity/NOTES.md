# Identity and ancestor publication

K recognizes live SQLite headers, the additional staged application id,
supported native versions, reserved leaves and marker contents. It
decides when a staging name fits, when a directory listing is foreign
and whether preparation still owes the immediate parent.

The ancestor state machine starts with an empty completion prefix.
Each operation extends it by one byte. A success or false is 0, true
is 1 and a host failure is 2. The request number selects an operation
and path. The adapter keeps the namespace and ancestor leases, paths
and first error alive for the duration of the command.

| Request | Operation |
|---|---|
| 1–3 | Claim namespace, probe final name, verify pending marker |
| 4–6 | Check hidden marked stage, check published witness, choose recovery destination |
| 7–9 | Locate, probe or make a staging directory |
| 10–12 | Claim the directory and identify a pre-existing ordinary stage |
| 13–16 | Read and check staged entries, validate witness, install marker |
| 17–20 | Move aside, move into place, sync parent, roll back on sync failure |
| 21–22 | Promote marker, sync final directory |

End states are success (0), hidden marked stage (30) or host failure
(31). Failed parent sync retains its own error even when rollback
fails. The Rust differential runs the original method in ancestor.rs
with controlled replies. The integrated adapter performs real host
operations including locking and renaming.

Rust still owns directory traversal and alias resolution, pending and
seen sets, enumeration, lease lifetimes, marker installation internals,
long stage hashing, selector and header decoding, store-kind search
order and public error payloads. The adapter borrows exact-length
headers only after the original reads succeed. It projects valid UTF-8
leaves or the original empty fallback. Short reads and invalid path
handling outside those contracts remain Rust. The state machine is
bounded by the original operation graph, with no fixed storage limit
in K. These are partial source files.

## Checks

Run `./check.sh` in this directory. The shared runner records the Rust
fragments in oracle/adapter/cases.py, replaces them in a scratch copy,
and checks the file-host and SQLite suites. Read coverage.csv for the
scope of each claim. The other groups retain their Rust implementations
during this check.

* Lean approved 4 sites and retained 5 checks.
* All three arms replayed 615 fixed and seeded vectors and 51 distinct observations. The generated comparison ran 5,000,000 inputs.
* The check rejected 21 targeted changes and 9 skipped calls.
* The independent kmutate sweep rejected 79 of 79 changes.
* File-host passed 1007 tests and SQLite passed 56.
  Together they skipped 124 by default.

## For the lead

No change to the frozen shared declarations.
