# Toolchain storage

The first slice owns Unix confined opens, bounded reads, acquisition
of cache locks, identity checks, scheme recognition and cache comparison
primitives. The record declarations are imported from ../types.lsrk.
The Rust driver performs individual host calls. It retains a descriptor
table, the OS metadata value required by the Rust interface and a byte
loan. Never dereference a directory input in place of a held parent.

## Storage step

Pass an immutable header of one operation byte and a little-endian u64
limit, then the raw path bytes. Kind 0 reads an optional file, 1 reads a
required one, 2 reads app.json, 3 transfers a regular file, 4 transfers
a confined file, 5 opens a directory, 6 opens an optional regular file
and 7 or 8 acquires an optional or required directory lock. A zeroed
32-word job starts on action 0. For action 1 submit the outstanding
ticket and raw completion. Action 2 cancels an unissued operation.
Keep completing close requests after cancellation. See confined.lsrk.

Handle zero borrows the caller's directory. The driver may reuse a
handle number only after K releases it. Op 1 grows the loan to word
14. Op 2 opens a directory, 3 closes the handle, 4 stats the leaf
without following links, 5 opens it, 6 gets held metadata, 8 reads
and 9 locks. Words 4 and 5 select a path span. Word 6 carries portable
flags for read-only, directory, no-follow, close-on-exec and nonblocking
in successive bits. Read offset and maximum count are words 8 and 9.
Op 255 rejects an invalid call. On terminal op zero, inspect words 10
through 12 for status, count and publication. Word 15 selects the
diagnostic. Slot 27 transfers the published descriptor when present.
Missing optional files do not publish. The root is never closed by K.

## Evidence and limits

Run `./storage/check.sh` with the same environment as the root check.
It builds the production modules on their own, compares native results
against the pinned library and replays 133 vectors plus a cleanup test
with three K builds and Wasm. The 58 confined operations compare full
results, including the bytes and refusal text, on the live filesystem.
Replay checks the observed sequence of K requests against the stored
trace. It does not provide an independent oracle for the syscall order.
The other vectors cover 15 schemes, 49 ordered sets of cache names and
11 conversions of Windows timestamps. The latter two use the exact
private function bodies extracted from the reference into scratch.
The harness also refuses 13 K edits in Wasm.

The native overlay runs only on Unix. Path resolution, Windows handles,
marker coding, hashing and installation still need K bodies. The two
Windows test files and their junction helper have no execution credit.
