# Toolchain storage

[Coverage](coverage.csv) lists all seven storage files. The checked-in
[evidence](evidence.json) records the stock and adapted Cargo results
separately. Run `./check.sh` here for a fresh report under
`$CARGO_TARGET_DIR/xtc/storage/evidence.json`. See the
[audit response](AUDIT-RESPONSE.md) for the additional regressions.

K owns Unix confined opens, bounded reads, acquisition
of cache locks, identity checks, scheme recognition and cache comparison
primitives. The record declarations are imported from ../types.lsrk.
The Rust driver performs individual host calls. It retains two descriptor
cells, the OS metadata value required by the Rust interface and a byte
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
against the pinned library and replays 462 vectors plus a protocol suite
with three K builds and Wasm. Three separate modules replay 27 audit
vectors and three additional protocol and helper tests on the same
targets. Run `./check.sh audit` for the focused native comparisons.
The 58 confined operations compare full
results, including the bytes and refusal text, on the live filesystem.
Replay checks the observed sequence of K requests against the stored
trace. It does not provide an independent oracle for the syscall order.
The other vectors cover 15 schemes, 49 ordered sets of cache names,
11 conversions of Windows timestamps, 28 JSON path pairs, 20 Unix
component sequences, 35 completion markers, 5 Windows error decisions,
56 Windows stamps, 28 Windows write traces, 138 Windows path traces, 16 manifest stamp maps and
3 error strings. The native comparisons
use unchanged private bodies and derives extracted from the reference
into scratch. Before extraction the check verifies the 36 source
digests and three Cargo inputs in oracle/reference_inputs.json.
The harness also seeds changes in the K implementation
and requires Wasm comparisons to fail.

The native overlay runs only on Unix. The native Windows driver and
archive Manifest decoding remain open. The two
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

The 1,024 live comparisons include the exact device and inode sequences,
missing suffixes, absolute and relative link targets, a loop, nested
exceptions, warm launches and directory origins. The component generator
also compares a million sequences of raw metadata and readlink paths to
Rust's iterator, with a synthetic missing response at each call.

## Completion markers

K binds XtcComplete directly from shared/complete. The read side uses the shared pull reader and unquoter, preserves source
order for struct fields and rejects duplicate known fields. Unknown
fields go through the shared ignored-value reader. The visitor accepts
the map and sequence forms of Complete and Stamp, signed timestamp pairs
and an optional manifest digest. For up to 32 keys, a shared XtcPathIndex replaces previous
equal keys. Above that threshold a heap orders keys by decoded UTF-8
then input index. K selects the last value per equal key. The host
translates the resulting ten-word rows into the original public map.
The live walk appends relative bytes using XtcPathBuffer. After a grow
reply K commits the key, size, mode, time pairs and raw identity, and
orders the rows after closing all iterators. For each comparison the
two device/inode pairs select one or two identity slots. XtcStamp and
XtcStampNanos compare seconds and fractions independently.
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

The Windows job takes a parent kind and slot. The shared XtcParent
recognizes (0,0) as WorkingDirectory and (1,nonzero) as held. Preserve
both on resume. Words 28 through 31 hold the same leases as Unix.
Word 24 selects the pending generation. Windows writes retain the
root lease in words 26 and 27. The 32-word Windows job distinguishes
borrowed directories, working roots,
confined files, cache locks and marker reads. It defers publication until
cleanup and preserves the borrowed parent. The host must supply raw error
presence, not-found and not-directory observations. Discard a canceled
result. The directory visitor oracle runs the unedited Windows visit
body on modeled regular files and supplied tick counts. The error
oracle runs the original open_error body using std::io errors available
on Unix. These are portable decision tests only.

xtc_win_complete accepts the exact byte count of a successful bounded
read and decodes the same Complete loans as Unix.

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

Pass a zeroed 32-word job and the ordered input count to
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

## Interface and owners by Rust module

The table covers public and crate-visible items including platform reexports.
Numbers after a job name select its operation. Each caller keeps immutable
inputs and supplies initialized work memory. K chooses growth, progress,
release and publication within each job. Only the host opens OS objects.
Windows rows describe the intended interface where no live driver exists.

