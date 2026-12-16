# Directory walk for ordered completions

| Needed by | Vendor this file | Public records | Public operations |
|---|---|---|---|
| contract/cli, forma_export.rs, forma_gen.rs, forma_import.rs, forma_import_css.rs and surface.rs (2,282 lines) | [shared/fs_pins.lsrk](shared/fs_pins.lsrk) | FsPins, FsPinned, FsPinResult | fs_pins, fs_pin_begin, fs_pin_finish, fs_pin_surface |

Copy this standalone file unchanged. Its public names and record layouts
are fixed. The [import test](oracle/pins.sh) stages a K caller using
[these calls](pin_tests.lsrk). The [live comparison](oracle/pins.rs)
uses the generated ABI. The bounded Directory API below stays independent.

~~~text
from "fs_pins.lsrk" import FsPins, FsPinned, FsPinResult, fs_pins, fs_pin_begin, fs_pin_finish, fs_pin_surface
~~~

## Owning a stream

1. Initialize `s=fs_pins(session:, generation:, sequence:)` with the last
   sequence number used, normally zero. Keep initialized, disjoint
   `rows: Slice[FsPinned]` and `dst: Slice[u8]` with this state. Give
   each live stream a distinct session and generation. Only K edits the
   state, rows and retained byte prefix. Offsets and row counts are u32.
2. Call `fs_pin_begin(edit s:, edit rows:, edit dst:, op:, source:, path:, payload:)`.
   Supply raw Unix path bytes with source zero, or a completed one-based
   row id with an empty path to reuse that path. For next and close use
   zero and an empty path. Only write takes a payload. On success
   `rows[s.count]` holds the reserved request, including the copied
   input and its ticket in `result`. Issue the operation once.
3. Return a copy of that result with the same session, generation,
   sequence and operation. Set status, OS error, kind, size and timestamp
   as applicable. Call `fs_pin_finish(edit s:, edit rows:, edit dst:, reply:, data:)`.
   Only successful next and reads may return bytes. An accepted result
   publishes row id `s.count`. Path and data are slices of `dst` starting
   at `row.path` and `row.data` with lengths `row.length` and `row.bytes`.
   They remain valid through later operations and closes in the stream.

Both calls return 0 for acceptance, including acceptance of a failed
OS result. Code 1 refuses invalid input, a stale ticket or exhausted
sequence space. Code 2 needs more rows and 3 needs more bytes. Preserve
all completed rows, the pending row if present, and the first `s.used`
bytes when growing. Retry the refused call with the same inputs.
Never repeat an OS operation to retry finish.

| Op | Completion and retained state |
|---|---|
| 44, 48 | Declaration or entry metadata. Size is u64. Encode whole Unix seconds as u64 with the sign bit flipped, plus 0 to 999,999,999 nanoseconds. |
| 45 | A successful open pushes the new row id onto the parent chain. The host retains its iterator under that id. |
| 46 | Next takes a single nonempty name excluding slash, NUL, dot and dot-dot. K appends it to the open path and exposes the leaf within that copy. Status 1 ends the batch and 2 skips a bad entry. |
| 47 | Directory probe. Kind 1 means directory, 2 regular file. |
| 49 | Retain candidate. On success `s.best` identifies the selected path. |
| 50 | Close the iterator at `s.open`. Completion pops it even on OS error. |
| 51 | Read. Size equals the returned byte count. A failed read can retain a partial prefix. |
| 52 | Write. The row retains the whole requested body. Size records actual progress up to that length. |

Status 0 succeeds, 1 or 2 records a failure or the indicated iteration
outcome, and 5 cancels an unperformed operation. A cancelled close
keeps the iterator live. K reserves a row and ticket for each eventual
close. If cancellation would exhaust the final tickets, finish returns
1 with the close still pending. Perform that close on the original
ticket. Drain open iterators before discarding the stream.

For `cli_surface_scan`, start both counters at zero. Use the declaration
and logic paths chosen by the caller, then the entry id from next for
probes, nested opens, metadata and selection. Pass the current entry
and best path slices to the scan. Use
`fs_pin_surface(s:, edit rows:, id:, edit reply:)` on a completed id
for operations 44 through 50. It writes the nine reply words and
returns true. Invalid ids, short buffers and read or write rows return
false. The consumer owns traversal policy, time comparisons and ranking.

# Directory for bounded walks

| Needed by | Vendor this file | Public records | Public operations |
|---|---|---|---|
| contract/cli, workspace_policy.rs (520 lines) | [shared/fs_directory.lsrk](shared/fs_directory.lsrk) | Directory, FsDirectoryWalk | fs_directory_walk, fs_directory_begin, fs_directory_complete, fs_directory_name, fs_directory_bound |

