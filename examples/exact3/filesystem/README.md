# exact-filesystem in Laser K

Experimental port of the tooling crate at fa6a2bcc. The Linux host
executes individual OS requests. K decides which call to make, how to
interpret its result and when to release an owned handle. Windows system
calls require a separate host. See the lane BLOCKERS.md for the compiler
probes. Shipping Rust remains in place.

## Shared operations for contract/cli

The [ordered walk](shared/fs_pins.lsrk) converts metadata, reads,
writes and directory completions into rows in caller storage. K owns
the sequence, publication of path and byte ranges, parent stack and
selection of the retained row on request. The caller chooses requests,
executes the OS effects and retains the backing stores. The
[import test](oracle/pins.sh) runs the K caller on all three engines,
then compares live paths and payloads against std::fs. See
[EXPORTS.md](EXPORTS.md) for the import, operations and retry rules.
The five CLI files belong to the consumer and add no filesystem rows.

[EXPORTS.md](EXPORTS.md) documents the standalone
[Directory module](shared/fs_directory.lsrk) for contract/cli.
K keeps a stack of descriptors and packed name batches. Every operation
has a ticket and one owner. A selected name is a byte range in the
retained batch. The [live walk](oracle/walk.rs) compares bounded
batches with the stock library, renames and replaces a child path,
reads through the retained child and resumes the parent's original batch.

## Held Directory for toolchain

