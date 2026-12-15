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
and 7 or 8 acquires an optional or required directory lock. Kind 9
reads the record prefix of at most 65,536 bytes. A zeroed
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
against the pinned library and replays 181 vectors plus a cleanup test
with three K builds and Wasm. The 58 confined operations compare full
results, including the bytes and refusal text, on the live filesystem.
Replay checks the observed sequence of K requests against the stored
trace. It does not provide an independent oracle for the syscall order.
The other vectors cover 15 schemes, 49 ordered sets of cache names and
11 conversions of Windows timestamps plus 28 JSON path pairs and 20 Unix component sequences. The latter two use the exact
private function bodies extracted from the reference into scratch.
The harness also seeds changes in the K implementation and requires Wasm comparisons to fail.

The native overlay runs only on Unix. Windows handles,
marker coding, hashing and installation still need K bodies. The two
Windows test files and their junction helper have no execution credit.

## Publication of checked paths

K encodes both paths with the shared JSON writer, checks the persisted
prefix, and decides whether the new file can be published. The keep job
retains which names it created and one active handle. It retries partial
writes and interruption, attempts a hard link for a complete ignore rule,
falls back to exclusive creation and removes only its own unpublished
names. Cancellation drains the same resources. K decides when to rename
and which failures can be ignored. The driver supplies the clock, process
id, environment flag and the requested filesystem effect.

The generated comparison covers one million inputs each for recognition,
origin requirements, record encoding, component iteration and both public confined reads.
Filesystem pairs compare snapshots of the unmodified keep body against
the K driver across regular files, missing names, links and non-text
cache paths. All generated files live under the Cargo target directory.

## Cache installation

`xtc_cache_install` starts on a zeroed 20-word job. Choose stage,
publish, restamp, write-private or write-payload by kind 0 through 4.
The ticket, operating system error and count form a completion. The
flags, contents and kind are immutable until terminal. A lock acquired
by K and an unpublished stage have separate cleanup obligations. K owns
exclusive-create retries, short writes, synchronization before and
after rename, race classification and first-error selection. Publication
is sticky even on a subsequent directory sync failure. See install.lsrk
for request numbers. Cancellation applies to an unissued request.

The driver still gets Rust's encoded completion marker. The serializer,
marker reader, manifest admission, directory enumeration and hashing are
outstanding. Unix tests compare exclusive staging, duplicate writes,
modes and rename races with the original functions in scratch. The K
test also injects failures at both syncs and cancellation during a write.

## Directory separation

The resolution job requests an absolute spelling, canonicalization,
a check for a dangling link, directory metadata and a growing output
loan. It preserves unresolved suffix order. The entered job expands
links onto a component stack and requests identity and link targets
in spelling order. It retains every lookup identity except for a parent
step. The limit is tested on a successful link read after more than
4,096 retained lookups. The separate job compares ancestor identities
with the allowed nested pair. The apart job selects the warm or cold
directory sets, evaluates all three separations, and retains the first
failure. The driver backs path and identity loans, maps system calls
and translates the returned table to the original Places type.

The 982 live comparisons include the exact device and inode sequences,
missing suffixes, absolute and relative link targets, a loop, nested
exceptions, warm launches and directory origins. The component generator
also compares a million sequences of raw metadata and readlink paths to
Rust's iterator, with a synthetic missing response at each call.