Copy the single file unchanged beside the consuming K module. It has
no imports. Its public names and layouts are fixed. The walk uses the
existing filesystem `fs_api` implementation, which can remain in its
own compilation unit. The K [import probe](oracle/row_probe.lsrk) and
[live comparison](oracle/walk.rs) show both sides of the interface.
Do not link a second copy of this module into the same unit.

```text
from "fs_directory.lsrk" import Directory, FsDirectoryWalk, fs_directory_walk, fs_directory_begin, fs_directory_complete, fs_directory_name
```

## Storage and lifetime

Start each independent walk with `fs_directory_walk()`, initialized
`edit rows: Slice[Directory]` and an initialized byte loan. Keep the
walk and its loans together until depth returns to zero. A row is six
u32 fields in order, `fd, base, table, count, truncated, end`. The top
row is `rows[w.depth-1]`. The prefix through its `end` holds the
ancestor and current name batches. Keep the whole prefix when growing
the byte loan. No pointer or Rust string list is retained. The public
record definitions are the authority for field order and widths.
Treat the state as opaque, including on failure. Never copy a live
walk to create a second owner.

## Requests and completions

1. Call `fs_directory_begin(edit w:, edit rows:, op:, limit:)`.
   It rejects overlapping work, invalid operations, missing parents
   and insufficient rows before requesting an open. Grow the rows
   with the live prefix intact before retrying a full stack. Read
   `w.ticket` and keep it with this request. The counter reserves enough tickets for
   releasing every open frame. A descriptor is valid
   for dispatch only while the matching operation is pending.
2. For operations other than close, use a fresh filesystem session
   and completion log. Call `fs_api` with `op=w.pending`, `fd=w.fd`,
   `arg=w.arg`, `limit=w.limit`, the root or leaf as name, and the
   byte loan starting at `w.base`. Use an empty name for enumeration.
   Continue suspended effects and growth with the same ticket. Never
   repeat a kernel operation to resume it.
3. For a terminal result `q.op==0`, pass the **whole** byte loan
   and the saved ticket to `fs_directory_complete`, followed by
   `q.err, q.fd, q.a, q.b, q.c, q.detail`. A true return consumes
   the completion, including an OS failure. Read `w.error` for the
   original code. False means no publication. Correct the missing
   storage or stale receipt without issuing the operation again.
   A successful root or child transfers its fd to the reserved row.
   The host must give up any independent close authority.
4. To unwind, issue operation 3 once per live row in reverse order,
   including the root. Close `w.fd` directly and complete with zero
   or errno followed by five zero fields. This is **not** fs_api
   operation 3, which resolves a parent. A close error consumes the
   row too. Preserve the primary error while draining the stack.
   Finish in-flight operations before unwinding a cancelled walk.

| op | Request | Result after a consumed completion |
|---|---|---|
| 1 | Open root, or transfer an already opened root | Success pushes the first frame |
| 2 | Open child | Success pushes one frame, failure keeps the parent |
| 3 | Close the current descriptor | Pop exactly one frame, even on a close error |
| 5 | Read with the u64 byte bound | `bytes[w.at..w.at+w.size]` until the next request |
| 6 | Enumerate with the remaining entry bound | Status 0 for complete, 2 for truncated, 1 for error |
| 7 | Probe kind | Status 2 for regular, 3 for directory, 1 for other or failed |

For a root transfer, begin op 1 and complete it with the owned fd
without opening another root. Reads, opens and closes use status 0
on success and 1 on error. Use `fs_directory_name(edit w:, edit rows:,
bytes:, index:)` on a completed batch. Status 0 selects `w.at, w.size`
in the whole byte loan. Status 1 ends the batch. False reports misuse
or an invalid span. A new enumeration replaces just the top batch.
The parent's batch remains available after child release. A u64 index
never wraps to an earlier name. `fs_directory_bound` saturates the
entry bound at the u32 table limit. Byte bounds stay u64.

For the contract walk, map actions 1, 2, 3, 4 and 5 to enumeration,
name selection, kind, child and close respectively. Actions 6 and 7
both drain the remaining frames. The consumer keeps its own policy
for depth, remaining entries and path selection. The live test uses
Linux. The NT backend still needs a Windows host.

# Held Directory for toolchain on Windows

| Needed by | Vendor this file | Public records | Public operations |
|---|---|---|---|
| toolchain, cache_windows.rs and local_windows.rs (272 lines) | [shared/fs_nt.lsrk](shared/fs_nt.lsrk) | FsNtJob, FsNtReply, FsNtInfo | fs_nt_begin, fs_nt_validate, fs_nt_reply, fs_nt_complete, fs_nt_take, fs_nt_toolchain |

