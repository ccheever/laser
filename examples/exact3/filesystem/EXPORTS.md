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
