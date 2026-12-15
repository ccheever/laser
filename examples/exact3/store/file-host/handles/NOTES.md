# File descriptors and retirement

K checks device and inode identity before a reopen, includes both
permanent descriptors in the total and detects the first use since
call start. The eviction step returns 0 at the target size, 1 to skip
a candidate in this pass and 2 to check its sync and metadata before
closing. The gather cursor carries unread progress across contiguous
buffers. A return of u64::MAX means the first buffer is still partial.
A real Rust slice is at most isize::MAX bytes.

Retirement returns two independent bits. The first requires carrying
previous unlinks before removal. The second requires a directory sync
afterwards. Equality at four files and 16 MiB is allowed. An oversized
first unlink requires only the second barrier. The differential executes
the original private Rust method with recording sync and unlink effects.
The seeded fifth-unlink and immediate-sync paths enter K too. For logs
K retains the larger of allocation and physical length.

Rust owns the ordered maps, descriptor cells, open and retry loop, sync
and metadata checks, syscall and observer results, list of outstanding
paths, lengths sum, error strings and effects. Actual failures stop the
original caller before any later effect. The test harness exercises the
integrated replacements against the original volume and web engine.