The [NT job](shared/fs_nt.lsrk) borrows a Windows directory by lease
slot and generation. K validates the spelling, chooses the access and
no-follow flags, checks each retained handle for reparse points, assembles
volume and file numbers, and orders transfer or cleanup. The
[Win64 driver](shared/fs_nt_driver.c) supplies the raw host calls.
[EXPORTS.md](EXPORTS.md#held-directory-for-toolchain-on-windows) lists
the files to vendor and the six-word completion for xtc_win_step.
The two toolchain files have 272 lines and belong to that crate.

## Interface and ownership

The table maps Unix backend reexports to joined K functions and records.
The binary has no public Rust API. The Windows entries below cover
only the portable logic of the held-directory job. Live filesystem
evidence comes from Linux x86-64.

| Rust | K counterpart | State and publication |
|---|---|---|
| Kind { directory, regular, len, identity } | FsKind | K value with two u64 identity words and u64 size |
| Directory(pub File) | FsIo, Directory and descriptor slots | K owns release order, host owns kernel references |
| refuse | fs_api (20), fs_error | K selects message and errno |
| identity | fs_stat, fs_same | K compares device or volume and file number |
| lock_exclusive | fs_api (12), fs_acquire | K requests nonblocking exclusion, OS holds until close |
| Directory::root, child | fs_root, fs_child | K validates and walks one component per retained parent |
| parent | fs_parent, fs_relative | K validates the entire relative path before lookup |
| file | fs_file | K requires regular file after open |
| read, read_bounded | fs_read, fs_limit | K owns buffer cursor, limit and excess refusal |
| names, names_bounded | fs_directory_bound, fs_names | K owns enumeration, limit, truncation and sorted slots |
| kind | fs_stat | K rejects links before returning metadata |
| unlink, remove_dir | fs_unlink | K chooses flags and owned parent |
| link, rename | fs_publish | K supplies both parent handles and names |
| write, write_checked, write_cached | fs_write | K owns temp name, sync policy, commit check and cleanup |
| visit_files | fs_visit | K owns the traversal cursor, paths, filter and visitor result |
| Windows identity, child, kind_with_times | FsNtInfo, fs_nt_begin, fs_nt_complete | K requests inspection of the retained directory or one child, including timestamps for kind 3 |
| Windows open_confined, file for reading | fs_nt_validate, fs_nt_begin, fs_nt_complete, fs_nt_take | K validates each component before lookup and rejects reparse points on the opened handle |
| Windows metadata_with_identity, root | untouched | Caller acquires the first handle and owns Win32 path resolution |
| Windows lock_stream | untouched | NT alternate stream and directory identity |
| Windows private_child, private_file | untouched | NT discovery and private ACLs |
| main, read_request, operate, response, emit | fs_step, fs_terminal | K owns request, reply, session and publication, host supplies line transport |
| inventory through visit_files | fs_capture, fs_inventory | K keeps the byte count, SHA state and a reusable 64 KiB window |
| Lock | FsLock | K owns root, parent, file, token, previous count and session lifetime |
| retain, release | fs_retain, fs_release | K owns candidates, admission, envelope ordering and referenced digests |

A caller lends disjoint initialized byte storage and a history of completed
effects for one request. A pending effect suspends publication. Resume
only with its result appended and the updated K session. Replay uses recorded results without
executing the completed effects again. Discard unpublished work on trap,
terminate the process and treat charges as unknown. Do not retry a
partially committed operation blindly. The OS may already have published it.

## Run

Run from the crate directory with Bash, the pinned `LASER` and
`LASER_LEAN_CHECK`, `K_PIN`, `EXACT3_PIN`, Rust 1.100.1, the offline
Cargo cache, clang, ar, Python 3, Node and kmutate. Set `RUST_TREE` to
the unmodified Exact3 checkout. Its default is `EXACT3_BASE`. Use a
dedicated `CARGO_TARGET_DIR` and `LASER_CACHE_DIR`. The driver
recreates a disposable copy at `$CARGO_TARGET_DIR/filesystem-work/overlay`.
The dependent uses fixtures under `$LASER_CACHE_DIR/filesystem-fixtures` so its temporary paths can be outside Cargo’s target directory.
No source generation from Rust is needed to compile K.

```bash
./check.sh
```

The check writes [evidence.json](evidence.json) and returns nonzero on
any failed stage. The optional `./check.sh bench` uses GNU time on
Linux or BSD time on macOS. The program under `$CARGO_TARGET_DIR/filesystem-work/filesystem`
accepts newline-delimited JSON and `--serve-reads`. Run the check and
benchmark separately because they share the overlay.

The [joiner](oracle/join.py) includes the reachable definitions of
[base snapshot 007](../base/snapshot/007/INDEX.md). It checks for
duplicate symbols. The check compares all eight source copies with
the published snapshot using the base refresh tool. Run
`python3 oracle/join.py` for the standalone K source. Test-only
`oracle/decoder.lsrk` exports the filesystem projection for the
generated Rust comparison. It is included in the audited build.

## Calling convention

The source order is in [order](order). Internal records live in
[types.lsrk](types.lsrk). The two standalone modules under [shared](shared/) each define
their records alongside the exported operations. `fs_step` accepts a JSON line, process id,
session record, read-only flag, EOF flag, Darwin flag, mutable byte loan and a
read-only completion log. `fs_api` exposes the directory operations
over the same convention. Start with a zeroed session and empty log.
Keep the session opaque. Never accept a log or record from a client.

* On op 1, use `fs_capacity` with the current size and `a` to grow the loan.
  Preserve its contents and repeat the same input without logging growth.
* On ops 2 through 22, execute the one requested effect. Extend the
  initialized history by six words. Pass the previous request, the six
  u64 words for result, errno, mode, size, device and inode, the mutable
  history and the byte loan to `fs_complete`. K checks the cursor,
  appends the row and decides whether to continue via `fs_pump`.
  Keep the bytes at the requested offsets until K reuses them. A nonzero operation
  continues the same stream. A zero operation from the pump returns
  control to the enclosing entry. Operations 19 and 20
  synchronously invoke the visitor or commit hook. Operations 21 and 22
  create and dispose the opaque directory stream for operation 12. Their ordinary
  failure is recoverable. The Rust adapter preserves the caller's error.
* On op 0 consume the status. For a CLI reply publish `b` bytes at
  offset `a`. Start a fresh log for the next request, preserve the
  session prefix for a lock and send EOF to release held descriptors.
  An ordinary API result can transfer an owned fd. A returned string
  slot points to a little-endian u32 length followed by bytes and NUL.
  Expected path and OS failures are distinct from transport errors.
  `fs_terminal` renders fatal request errors and selects the Rust I/O
  category. The shim forwards its two spellings for Debug and Display.

The shim supplies physical byte and log storage, line transport, OS
calls, callbacks and conversions into Rust-owned return values. K
chooses the loan size, layout, allocation offsets and growth requests.
It keeps the active frame, parent links, pending leaf, completion
cursor and unpublished result list in the session and loan. The public
Rust visitor and publication hook may capture arbitrary caller state.
The host invokes them only on K requests. The compiler's direct
function parameters apply to closed sets of K functions.
The resident reader reopens the root for each request. The lock session
retains a root and independent parent and lock handles. The host must
not repeat an effect or change prior input while a request is pending.
See [research.md](research.md) for costs, earlier failures and limits.

## Windows job check

`./check.sh nt` runs the standalone job stage of the full check.
It refreshes only that entry in evidence.json on a matching host and
pins. A different host or pin gets a separate nt-evidence.json under
the work directory. On Linux the tests exercise K and a scripted host
using the actual driver, plus a Rust comparison of component names.
With Clang, llvm-dlltool, llvm-readobj and lld-link the check also links
a Win64 DLL and verifies its imports and exports. The optional
`bash oracle/nt_consumer.sh` exercises the toolchain sources when that
sibling checkout is present.

To exercise live NT, copy `$CARGO_TARGET_DIR/filesystem-work/nt/fs_nt.dll`
and [nt_live.py](oracle/nt_live.py) to Windows x64. Run
`python nt_live.py fs_nt.dll` with 64-bit CPython on a filesystem
supporting junctions. It replaces a root path while the original is
held, reads the original bytes, checks identity and times, and tries
both final and intermediate junctions. This step is unrun on Linux.

## Evidence and exclusions

The stock capture module includes tests.rs verbatim. It intercepts
calls around the original Rust bodies and records the input, reply,
prior image, resulting image and copy target. The test binary uses
the original library. The [cases](oracle/cases.jsonl) normalize temporary
root names and PIDs. The [payload table](oracle/payloads.json) interns repeated
large Base64 strings. Every run verifies the same ordered inputs
and payloads. Linux also checks its committed stock snapshots.
The live oracle on each machine supplies the expected reply and
directory images, including volume-specific name folding. Five [first-request cases](oracle/fatal.jsonl)
compare exit status and both output streams. Trace rows and kernel-returned
bytes are produced on this machine and replayed under laser test.
The K workspace, decisions and reply are recomputed. The racing loop
runs live through the adapter. Stable snapshots cover its distinct
requests. The vector stage checks that every distinct racing request
has a stable fixture. Scheduling and the number of racing calls vary
between runs. Evidence counts only the distinct inputs actually checked.

The adapter bypasses the Rust implementations in a scratch copy.
The unchanged tests.rs exercises private entry points through a small
test bridge. The original directory test module is appended verbatim.
A second harness compares the public API, including cancellation,
retry and visitor order. The dependent is the full contract package.
On failure the check restores the stock backend in the overlay and
compares failing test names. Logs remain in `filesystem-work/check-*.log`.

The [seeded generator](oracle/decoder.rs) compares one million inputs
per entry. It checks JSON labels and positions and serializes the
projection consumed by the filesystem. False, negative and floating
numbers have the same projection because no request uses them as
unsigned values, strings, arrays, objects or true. There are no
floating-point results to compare. It also checks asset indexes,
UTF-8 and path predicates, tokens, generation and completion records,
Base64 and SHA-256. The CLI comparison checks exit code, stdout and
stderr, including malformed first lines and every byte in a string.

[Committed receipts](oracle/receipts.gz) are a gzip stream of u32
little-endian length-prefixed Linux cases in the format decoded by
[fs_replay](oracle/replay.lsrk). Wasm and the copy mutation runner
consume this immutable corpus. Live vectors come from the Rust harvest
and the current host. Each kernel write includes a completion offset.
A nonzero offset suspends K just before an inventory read. This lets
K hash the previous block before replay overwrites it. Both replays
recompute the digest without invoking a kernel operation. The
Wasm suite has a 2 MiB stack for the replay arrays and uses bulk memory for overlapping record copies. No live Wasm
filesystem is claimed. To reproduce a single mutation pass, run

```bash
kmutate visit.lsrk --root . --run 'python3 oracle/fault.py'
```

The copy runner rebuilds K and calls its ABI on the committed receipts
and private tests. [Equivalences](mutation-survivors.tsv) are checked
by location and edit. The [pinned prior sweep](oracle/prior-sweep.json)
keeps the original counts with hashes of the unchanged implementations,
tests and receipts. Changed implementations are swept again. Changes to
the original tests or receipts invalidate reuse. An earlier equivalent
edit outside a new sample is rebuilt in a separate copy. The integration link
[wrappers](oracle/witness.c) record a byte after a completed K call.
[The gate](oracle/witness.py) requires all 20 operation numbers, the CLI
step, mode, capacity, name bound, completion and terminal diagnostic. [The negative control](oracle/bypass.py) injects early
returns and also replaces the visitor with the reference implementation.
That copy must pass the original tests and match the API trace, then
fail only for missing K operation 14. A second substitution calls
K with a no-op callback and discards the result before executing the
stock visitor. It must pass the ordinary comparisons with all entry
numbers present. A [one-file challenge](oracle/challenge.rs) requires
a changed callback path and error from the test link wrapper to reach
the caller. That challenge rejects the second substitution.
A further copy reinstates the
old Rust name bound, buffer growth and completion loop, then uses stock serde_json
on the malformed input. Its responses must still match and the gate
must identify the four missing calls. The source is restored before
running the dependent. The private Rust test bridge translates already
constructed test Values. The production adapter has no serde derives.

## Limits and accounting

The K directory stream uses POSIX fdopendir, readdir and closedir with
platform flags selected by K. Linux is exercised live. The independent audit exercised
the Darwin CLI. The revised full harness still needs a Darwin run.
The NT job has rung 1 evidence. Windows root acquisition, ACLs,
mutations, enumeration, alternate streams, locking and the Windows
test file remain in Rust. For the Unix backend Rust supplies
kernel calls, ABI conversions, physical loans, callbacks and standard
line I/O. Inventory hashes through the same 64 KiB window regardless
of file length. Get expands Base64 backward in place. The input line,
output, directory frames and other retained spans still share a
u32-addressed store. A single Rust read or write can also exceed
the ABI's single-slice limit. See [the probes](repro/) and keep
shipping Rust.

Directory streams are heap-sorted once per completed enumeration.
The earlier replay rebuilt sorted prefixes for each entry, with
cubic work on large directories. The visitor now checkpoints each
leaf. Some replay costs remain. Calls can reparse the request and
replay its prefix, the log keeps one row per operation, and arbitrary
out-of-order object insertions can be quadratic. Explicit path lists
and destination writes in copy can still replay earlier work. The
[scale comparison](oracle/scale.py) exercises growing directories,
read boundaries and a sparse file larger than 4 GiB. See
[the response](AUDIT-RESPONSE.md) for measurements and limits.

Local K sources contain 4,199 lines including 1,614 lines of tests.
Excluded scaffolding comprises 634 Rust lines under oracle/adapter
(286 library, 235 host, 96 private test bridge and 17 CLI), 3,030 lines
of harness code directly under oracle/ (including 209 lines of NT K
tests), 137 lines of Win64 C and header, and 27 lines of check.sh.
Vendor files, fixtures, compiler probes and bindings are separate.
