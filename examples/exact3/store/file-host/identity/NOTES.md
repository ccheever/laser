# Identity and ancestor publication

K recognizes live SQLite headers, the additional staged application id,
supported native versions, reserved leaves and marker contents. It
decides when a staging name fits, when a directory listing is foreign
and whether preparation still owes the immediate parent.

The header controller starts with an empty history and requests open.
The adapter reports success, absence or failure in one byte. Each
completed read adds the little-endian u32 version from the web decoder,
65536 for no version, or 65537 for an error. K uses the imported
header_accept predicate to decide whether to stop. It requests a
16-byte read at the next 4096-byte boundary only when a slot remains.
The two callers have one or seven slots. A read failure keeps its
original OS error. No later read may mask the error or an accepted
version. The file closes on return.

The separate header oracle runs the original checked_header function
with controlled open and read completions. It compares the next requested
offset as well as terminal results. Header checksums and raw short
read decoding still belong to the web provider. The native log search
uses fh_native_version when the slots file is missing.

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

The staged directory check lends a two-byte completion prefix. K
asks for the first entry and the second even when the first was
absent. An iteration error at either position takes precedence over
the marker and contents. The adapter keeps the io::Error until K
requests its return. It never looks at a DirEntry payload. The
comparison substitutes unit for that opaque payload in the pinned
function and checks both the number of next calls and the error
text for every pair of results with both marker settings.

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

* Lean approved 13 sites and retained 11 checks.
* All three arms replayed 801 fixed and seeded vectors and 52 distinct observations. The generated comparison ran 6,000,000 inputs.
* The check rejected 32 targeted changes and 10 skipped calls.
* The independent kmutate sweep rejected 144 of 145 changes.
  See mutation-survivors.tsv for the integer division equivalence.
* File-host passed 1007 tests and SQLite passed 56.
  Together they skipped 124 by default.

The root trace joins four cases from sibling integrations by their
full test names. [The related calls](related.json) bind the account
hash, reserved ancestor, unnamed writer and successor reader child
to all three evidence digests. The child returns early without an
input in its default invocation. A real child launched by the
successor test inspected the published image and passed the leaf
p to the volume classifier. The Rust reader retains the independent
view check. Only the root check can establish these two complete
test replays.

## For the lead

No change to the frozen shared declarations.
