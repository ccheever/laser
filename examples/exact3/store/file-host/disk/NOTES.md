# Numbered inventory and namespace locks

K reads raw directory leaves. A u32 result is a canonical file number,
4294967296 skips an unrelated leaf and 4294967297 refuses a numeric
alias. For example, +0 is an alias, while +4294967296 does not parse.
A non-ASCII byte cannot be a decimal digit, including a byte from an
invalid UTF-8 sequence. The oracle compiles the original OsStr parser.

The lease step orders the selector and symlink probes. A non-waiting
request skips both. A selector suppresses the symlink lookup. These
decisions preserve the original short-circuit order. The host executes
the chosen lock operation. K also decides when to sync names and
whether the next action removes or creates a file. After each successful
write prefix it derives the new file length and held total. It saturates
free-space multiplication at the u64 maximum.

Rust owns directory enumeration, descriptor and lease lifetimes,
inventory storage, speculative creation, file requests, retry loops,
callbacks, filesystem effects, error payloads and native dispatch.
The complete disk surface depends on the volume implementation.

## Checks

Run `./check.sh` in this directory. The shared runner records the Rust
fragments in oracle/adapter/cases.py, replaces them in a scratch copy,
and checks the file-host and SQLite suites. Read coverage.csv for the
scope of each claim. The other groups retain their Rust implementations
during this check.

* Lean approved 5 sites and retained 3 checks.
* All three arms replayed 541 fixed and seeded vectors and 75 distinct observations. The generated comparison ran 1,000,000 inputs.
* The check rejected 20 targeted changes and 7 skipped calls.
* The independent kmutate sweep rejected 74 of 75 changes.
* File-host passed 1007 tests and SQLite passed 56.
  Together they skipped 124 by default.

## For the lead

No change to the frozen shared declarations.