The K file has no imports. Its public names and record layouts are
fixed. Bind the caller's live XtcFileLease slot and generation to the
borrowed root for the whole job. Preserve the existing POSIX Directory
layout separately. The [consumer probe](oracle/nt_consumer.sh) uses the
toolchain checkout's lease and xtc_win_step functions.

~~~text
from "fs_nt.lsrk" import FsNtJob, FsNtReply, FsNtInfo, fs_nt_begin, fs_nt_validate, fs_nt_reply, fs_nt_complete, fs_nt_take, fs_nt_toolchain
~~~

## Windows x64 call frame

Vendor [shared/fs_nt_driver.c](shared/fs_nt_driver.c) and
[shared/fs_nt_driver.h](shared/fs_nt_driver.h) for live calls. Generate
fs_nt.h, fs_nt.c and laser_rt.h from the standalone K file. Link the
two C files with ntdll and kernel32. The [link script](oracle/nt_link.sh)
shows the freestanding build. Link just one copy of the K module.

Call `fs_nt_run(root, slot, generation, kind, ticket, path, bytes, &job, &out)`
with a live directory HANDLE and disjoint output storage. Use a fresh
nonzero ticket. The path is the pinned Windows OS representation,
UTF-16LE bytes without a terminating NUL. Encode the consumer's validated
UTF-8 once or borrow the original wide Windows path. Lengths and offsets
count bytes. Keep this loan immutable and the root open until completion.

| Kind | Input and ownership on success |
|---|---|
| 0 | Empty path. Inspect the held directory. No output handle. |
| 1 | One child name. Transfer a directory handle. |
| 2 | Confined relative path with either slash. Transfer a readable regular file handle. |
| 3 | One name. Transfer an attributes handle with kind, identity, size and both times. |

Return code zero means the job finished. Inspect `job.status`. On
transport failure discard the job. The caller retains the root in
every case and must close each transferred non-null handle once.
`job.held` describes the root. On success for kinds 1–3, `job.info`
describes the output. Identity is (volume, number). Size is in bytes.
Attribute bit 16 denotes a directory. Only kind 3 supplies written and
changed in signed 100 ns ticks since the Windows epoch.

| Status | Meaning |
|---|---|
| 0 | Success when op is zero |
| 1, 2, 3 | Invalid name, component over 255 UTF-16 units, malformed wide input |
| 4, 5, 6 | Reparse point, expected directory, expected regular file |
| 7 | OS failure with Win32 code in error |
| 8, 9 | Cancelled, invalid job or insufficient ticket space |

## Driving one effect at a time

1. Set the private handle array to `{root, NULL, NULL}`. Call
   `fs_nt_begin(slot:, generation:, kind:, ticket:, path:)`. Use a
   fresh ticket range per lease. Start the next job above the last
   ticket consumed. Do not copy or edit a live job to fork the walk.
2. While op is nonzero, issue exactly one `fs_nt_issue` for the
   current job. It initializes a reply using `fs_nt_reply` and fills
   the actual OS results. Op 1 queries the root. Op 2 opens a single
   component relative to its live parent with FILE_OPEN_REPARSE_POINT.
   Op 3 queries the resulting handle. Op 7 queries times on that
   handle. Ops 4, 5 and 6 close the superseded parent, rejected child
   and remaining owned parent respectively. A transport error requires
   closing any remaining owned slots 1 and 2 and discarding the job.
3. Call `fs_nt_complete(edit j:, path:, r:, cancel:)` with the same
   pinned bytes, including when cancelling. A false result leaves the
   request pending. Supply the correct receipt without repeating the
   effect. A true result consumes it. Continue through cleanup even
   after failure. The first failure survives cleanup.
4. At op zero, `fs_nt_take(edit j:)` transfers a validated slot
   index once. Zero means no transfer. Move the handle to the caller's
   table and clear the private slot. The synchronous driver already
   performs this transfer.
5. For xtc_win_step requests 3 and 4 use kinds 1 and 2 respectively.
   Call `fs_nt_toolchain(j:, ticket:, handle:, edit words:)` with the
   consumer's request ticket, its nonzero opaque handle id on success
   or zero on failure, and six u64 words. On true, pass these words
   to action 1. They carry ticket, result, failure, missing, raw OS
   error present and not-directory. Only codes 2 and 3 indicate
   missing. On cancellation use action 2 after draining. Never send
   a refused conversion. Root acquisition, cloning, metadata follow-up,
   release of transferred handles and cache locking stay with the caller.
