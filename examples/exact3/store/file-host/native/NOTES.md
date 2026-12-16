# Partition identity and publication

The partition accumulator uses two u64 limbs. The next high limb
includes the old low limb shifted by 24 and the carry from multiplying
by 315. The adapter loans at most 65,536 bytes of one segment at a
time and reassembles the result as u128. K adds the account domain,
chooses which lengths to include, writes their little-endian bytes
into the hash and selects the offset or prior state. Empty strings
still have a first loan. Each generated hash case also runs both full
public functions against their originals, including text split within
a UTF-8 scalar, empty names and control characters.

Rust lends the last 256 bytes of the final Unix path component and a
presence bit. K refuses an absent name before any parent lock and
distinguishes that failure from the reserved .stage suffix. The suffix
takes six bytes. No earlier byte affects the decision. The adapter
returns the original borrowed name on success and keeps the error
text. A million generated cases compare the complete replacement
with the original Rust method, including invalid UTF-8, a trailing
separator, dot components and names spanning more than one window.

K recognizes selector and incarnation leaves, chooses republication
and marker cleanup and determines
the pass in which directories must be judged before removal. Rust
retains directory handles, leases, path resolution, the callback and
batch contents, web initialization and I/O.

The inventory labels four nested r4_tests files as src. They compile
only under cfg(test) on the parent explore_tests module. Preserve the
inventory kind. A replayed status here describes the Rust cases only.
The reference history generator and oracle remain in Rust.

The six direct cases in r4_tests.rs pass the layout size to the K
volume check. The three-slot case stops before partition operations.
The five current files pass this check. The volume and native runs
retain the original Rust assertions on all later behavior. See
native/r4.json and run python3 -B checks/trace.py native from the
crate root after both standalone integrations.

## Checks

Run `./check.sh` in this directory. The shared runner records the Rust
fragments in oracle/adapter/cases.py, replaces them in a scratch copy,
and checks the file-host and SQLite suites. Read coverage.csv for the
scope of each claim. The other groups retain their Rust implementations
during this check.

* Lean approved 3 sites and retained 9 checks.
* All three arms replayed 526 fixed and seeded vectors and 283 distinct observations. The generated comparison ran 3,000,000 inputs.
* The check rejected 31 targeted changes and 6 skipped calls.
* The earlier independent kmutate sweep rejected 40 of 40 changes.
* File-host passed 1007 tests and SQLite passed 56.
  Together they skipped 124 by default.

## For the lead

No change to the frozen shared declarations.