| Rust item | K counterpart | Owner and transfer |
|---|---|---|
| local::Parent, CWD | xtc_storage_step handle 0 | Borrowed Unix fd or working directory |
| local::open_app_dir, directory | xtc_storage_step 5 | Caller takes opened directory and maps app errors |
| local::regular, open_confined | xtc_storage_step 3, 4 | Transfer regular file with held metadata |
| local::read_confined_optional, read_confined_held, read_confined | xtc_storage_step 0, 0, 1 | K closes file, returns byte prefix and optional metadata |
| local::ENROLLMENT_APP_LIMIT, read_app, read_app_at, read_enrollment_app | xtc_storage_start and xtc_storage_step 2 | K checks 1 MiB before and after read |
| local::resolve_cache | xtc_resolve_step | K retains canonical prefix and resolved spelling |
| local::Places, path, confirm, holds, CHANGED | xtc_place_add, xtc_place_get, xtc_recheck_step, xtc_resolve_reason 9 | K owns ordered spans and identities, caller lends held file |
| local::located, require_origin | xtc_local_located, xtc_local_require_origin | Caller supplies path, build and trust flags |
| local::checked, keep | xtc_local_checked, xtc_keep_step, xtc_keep_name | K controls temporary names, bytes and cleanup |
| local::apart, separate | xtc_apart_step, xtc_place_step, xtc_entered_step, xtc_place_chain | K controls comparisons and releases transient ancestor lists |
| cache::lock_existing, lock | xtc_storage_step 7, 8 | Caller holds lock after transfer |
| cache::create_private_dir, write_private | xtc_cache_install 0, 3 | K selects modes. Rust calls DirBuilder::create |
| cache::write_tree, stage, publish, restamp | xtc_cache_tree, xtc_cache_install 0, 1, 2 | K schedules writes and owns unpublished replacement until cleanup |
| cache::Stamp, Complete, Complete::verified | xtc_win_stamp, xtc_cache_walk, xtc_cache_pack, xtc_marker_decode, xtc_marker_encode | K owns marker contents and sort order. Rust materializes map and verified value |
| cache::differs, unread | xtc_cache_difference | Caller lends OS text, K writes message |
| cache::fast, archive_bytes, check_manifest, without_archive | xtc_cache_fast, xtc_marker_decode, xtc_cache_payload, xtc_cache_listed, xtc_admit_step | K owns comparison and admission order. Rust decodes Manifest and returns public objects |
| cache::sweep | xtc_cache_walk | K selects stale stages. Host lends iterators |
| local_windows::WorkingDirectory, CWD, Parent::held, root | xtc_win_root_allowed, xtc_win_step | Borrowed directory or working root with OS absolute conversion |
| local_windows::directory, open_optional, regular | xtc_win_step 0, 1, 2 | K requests parent opens and metadata, then transfers or closes |
| local_windows::identity, entered | xtc_win_entered_step | K orders identity observations and child descent |
| cache_windows::lock_existing, read_marker | xtc_win_step 4, 5 and xtc_win_complete | K orders lock transfer and bounded read |
| cache_windows::create_private_dir, write_private, write_files | xtc_win_parent, xtc_winwrite_step and planned private open requests | K orders child opens and short writes. Host provides private NT operations |
| cache_windows::stamps | xtc_win_entry, xtc_win_stamp | K dispatches entry kinds, converts mode and times. Native enumeration remains open |
| tests/support/junction::create | Rust fixture only | cmd.exe owns junction creation |

## Measurement plan

Use the same ordered marker corpus for a decode and canonical re-encode
round trip, including rejected inputs. Alternate optimized Rust and K
processes for seven pairs after warmup. Record elapsed nanoseconds,
successful bytes and process peak resident memory. Include buffer
allocation and Rust ABI conversion in K. Repeat the Rust process as
a noise control. Treat results as a baseline only.

Words 28 and 29 of the confined job hold opaque tokens and words 30 and
31 hold packed generation and role pairs. Word 3 gives the generation of
the requested token or transferred descriptor. Words 16 and 17 choose the new and existing descriptor cells. Word 25
selects a working or borrowed root. The two slots permit
parent replacement while the old descriptor is still live. Completion
tickets disambiguate delayed replies. Never reuse a token before close.
The cache lock takes the same path to transfer.

## Windows path identity

