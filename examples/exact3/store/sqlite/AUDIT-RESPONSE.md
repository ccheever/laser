# SQLite audit response

## Round 2 on 3214567e

The independent reviewer checked aa4e82d684 on macOS arm64. All 15
rows were confirmed. No differing result was reported. The new checks
run on Linux x86-64. The prior findings below retain their original
context. N2 concerns the conformance registry and visitor loans.

### N1. Mutation provenance

The old samples are historical. The new samples use the pinned compiler,
two jobs and 40 edits per file. The fast command selects each edited
file's callers in the committed K replay, including transitive calls.
The full mutation command runs all replay cases on any survivor. Both
commands have to pass unmodified. The README gives the commands.
oracle/pins.py checks the full compiler commit against the running
compiler, then verifies each source, all joined and vendored K, vectors,
scripts, replay tests and results against oracle/kmutate-pins.tsv.
Changing these inputs in a temporary copy must invalidate the full check.

### N3. Non-UTF-8 directory entries

oracle/observations.rs runs the same three scans on real directories
with stock kind.rs and the K adapter. The directory first contains a
32-byte name ending in FF and a valid version 3 log under it. A second
ASCII incarnation contains an invalid log name consisting of l and FF.
Both scans must find no marker. Renaming that file to l0 must reveal a
native directory. The test verifies that enumeration actually returns a
non-UTF-8 name. The raw_names field in evidence.json must agree between
the two builds. A filesystem rejecting the invalid name with EILSEQ or
EINVAL records unsupported and gets no credit for the filesystem case.

All hosts also run sq_raw_names in the K replay. The raw incarnation
and raw log mutations accept the FF byte in each position separately.
The original ASCII, log width and staged marker cases remain in place.
The reviewer's S1 through S6 mutations were all rejected. F4 remains
equivalent by parity. The serial tests cover both sides of each width
change and the original upper hexadecimal fault remains mandatory.

### Remaining SQLite surface

K now supplies the database and lease names, the four fixed fallback
markers and the stage suffix as well as the existing sidecars. The
adapter borrows a temporary path component for the native operation.
Production has no Rust table of marker names. The original Rust tests
still use their private file constants. The module root contains the
native target guard and exports of the two Rust host types. Neither
the foreign calls nor those exports can be moved by a record import.
The native and module rows retain their audited status.

### Linux verification

The six samples rejected 239 of 240 edits. The remaining comparison
after the op==12 return is equivalent. The new input checks rejected
seven altered inputs and one wrong pin in separate scratch controls.
The final full check exercised the raw names on disk and passed all
six schema cases. Two earlier runs failed different gather timing
assertions. The ratios, stock control and retest are in research.md.

## Round 1

The review confirmed the marker scanner and all 12 replayed test files.
The native implementation remains partial. The Rust root is still the
native-only module guard and Rust reexports. It has no executable K
counterpart.

## F1. Returned answers

The caller checks now change each successful scalar result after K runs,
in addition to bypassing each binding. During development two answers
had no test that depended on their exact value. The extra probes in
oracle/observations.rs run in the stock and adapted modules. They observe
lease state before acquisition, after acquisition and after release,
and compare reported storage with actual database and sidecar sizes.
Each changed result needs a failing caller. The evidence lists its name.

## F3. Upper hexadecimal boundary

The original replay accepted the c<=103 mutation. Rust filesystem cases
now put a valid log inside ordinary and staged incarnation directories
whose last character is varied. The tests include both f and g, the
lowercase lower boundary, uppercase input and both digit boundaries.
The valid incarnation component has 32 characters. The mutated copy
fails the committed replay, and the same mutation is required to fail
the full three-arm test. The seeded name generator remains in the check.

## F4. Serial constant

Changing twice the length plus 12 to twice the length plus 13 cannot
change a width. The original serial is positive and even, and its
successor only sets the low bit. Neither operation overflows u64 for
a u32 input. The leading-zero count therefore stays the same. The
equivalence is recorded in mutation-survivors.tsv. The K replay checks
the lengths on both sides of every reachable seven-bit width change,
zero and u32::MAX.

## F5. Host and compiler

The reviewer reproduced the earlier Linux counts on macOS arm64 with
the previous pin. The new evidence identifies the actual Linux host,
compiler pin and Rust version. The current revision has no macOS run
in this lane. No vendored base snapshot is present.

## Remaining native work

The new sq_delete state machine orders the read and drain of DELETE
RETURNING. sq_scan_sql selects ascending and descending queries.
sq_visit now handles a non-blob key and a malformed body, and sq_owed
also handles the busy checkpoint path. Both directions, both delete
steps, failure precedence and invalid cells have direct K cases.

Rust still binds and steps statements, owns rusqlite connections,
transactions and borrowed columns, invokes callbacks, maps OS errors,
performs VFS and file operations and implements the platform lease.
The host also supplies the native module exports. The direct foreign
declaration and reexport probes still fail on the current compiler.
The lane's BLOCKERS.md lists the required calls and diagnostics.
G1 to G4 and F2 concern the conformance crate and are addressed there.

## Additional mutations

The second independent sample is in `oracle/kmutate-5.tsv`. Each of
the five implementation files received 40 faults. The unchanged copies
passed and 194 faults failed immediately. Five more failed with tests
for log-name length, resuming a nested marker probe, handing back an
iterator, SQLite header shape and the final creation step. The sixth
edit changes a comparison after step 12 has already returned. Both
variants agree on the remaining inputs. The reason is recorded beside
the reviewer's serial edit in `mutation-survivors.tsv`.
