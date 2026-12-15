# exact-filesystem in Laser K

Experimental port of the tooling crate at fa6a2bcc. The Linux host
executes individual OS requests. K decides which call to make, how to
interpret its result and when to release an owned handle. Windows system
calls require a separate host. See the lane BLOCKERS.md for the compiler
probes. Shipping Rust remains in place.

## Interface and ownership

The table maps Linux backend reexports to joined K functions and records.
The binary has no public Rust API. The NT implementation and its tests
stay untouched under the platform rule. Shared rows describe Linux only.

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

From this lane on Linux x86-64, use Bash with the pinned compiler,
Lean checker, local Rust tree, offline Cargo cache, clang, ar, Python 3
and GNU time. The driver creates a disposable overlay under scratch.
Run these commands sequentially because they share that overlay.

```bash
source /home/ccheever/k-port/lanes/filesystem/lane-env.sh
cd "$LANE_ROOT/laser/examples/exact3/filesystem"
./check.sh
./check.sh bench
cd "$LANE_ROOT/laser"
npm_config_offline=true npm_config_update_notifier=false npm run check
```

The check writes [evidence.json](evidence.json) and returns
nonzero on a failing check. The full contract suite has stock failures
so the evidence stops at rung 2. Run the separate benchmark even after
that nonzero exit. The CLI built at `$LANE_ROOT/scratch/filesystem`
accepts newline-delimited JSON and `--serve-reads`.
The Rust library is conditional on Unix or Windows. There is no
freestanding Wasm filesystem target.

## Calling convention

The source order is in [order](order). All records live in
[types.lsrk](types.lsrk). `fs_step` accepts a JSON line, process id,
session record, read-only flag, EOF flag, mutable byte loan and a
read-only completion log. `fs_api` exposes the directory operations
over the same convention. Start with a zeroed session and empty log.
Keep the session opaque. Never accept a log or record from a client.

* On op 1, grow the initialized byte loan to at least `a` bytes.
  Preserve its contents and repeat the same input without logging growth.
* On ops 2 through 20, execute the one requested effect. Append the
  six u64 words for result, errno, mode, size, device and inode.
  Retain read data at the requested offsets. Operations 19 and 20
  synchronously invoke the visitor or commit hook. Their ordinary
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
On failure check.sh restores the stock backend in scratch and compares
the failing test names. Logs remain in scratch/check-*.log. The lane
root holds BLOCKERS.md and REPORT.md.

Excluded scaffolding comprises 551 lines of Rust under oracle/adapter
(281 library conversions, 153 host driver, 96 private test bridge and
21 CLI), 830 lines of harness code directly under oracle/ and 15 lines
of check.sh. Data files and generated bindings are separate. The joined
K sources contain 1,941 lines including 74 lines of tests from before
the vector requirement.

Linux directory calls use Linux flags and getdents64. No macOS
driver or NT backend is qualified. The CLI has a request-sized u32
address space and retains inventory data. The JSON reader implements
the request and index subset, with different malformed-input diagnostics
and handling of out-of-range numbers. Missing first-line fields are tested separately from ordinary JSON replies.
Keep shipping Rust.