Pass a 32-word job, the raw path, the byte length of its native
root and an initially empty identity loan to xtc_win_entered_step.
Use single mode for identity of one complete path. Ops 1 through 5
open the root, inspect identity, open a child, close and grow to the
word count in slot 10. Slots 4 and 5 hold offset and length. Return
the ticket, error (1 for missing), handle, device and file number.
A missing child ends traversal at its deepest existing ancestor.
Only slot 9 publishes the word count of identity pairs after cleanup.
The oracle runs the pinned Windows bodies on slash-root test paths
with matching component boundaries and deterministic OS observations.

For long confined reads, word 7 selects the base of the current window
into the growing buffer. Word 8 remains an absolute u64 offset. The
host passes the suffix starting at word 7 on every call. A private
test crosses the u32 boundary without allocating a four GiB file.

## Reproduction and scope

Set LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, K_PIN, EXACT3_PIN,
RUST_TREE and CARGO_TARGET_DIR from the pinned environment. Use a short
XTC_SESSION_TMP beneath scratch on Darwin. The lane environment can
supply RUST_TREE through its LANE_ROOT. Run the following here.

```sh
./check.sh
./check.sh bench
python3 oracle/collect_sweep.py
```

All outputs stay under the scratch directories. After reviewing a
successful full or bench run, copy evidence.json or baseline.json from
`$CARGO_TARGET_DIR/xtc/storage` to this directory to publish it.
Harvest writes vectors.jsonl there and checks it against the committed
transcript. The check compiles without the Rust tree in build mode. Full mode
harvests the original inputs, compares committed vectors, runs the
three K builds and Wasm, seeds changes and runs both stock and adapted
Cargo suites in an indexed scratch copy. The separate boundary suite
tests exact-fit buffers and the link limit. The stored input hashes
cover the compiler pin, tests, vectors, shared sources, vendor bytes
and sampled implementations. Sixteen files retain six edits each.
The original three 40-edit samples remain in place.
Cache, confined and local each have 40 fresh edits. For those three
use `./oracle/regressions/sweep.sh cache confined local`, naming only
the files whose implementation or tests changed.
Run `./oracle/sweep.sh ancestry` only after changing that implementation
or its tests. Substitute projection or ntcache for those files. Review
the TSV under $CARGO_TARGET_DIR/xtc/storage/sweep, resolve survivors,
copy the reviewed TSV to oracle/samples and record its inputs with
`python3 -B oracle/collect_sweep.py --record`. The fast stage runs
the affected fixed vectors in Wasm. The fallback includes that stage,
three K builds and the main Wasm replay. Explanations of
equivalent edits belong in mutation-survivors.tsv.

For a combined graph check, start in the toolchain parent. The
parent loader at 31a620780c still needs two transport dependencies.
In this disposable copy only, use its existing sibling search path
for those published modules. The wrapper preserves the join order.

```sh
(
  set -eu
  tmp=$(mktemp -d "$CARGO_TARGET_DIR/storage-join.XXXXXX")
  cp -R . "$tmp/toolchain"
  cd "$tmp/toolchain"
  cp shared/download/xtc_download.lsrk shared/transfer/xtc_transfer.lsrk vendor/base/
  python3 -B storage/oracle/graph.py "$tmp/join"
  cd "$tmp/join"
  "$LASER" verify xtc.lsrk --lean
)
```

The Unix adapter replaces storage bodies only. Fingerprinted logs come
from generated bindings after successful K calls. The single-omission
controls exercise each binding independently and the all-skipped
control suppresses all 36. The test audit reports uncalled entries
explicitly. The separate answers probe checks skips and changed returns
on 45 native bindings including nine modeled Windows calls. A second
build per Unix entry calls K and substitutes the matching Rust fixture
answer. These builds mask the injected result error and must fail the
result-dependence check. The ABI fixtures include internal operation
codes. They cannot replace stock suite comparisons. The checker pins overlay.py
and five emitted Rust files. A negative control keeps the located
call and returns the original Rust body in a modified generator.
The generator hash must reject it before installation.
After each stock or adapted pair, a separate eight-case test calls
lib.rs settle. It exercises archive-free admission and has its own
answers and symbol counts. The known CLI fixture
failure with matching messages in both legs is
recorded as a blocker. The differential can pass while the integrated
suites are unqualified. See rungs.3.qualified in evidence.json.

The parent oracle/lines.py convention counts 1,570 handwritten adapter
lines and 4,698 harness lines under storage/oracle. These include the
K protocol tests and Python orchestration. No generated bindings,
vectors, lock files or oracle code earn source credit.
