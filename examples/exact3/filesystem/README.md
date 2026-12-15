# exact-filesystem in Laser K

Experimental port of the tooling crate at fa6a2bcc. The Linux host
executes individual OS requests. K decides which call to make, how to
interpret its result and when to release an owned handle. Windows system
calls require a separate host. See the lane BLOCKERS.md for the compiler
probes. Shipping Rust remains in place.

## Interface and ownership

The table maps Unix backend reexports to joined K functions and records.
The binary has no public Rust API. The NT implementation and its tests
stay untouched under the platform rule. The live evidence is from Linux x86-64.

| Rust | K counterpart | State and publication |
|---|---|---|
| Kind { directory, regular, len, identity } | FsKind | K value with two u64 identity words and u64 size |
| Directory(pub File) | FsIo and descriptor slots | K owns release order, host owns kernel references |
| refuse | fs_api (20), fs_error | K selects message and errno |
| identity | fs_stat, fs_same | K compares device or volume and file number |
| lock_exclusive | fs_api (12), fs_acquire | K requests nonblocking exclusion, OS holds until close |
| Directory::root, child | fs_root, fs_child | K validates and walks one component per retained parent |
| parent | fs_parent, fs_relative | K validates the entire relative path before lookup |
| file | fs_file | K requires regular file after open |
| read, read_bounded | fs_read, fs_limit | K owns buffer cursor, limit and excess refusal |
| names, names_bounded | fs_names | K owns enumeration, limit, truncation and sorted slots |
| kind | fs_stat | K rejects links before returning metadata |
| unlink, remove_dir | fs_unlink | K chooses flags and owned parent |
| link, rename | fs_publish | K supplies both parent handles and names |
| write, write_checked, write_cached | fs_write | K owns temp name, sync policy, commit check and cleanup |
| visit_files | fs_visit | K owns traversal stack, paths, filter and visitor result |
| Windows metadata_with_identity, kind_with_times | untouched | NT host needs same-handle metadata and timestamps |
| Windows open_confined | untouched | NT handle-relative lookup |
| Windows lock_stream | untouched | NT alternate stream and directory identity |
| Windows private_child, private_file | untouched | NT discovery and private ACLs |
| main, read_request, operate, response, emit | fs_step | K owns request, reply, session and publication, host supplies line transport |
| Lock | FsLock | K owns root, parent, file, token, previous count and session lifetime |
| retain, release | fs_retain, fs_release | K owns candidates, admission, envelope ordering and referenced digests |

A caller lends disjoint initialized byte storage and a history of completed
effects for one request. A pending effect suspends publication. Resume
only with its result appended. Replay uses recorded results without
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
Linux. The program under `$CARGO_TARGET_DIR/filesystem-work/filesystem`
accepts newline-delimited JSON and `--serve-reads`. Run the check and
benchmark separately because they share the overlay.

The [joiner](oracle/join.py) includes the reachable definitions of
[base snapshot 006](../base/snapshot/006/INDEX.md). It checks for
duplicate symbols. The check compares all eight source copies with
the published snapshot using the base refresh tool. Run
`python3 oracle/join.py` for the standalone K source. Test-only
`oracle/decoder.lsrk` exports the filesystem projection for the
generated Rust comparison. It is included in the audited build.

## Calling convention

The source order is in [order](order). All records live in
[types.lsrk](types.lsrk). `fs_step` accepts a JSON line, process id,
session record, read-only flag, EOF flag, Darwin flag, mutable byte loan and a
read-only completion log. `fs_api` exposes the directory operations
over the same convention. Start with a zeroed session and empty log.
Keep the session opaque. Never accept a log or record from a client.

* On op 1, grow the initialized byte loan to at least `a` bytes.
  Preserve its contents and repeat the same input without logging growth.
* On ops 2 through 22, execute the one requested effect. Append the
  six u64 words for result, errno, mode, size, device and inode.
  Retain read data at the requested offsets. Operations 19 and 20
  synchronously invoke the visitor or commit hook. Operations 21 and 22
  create and dispose the opaque directory stream for operation 12. Their ordinary
  failure is recoverable. The Rust adapter preserves the caller's error.
* On op 0 consume the status. For a CLI reply publish `b` bytes at
  offset `a`. Start a fresh log for the next request, preserve the
  session prefix for a lock and send EOF to release held descriptors.
  An ordinary API result can transfer an owned fd. A returned string
  slot points to a little-endian u32 length followed by bytes and NUL.
  Expected path and OS failures are distinct from transport errors.

The shim supplies physical byte and log storage, line transport, OS
calls, callbacks, and conversions into Rust-owned return values. K
rebuilds request-local state from the same input and recorded effects.
The resident reader reopens the root for each request. The lock session
retains a root and independent parent and lock handles. The host must
not repeat an effect or change prior input while a request is pending.
See [research.md](research.md) for costs, earlier failures and limits.

## Evidence and exclusions

The stock capture module includes tests.rs verbatim. It intercepts
calls around the original Rust bodies and records the input, reply,
prior image, resulting image and copy target. The test binary uses
the original library. The [cases](oracle/cases.jsonl) normalize temporary
root names and PIDs. The [payload table](oracle/payloads.json) interns repeated
large Base64 strings. Every run regenerates these data from the pin
and checks them before K execution. Five [first-request cases](oracle/fatal.jsonl)
compare exit status and both output streams. Trace rows and kernel-returned
bytes are produced on this machine and replayed under laser test.
The K workspace, decisions and reply are recomputed. The racing loop
runs live through the adapter. Stable snapshots cover its distinct
requests, without equating scheduling across runs.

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
and the current host. Neither replay invokes a kernel operation. The
Wasm suite has a 2 MiB stack for the replay arrays. No live Wasm
filesystem is claimed. To reproduce a single mutation pass, run

```bash
kmutate visit.lsrk --root . --run 'python3 oracle/fault.py'
```

The copy runner rebuilds K and calls its ABI on the committed receipts
and private tests. [Equivalences](mutation-survivors.tsv) are checked
by location and edit. The negative control in [bypass.py](oracle/bypass.py)
makes each dispatch return early and requires a failing test that
reached the inserted return. It restores the source before integration
with the dependent. The private Rust test bridge translates already
constructed test Values. The production adapter has no serde derives.

## Limits and accounting

The K directory stream uses POSIX fdopendir, readdir and closedir with
platform flags selected by K. Linux is exercised live. Darwin remains
unverified. The NT backend and its tests remain untouched. Rust supplies
kernel calls, ABI conversions, physical loans, callbacks and standard
line I/O. The current replay design must keep request bytes, filesystem
inputs and response in one u32-addressed store. This includes inventory
contents that stock can hash incrementally. The two wide-storage probes
under [repro](repro/) document the unqualified range. Keep shipping Rust.

Local K sources contain 2,059 lines including 323 lines of tests.
Excluded scaffolding comprises 616 Rust lines under oracle/adapter
(282 library, 221 host, 96 private test bridge and 17 CLI), 1,468 lines
of harness code directly under oracle/ and 25 lines of check.sh.
Vendor files, fixtures, compiler probes and bindings are separate.
