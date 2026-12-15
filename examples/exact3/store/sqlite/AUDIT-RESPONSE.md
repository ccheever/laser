# SQLite audit response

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
