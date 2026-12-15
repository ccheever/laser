# Toolchain storage

[Coverage](coverage.csv) lists all seven storage files. Run `./check.sh` here
to refresh [evidence](evidence.json). The joined Unix runs also appear in
the parent report.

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
against the pinned library and replays 324 vectors plus a protocol suite
with three K builds and Wasm. The 58 confined operations compare full
results, including the bytes and refusal text, on the live filesystem.
Replay checks the observed sequence of K requests against the stored
trace. It does not provide an independent oracle for the syscall order.
The other vectors cover 15 schemes, 49 ordered sets of cache names,
11 conversions of Windows timestamps, 28 JSON path pairs, 20 Unix
component sequences, 35 completion markers, 5 Windows error decisions,
56 Windows stamps, 28 Windows write traces, 16 manifest stamp maps and
3 error strings. The native comparisons
use unchanged private bodies and derives extracted from the reference
into scratch. The harness also seeds changes in the K implementation
and requires Wasm comparisons to fail.

The native overlay runs only on Unix. Windows handles,
Windows file transport and archive Manifest validation still need K bodies. The two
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

K encodes completion markers and computes SHA-256 over the bytes
provided by the host. Unix tests compare exclusive staging, duplicate writes,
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

## Completion markers

The read side uses the shared pull reader and unquoter, preserves source
order for struct fields and rejects duplicate known fields. Unknown
fields go through the shared ignored-value reader. The visitor accepts
the map and sequence forms of Complete and Stamp, signed timestamp pairs
and an optional manifest digest. File keys are sorted by decoded UTF-8
then input index. K selects the last value per equal key. The host
translates the resulting ten-word rows into the original public map.
The writer uses declaration order for the structs and key order for
the file map. The generated comparison uses the original two derives
only on the reference side. The disposable cache overlay strips them.
It still uses Rust for the separate Manifest type owned by archive.

## Stamp collection and sweep

K tracks depth and selects the next directory, iterator advance, metadata
read, stamp transfer and iterator release. It skips the marker at the
root only. On failure it unwinds all held iterators. Sweep uses the same
driver with no descent, and K orders removal only for a stale stage. A
separate marker job asks for root and marker metadata before any read.
The oracle checks the actual names, times, modes, lengths, identities and
failure messages, including a root marker precisely eight MiB long.

## Windows boundary

The Windows job distinguishes borrowed directories, working roots,
confined files, cache locks and marker reads. It defers publication until
cleanup and preserves the borrowed parent. The host must supply raw error
presence, not-found and not-directory observations. Discard a canceled
result. The directory visitor oracle runs the unedited Windows visit
body on modeled regular files and supplied tick counts. The error
oracle runs the original open_error body using std::io errors available
on Unix. These are portable decision tests only.

The filesystem port still lists NT identity, confined opens, lock
streams, private directories and private files as untouched. An actual
NT adapter, junction traversal and Windows test execution remain open.
The aggregate Unix adapter never substitutes Unix calls for NT requests.

## Admission without a retained archive

The fast check compares sorted names before the pin and stamps. Mode
comparison observes only whether any execute bit is set. The manifest
check removes the manifest stamp, rejects a missing or executable
manifest, compares names, then checks size and mode in key order. K
returns the offset of the first differing name and writes the refusal.

For xtc_admit_step, lend a zeroed nine-word job, the pin, the marker
hash, the expected digest and the current file bytes. Keep bytes stable
through the hash observation. Each completion supplies six words with
ticket, error flag, marker presence, digest presence, file count and
file size. K limits the manifest read to 512 MiB, orders hashing before
validation, checks stamps before requesting any file and stops at the
first mismatch. Only terminal word 8 authorizes returning a new marker.
The driver relies on the archive group's Manifest decoder and validator
and the transport group's bounded release reader. These are Rust in
the present integration. No other group is credited for this test.

Twenty directories exercise both fast and archive-free admission, from
valid and stale entries to missing, damaged, unreadable and extra files.
Stock and K runs compare complete serialized markers or the full refusal.
The Unix crate suite did not invoke xtc_admit_step. These 40 comparisons
are a separate differential check and receive no crate-test credit.

## Cache tree installation

Use xtc_cache_tree with a six-word job and the ordered file count.
Request 1 computes the manifest digest. Each request 2 selects the
next file by index in word 3 and runs an install job. Request 3 walks
the installed tree, request 4 encodes its marker and request 5 writes
it exclusively. Return a ticket and error flag after each request.
Word 5 becomes one only after the marker write succeeds. A failure
leaves the staging directory with its caller, who owns its cleanup.
Cancel only before issuing the pending operation.

The oracle compares twelve pairs of installation results and visible
trees. It checks the stamps in each marker against that tree before
masking file identities and timestamps for comparison across trees.

## Directory identity before use

The five-word recheck job consumes ordered triples of presence, device
and inode. A missing saved identity skips a fresh path lookup, but can
never prove that an open handle belongs to a checked directory. Supply
one triple in held mode and a ticket, presence flag and observed identity
for each completion. K stops on the first discrepancy and returns the
directory-changed refusal. The live oracle compares 42 cases over six
changes to the same three directories with two descriptors held open.


## Windows write requests

Pass a zeroed sixteen-word job and the ordered input count to
xtc_winwrite_step. The root handle is cloned for each input. Each
directory component is opened before requesting private creation on
a NotFound reply. A child replaces the previous handle and K orders
the previous handle released. Interrupted writes retry at the current
offset. Short writes advance the offset. A zero-byte completion while
data remains selects the write-all error. Drain outstanding releases
after canceling an unissued operation.

The extracted Windows write_files function runs against a deterministic
model of open, clone, directory, private file, write and drop operations.
The 28 traces compare every handle, leaf and byte suffix with that
function. The K suite also cancels at ten operation boundaries. This
does not exercise the actual NT filesystem or private permissions.
